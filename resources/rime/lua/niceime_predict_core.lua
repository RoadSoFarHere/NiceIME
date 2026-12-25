-- NiceIME 联想输入 · 共享核心
--
-- 工作方式（依赖 librime-lua）：
--   1. 处理器监听 commit_notifier，记录刚上屏的词语；
--   2. 在输入串为空时，向 composition 插入一个长为 0、带 TAG 的占位段；
--   3. 翻译器只在这个占位段上产出候选，前端候选栏便显示联想词；
--   4. 数字键 / 空格 / 鼠标点选由处理器或前端提交联想词；继续输入则收起联想。
--
-- 联想词来源：
--   * niceime_assoc_data.lua —— 随方案发布的静态词表；
--   * niceime_predict 用户库   —— 记录用户上屏过的「上词 → 下词」搭配。

local M = {}

local SEP = "\31" -- ASCII Unit Separator，不会出现在词语中
local TAG = "niceime_prediction"
local DEFAULT_DB = "niceime_predict"
local CONTEXT_TIMEOUT_MS = 10000

-- librime-lua 的同一 Lua 状态被处理器与翻译器共享，状态放在模块级变量里。
local shared_state = nil

local data_ok, static_data = pcall(require, "niceime_assoc_data")
if not data_ok or type(static_data) ~= "table" then
  static_data = {}
end

local function now_ms()
  if rime_api and rime_api.get_time_ms then
    local ok, value = pcall(rime_api.get_time_ms)
    if ok and value then return value end
  end
  return os.time() * 1000
end

local function is_han_codepoint(cp)
  return (cp >= 0x4E00 and cp <= 0x9FFF)
    or (cp >= 0x3400 and cp <= 0x4DBF)
    or (cp >= 0x20000 and cp <= 0x323AF)
end

--- 返回纯汉字文本的字数；含非汉字字符时返回 nil。
local function han_length(text)
  if not text or text == "" then return nil end
  local n = 0
  for _, cp in utf8.codes(text) do
    if not is_han_codepoint(cp) then return nil end
    n = n + 1
  end
  return n
end
M.han_length = han_length

function M.state(_env)
  local state = shared_state
  if not state then
    state = {
      panel = nil,
      depth = 0,
      pending = nil,
      prev_commit = nil,
      prev_ms = 0,
      last_commit = nil,
      last_commit_ms = 0,
      manual = nil,
      refresh = false,
      db = nil,
      db_failed = false,
      config = nil,
    }
    shared_state = state
  end
  return state
end

function M.forget(_env)
  shared_state = nil
end

function M.configure(state, env)
  if state.config then return state.config end
  local cfg = {
    db_name = DEFAULT_DB,
    max_candidates = 5,
    max_iterations = 1,
    learn = true,
  }
  local ok, sc = pcall(function() return env.engine.schema.config end)
  if ok and sc then
    pcall(function()
      local name = sc:get_string("niceime_predict/db_name")
      if name and name ~= "" then cfg.db_name = name end
      local maxc = sc:get_int("niceime_predict/max_candidates")
      if maxc and maxc > 0 then cfg.max_candidates = math.min(9, maxc) end
      local rounds = sc:get_int("niceime_predict/max_iterations")
      if rounds and rounds > 0 then cfg.max_iterations = math.min(4, rounds) end
      local learn = sc:get_bool("niceime_predict/learn")
      if learn ~= nil then cfg.learn = learn end
    end)
  end
  state.config = cfg
  return cfg
end

-- ------------------------------------------------------------------ 用户库

local function get_db(state)
  if state.db then return state.db end
  if state.db_failed then return nil end
  if type(UserDb) ~= "function" and type(UserDb) ~= "table" then
    state.db_failed = true
    return nil
  end
  local name = (state.config and state.config.db_name) or DEFAULT_DB
  local ok, db = pcall(UserDb, name, "userdb")
  if not ok or not db then
    state.db_failed = true
    return nil
  end
  local ok2, ready = pcall(function()
    return db:loaded() or db:open()
  end)
  if not ok2 or not ready then
    state.db_failed = true
    return nil
  end
  state.db = db
  return db
end

local function parse_count(value)
  if type(value) ~= "string" then return 0 end
  return tonumber(value:match("c=(%-?%d+)")) or 0
end

--- 记录一次「prev → word」搭配。失败时静默，不影响输入。
function M.learn(state, prev, word)
  local cfg = state.config
  if not cfg or not cfg.learn then return end
  if not prev or not word or prev == "" or word == "" or prev == word then return end
  if not han_length(prev) or not han_length(word) then return end
  local db = get_db(state)
  if not db then return end
  local key = prev .. SEP .. word
  local old = 0
  local ok, value = pcall(function() return db:fetch(key) end)
  if ok and value then old = math.max(0, parse_count(value)) end
  local count = math.min(old + 1, 9999)
  local packed = string.format("c=%d d=0 t=0", count)
  pcall(function() db:update(key, packed) end)
end

-- -------------------------------------------------------------------- 查询

--- 由完整上文得到若干候选上文（完整文本以及其末尾 8/6/4/2/1 字）。
local function context_prefixes(text)
  local cps = {}
  for _, cp in utf8.codes(text) do cps[#cps + 1] = cp end
  local result = {}
  local seen = {}
  local function add(n)
    if n < 1 or n > #cps or seen[n] then return end
    seen[n] = true
    local chars = {}
    for i = #cps - n + 1, #cps do chars[#chars + 1] = utf8.char(cps[i]) end
    result[#result + 1] = table.concat(chars)
  end
  add(#cps)
  for _, n in ipairs({ 8, 6, 4, 2, 1 }) do add(n) end
  return result
end

local function add_score(scores, order, rank, word, score)
  if type(word) ~= "string" or word == "" then return end
  if scores[word] == nil then
    order[#order + 1] = word
    rank[word] = #order
    scores[word] = score
  elseif score > scores[word] then
    scores[word] = score
  end
end

--- 查询联想词，返回按分数降序排列的 { {text=..., score=...}, ... }。
function M.predict(state, text)
  local cfg = state.config or { max_candidates = 5 }
  local scores, order, rank = {}, {}, {}
  local prefixes = context_prefixes(text)
  local db = get_db(state)
  for idx, prefix in ipairs(prefixes) do
    local penalty = (idx - 1) * 5
    local data = static_data[prefix]
    if data then
      for word, weight in pairs(data) do
        if word ~= prefix then
          add_score(scores, order, rank, word, 1000 + (tonumber(weight) or 100) - penalty)
        end
      end
    end
    if db then
      local ok, rows = pcall(function() return db:query(prefix .. SEP) end)
      if ok and rows then
        local prefix_bytes = #prefix
        pcall(function()
          for key, value in rows:iter() do
            local word = key:sub(prefix_bytes + 2)
            local count = parse_count(value)
            if count > 0 and word ~= "" and word ~= prefix then
              local score = 1060 + math.min(count, 50) * 40 - penalty
              add_score(scores, order, rank, word, score)
            end
          end
        end)
      end
    end
  end
  table.sort(order, function(a, b)
    if scores[a] ~= scores[b] then return scores[a] > scores[b] end
    return rank[a] < rank[b]
  end)
  local list = {}
  local maxc = math.min(tonumber(cfg.max_candidates) or 5, 9)
  for i = 1, math.min(#order, maxc) do
    local word = order[i]
    list[#list + 1] = { text = word, score = scores[word] }
  end
  return list
end

-- ------------------------------------------------------------------ 占位段

function M.has_panel(ctx)
  if not ctx then return false end
  local ok, seg = pcall(function() return ctx.composition:back() end)
  return ok and seg ~= nil and seg:has_tag(TAG)
end

function M.option_on(ctx, name)
  local ok, value = pcall(function() return ctx:get_option(name) end)
  return ok and value
end

function M.clear_panel(state, ctx)
  state.panel = nil
  state.depth = 0
  state.pending = nil
  if ctx and M.has_panel(ctx) then
    pcall(function() ctx:clear() end)
  end
end

local function show_panel(state, ctx, text)
  local list = M.predict(state, text)
  if #list == 0 then return false end
  local ok, added = pcall(function()
    local seg = Segment(0, 0)
    seg.tags = { placeholder = true, prediction = true, [TAG] = true }
    return ctx.composition:toSegmentation():add_segment(seg)
  end)
  if ok and added then
    state.panel = list
    return true
  end
  return false
end

--- 提交联想候选（index 从 1 开始）。
function M.commit_prediction(state, env, ctx, index)
  local item = state.panel and state.panel[index]
  if not item then return false end
  local text = item.text
  local depth = state.depth
  state.panel = nil
  state.pending = nil
  state.manual = { text = text, depth = depth }
  ctx:clear()
  env.engine:commit_text(text)
  -- 若 commit_notifier 没有同步触发，则在这里补做学习与链式查询。
  if state.manual and state.manual.text == text then
    local manual = state.manual
    state.manual = nil
    M.finish_commit(state, env, ctx, manual.text, manual.depth)
  end
  state.refresh = true
  return true
end

function M.refresh(state, ctx)
  if not state.refresh then return end
  state.refresh = false
  pcall(function() ctx:refresh_non_confirmed_composition() end)
end

-- -------------------------------------------------------- 上屏与上下文更新

--- 处理一次正常上屏（来自用户选词）。
function M.finish_commit(state, env, ctx, text, depth)
  local cfg = state.config
  if not cfg then return end
  local now = now_ms()
  if not M.option_on(ctx, "prediction") or M.option_on(ctx, "ascii_mode") then
    state.prev_commit = nil
    state.pending = nil
    return
  end
  if not han_length(text) then
    -- 标点、英文、数字等会切断联想上文。
    state.prev_commit = nil
    state.pending = nil
    return
  end
  local prev = state.prev_commit
  if prev and (now - state.prev_ms) > CONTEXT_TIMEOUT_MS then prev = nil end
  if prev and prev ~= text then
    M.learn(state, prev, text)
  end
  state.prev_commit = text
  state.prev_ms = now
  local next_depth = depth + 1
  if next_depth <= cfg.max_iterations then
    state.pending = { text = text, depth = next_depth }
  else
    state.pending = nil
  end
end

function M.on_commit(env, ctx)
  local state = M.state(env)
  M.configure(state, env)
  local text = ctx:get_commit_text()
  if not text or text == "" then return end
  local now = now_ms()
  -- 某些前端会在同一时刻重复发出 commit 通知，做一次去重。
  if state.last_commit == text and (now - state.last_commit_ms) < 15 then return end
  state.last_commit, state.last_commit_ms = text, now

  if state.manual and state.manual.text == text then
    local manual = state.manual
    state.manual = nil
    state.panel = nil
    M.finish_commit(state, env, ctx, text, manual.depth)
  else
    state.panel = nil
    M.finish_commit(state, env, ctx, text, 0)
  end
end

function M.on_update(env, ctx)
  local state = M.state(env)
  M.configure(state, env)
  if state.pending then
    local req = state.pending
    state.pending = nil
    if M.option_on(ctx, "prediction")
      and ctx.input == ""
      and ctx.composition:empty()
      and not M.option_on(ctx, "ascii_mode")
    then
      if show_panel(state, ctx, req.text) then
        state.depth = req.depth
      else
        state.depth = 0
      end
    end
  elseif state.panel and (ctx.input ~= "" or not M.has_panel(ctx)) then
    state.panel = nil
    state.depth = 0
  end
end

function M.on_option(env, ctx, name)
  local state = M.state(env)
  if name == "prediction" then
    if not M.option_on(ctx, "prediction") then
      M.clear_panel(state, ctx)
      state.prev_commit = nil
    end
  elseif name == "ascii_mode" then
    if M.option_on(ctx, "ascii_mode") then
      M.clear_panel(state, ctx)
    end
  end
end

return M
