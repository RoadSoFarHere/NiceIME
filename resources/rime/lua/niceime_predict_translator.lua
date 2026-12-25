-- NiceIME 联想输入 · 翻译器
-- 只在联想占位段上产出候选；普通输入不会调用到这里。

local core = require("niceime_predict_core")

local T = {}

function T.func(input, seg, env)
  if input ~= "" then return end
  if not seg:has_tag("niceime_prediction") then return end
  local state = core.state(env)
  if not state.panel then return end
  for _, item in ipairs(state.panel) do
    local cand = Candidate("niceime_predict", seg.start, seg._end, item.text, "")
    cand.quality = item.score or 0
    yield(cand)
  end
end

return T
