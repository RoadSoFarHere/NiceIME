-- NiceIME 联想输入 · 处理器
--
-- 负责：监听上屏事件并记录上文、在输入为空时弹出联想占位段、
-- 拦截联想栏显示期间的 1-9 / 空格 / 退格 / Esc / 字母按键。

local core = require("niceime_predict_core")

local P = {}

local KEY_BACKSPACE = 0xFF08
local KEY_ESCAPE = 0xFF1B
local KEY_RETURN = 0xFF0D
local KEY_KP_ENTER = 0xFF8D
local KEY_SPACE = 0x20

function P.init(env)
  local ctx = env.engine.context
  local state = core.state(env)
  core.configure(state, env)

  env._niceime_connections = {
    ctx.commit_notifier:connect(function(c) core.on_commit(env, c) end),
    ctx.update_notifier:connect(function(c) core.on_update(env, c) end, 1000),
    ctx.option_update_notifier:connect(function(c, name) core.on_option(env, c, name) end),
  }
end

function P.fini(env)
  if env._niceime_connections then
    for _, conn in ipairs(env._niceime_connections) do
      pcall(function() conn:disconnect() end)
    end
    env._niceime_connections = nil
  end
  core.forget(env)
end

local function is_kp_digit(code)
  return code >= 0xFFB1 and code <= 0xFFB9
end

function P.func(key, env)
  if key:release() then return 2 end

  local ctx = env.engine.context
  local state = core.state(env)

  core.refresh(state, ctx)

  if state.panel and not core.has_panel(ctx) then
    -- 用户用鼠标点选了联想候选，或前端的其他操作已经清掉了占位段。
    state.panel = nil
    state.depth = 0
  end

  if state.panel and core.has_panel(ctx) then
    local code = key.keycode
    local plain = key.modifier == 0
    local panel = state.panel

    -- 退格 / Esc：收起联想栏。
    if plain and (code == KEY_BACKSPACE or code == KEY_ESCAPE) then
      core.clear_panel(state, ctx)
      return 1
    end

    -- 空格：选第一个联想词。
    if plain and code == KEY_SPACE then
      core.commit_prediction(state, env, ctx, 1)
      return 1
    end

    -- 数字 1-9 / 小键盘 1-9：选对应联想词。
    if plain and code >= 0x31 and code <= 0x39 then
      local index = code - 0x30
      if index <= #panel then
        core.commit_prediction(state, env, ctx, index)
        return 1
      end
      return 2
    end
    if plain and is_kp_digit(code) then
      local index = code - 0xFFB0
      if index <= #panel then
        core.commit_prediction(state, env, ctx, index)
        return 1
      end
      return 2
    end

    -- 回车：只收起联想栏，回车留给应用。
    if plain and (code == KEY_RETURN or code == KEY_KP_ENTER) then
      core.clear_panel(state, ctx)
      return 2
    end

    -- 可打印字符（字母、标点等）：收起联想栏，让这个按键照常开始新输入。
    if not key:ctrl() and not key:alt() and not key:super()
      and code > 0x20 and (code < 0xFF00 or code > 0xFFFF)
    then
      core.clear_panel(state, ctx)
      return 2
    end

    -- 其余功能键 / 修饰键：保持联想栏。
    return 2
  end

  return 2
end

return P
