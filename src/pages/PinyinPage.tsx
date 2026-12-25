import { useMemo } from "react";
import { CandidatePanel } from "../components/CandidatePanel";
import { FootbarNote } from "../components/FootbarNote";
import { Icon } from "../components/Icon";
import { Badge, Card, PageHeader, RangeField, SectionHeading, Segmented, Toggle } from "../components/Ui";
import { cx } from "../lib/format";
import {
  countFuzzy,
  FUZZY_OPTIONS,
  FUZZY_PRESETS,
  fuzzyFromPreset,
  matchingFuzzyPreset,
} from "../lib/fuzzy";
import { useSystemDark } from "../lib/useSystemDark";
import type { FuzzyKey, Overview, Settings } from "../types";

interface PinyinPageProps {
  overview: Overview;
  settings: Settings;
  onChange: (next: Settings) => void;
  showTips: boolean;
}

interface Probe {
  key: FuzzyKey | "default";
  typed: string;
  plain: string[];
  fuzzy: string[];
  hint: string;
}

const PROBES: Probe[] = [
  { key: "default", typed: "nihao", plain: ["你好", "你号", "拟好"], fuzzy: ["你好", "你号", "拟好"], hint: "基础全拼候选" },
  { key: "zhZ", typed: "zidao", plain: ["资道", "字号"], fuzzy: ["知道", "资道", "指导"], hint: "平翘舌：z 也能打「知道」" },
  { key: "nL", typed: "lihao", plain: ["里好", "利好"], fuzzy: ["你好", "里好", "利好"], hint: "鼻边音：l 也能打「你好」" },
  { key: "fH", typed: "feiji", plain: ["飞机", "费集"], fuzzy: ["飞机", "灰机", "费集"], hint: "唇喉音：f 也能打「灰机」" },
  { key: "rL", typed: "leshui", plain: ["乐水", "冷水"], fuzzy: ["热水", "乐水"], hint: "r → l：l 也能打「热水」" },
  { key: "anAng", typed: "lantian", plain: ["兰天", "蓝天"], fuzzy: ["蓝天", "兰天", "南天"], hint: "an ↔ ang：an 也能打「蓝天」" },
  { key: "enEng", typed: "chenjiu", plain: ["成就", "陈旧"], fuzzy: ["陈旧", "成就"], hint: "en ↔ eng：en 也能打「成就」" },
  { key: "inIng", typed: "xinxing", plain: ["新星", "信心"], fuzzy: ["新星", "星星", "信心"], hint: "in ↔ ing：in 也能打「星星」" },
  { key: "ianIang", typed: "shijian", plain: ["时间", "事件", "实践"], fuzzy: ["时间", "事件", "时江"], hint: "ian ↔ iang：ian 也能打「时江」" },
  { key: "uanUang", typed: "guanxin", plain: ["关心", "官信"], fuzzy: ["关心", "光心", "官信"], hint: "uan ↔ uang：uan 也能打「光心」" },
];

const RULE_LINES: Record<FuzzyKey, string[]> = {
  zhZ: ["derive/^([zcs])h/$1/", "derive/^([zcs])([^h])/$1h$2/"],
  nL: ["derive/^n/l/", "derive/^l(?=[a-z])/n/"],
  fH: ["derive/^f/h/", "derive/^h(?=[a-z])/f/"],
  rL: ["derive/^r/l/"],
  anAng: ["derive/an$/ang/", "derive/ang$/an/"],
  enEng: ["derive/en$/eng/", "derive/eng$/en/"],
  inIng: ["derive/in$/ing/", "derive/ing$/in/"],
  ianIang: ["derive/ian$/iang/", "derive/iang$/ian/"],
  uanUang: ["derive/uan$/uang/", "derive/uang$/uan/"],
};

export function PinyinPage({ overview, settings, onChange, showTips }: PinyinPageProps) {
  const systemDark = useSystemDark();
  const { themes, status } = overview;
  const skin = settings.skin;
  const activeThemeId = skin.followSystemDark && systemDark ? skin.darkPreset : skin.preset;
  const theme = themes.find((t) => t.id === activeThemeId) ?? themes[0];

  const enabledCount = countFuzzy(settings.fuzzy);
  const activePreset = matchingFuzzyPreset(settings.fuzzy);

  const probe = useMemo(() => {
    const found = PROBES.find((p) => p.key !== "default" && settings.fuzzy[p.key as FuzzyKey]);
    return found ?? PROBES[0];
  }, [settings.fuzzy]);

  const candidates = probe.key === "default" ? probe.plain : settings.fuzzy[probe.key] ? probe.fuzzy : probe.plain;

  const ruleLines = useMemo(() => {
    const lines: string[] = [];
    for (const option of FUZZY_OPTIONS) {
      if (settings.fuzzy[option.key]) lines.push(...RULE_LINES[option.key]);
    }
    return lines;
  }, [settings.fuzzy]);

  const patch = (partial: Partial<Settings>) => onChange({ ...settings, ...partial });

  const choosePreset = (preset: string) => {
    if (preset === "custom") {
      patch({ fuzzyPreset: "custom" });
      return;
    }
    const fuzzy = fuzzyFromPreset(preset);
    patch({ fuzzy, fuzzyPreset: preset });
  };

  const toggleFuzzy = (key: FuzzyKey, value: boolean) => {
    const fuzzy = { ...settings.fuzzy, [key]: value };
    patch({ fuzzy, fuzzyPreset: matchingFuzzyPreset(fuzzy) });
  };

  const setAllFuzzy = (value: boolean) => {
    const fuzzy = fuzzyFromPreset(value ? "full" : "none");
    patch({ fuzzy, fuzzyPreset: value ? "full" : "none" });
  };

  return (
    <div className="page">
      <PageHeader
        overline="PINYIN & LEXICON · 拼音与词库"
        title="拼音与词库"
        subtitle="调整模糊音、联想输入与词库行为。修改会自动保存，并在后台自动写入 Rime、重新编译生效，无需手动应用。"
        actions={
          <Badge tone={status.needsApply ? "amber" : "green"} dot>
            {status.needsApply ? "正在自动同步到 Rime…" : "已与 Rime 同步"}
          </Badge>
        }
      />

      <div className="two-col two-col-wide">
        <Card>
          <SectionHeading
            overline="FUZZY Pinyin"
            title="模糊音"
            description="不区分容易混淆的声母与韵母，让普通话不够标准也能顺畅输入。启用后由 Rime 的 derive 规则在拼写阶段做归一化。"
            aside={
              <Badge tone={enabledCount > 0 ? "terra" : "neutral"}>
                {enabledCount > 0 ? `已启用 ${enabledCount} 组` : "未启用"}
              </Badge>
            }
          />

          <div className="preset-row" role="radiogroup" aria-label="模糊音预设">
            {FUZZY_PRESETS.map((preset) => {
              const active = activePreset === preset.id;
              return (
                <button
                  key={preset.id}
                  type="button"
                  role="radio"
                  aria-checked={active}
                  className={cx("preset-card", active && "is-active")}
                  onClick={() => choosePreset(preset.id)}
                >
                  <span className="preset-name">{preset.name}</span>
                  <span className="preset-desc">{preset.desc}</span>
                </button>
              );
            })}
          </div>

          <div className="fuzzy-toolbar">
            <span className="fuzzy-toolbar-text">
              共 {FUZZY_OPTIONS.length} 组可单独开关；任意组合都会自动标记为「自定义」。
            </span>
            <div className="fuzzy-toolbar-actions">
              <button type="button" className="link-btn" onClick={() => setAllFuzzy(true)}>
                全部开启
              </button>
              <span className="link-sep">·</span>
              <button type="button" className="link-btn" onClick={() => setAllFuzzy(false)}>
                全部关闭
              </button>
            </div>
          </div>

          <div className="fuzzy-grid">
            {FUZZY_OPTIONS.map((option) => {
              const checked = settings.fuzzy[option.key];
              return (
                <label
                  key={option.key}
                  className={cx("fuzzy-card", checked && "is-checked")}
                >
                  <input
                    type="checkbox"
                    className="sr-only"
                    checked={checked}
                    onChange={(event) => toggleFuzzy(option.key, event.target.checked)}
                  />
                  <span className="fuzzy-check" aria-hidden="true">
                    {checked ? <Icon name="check" size={13} strokeWidth={2.6} /> : null}
                  </span>
                  <span className="fuzzy-body">
                    <span className="fuzzy-top">
                      <span className="fuzzy-label">{option.label}</span>
                      <span className="fuzzy-group">{option.group}</span>
                    </span>
                    <span className="fuzzy-example">{option.example}</span>
                    <span className="fuzzy-desc">{option.description}</span>
                  </span>
                </label>
              );
            })}
          </div>
        </Card>

        <div className="stack">
          <Card className="preview-card">
            <SectionHeading
              overline="LIVE PREVIEW"
              title="候选效果预览"
              description={
                probe.key === "default"
                  ? "尚未启用模糊音，这里展示标准全拼的候选效果。"
                  : `输入 ${probe.typed}：${probe.hint}`
              }
            />
            <div className="preview-canvas">
              <CandidatePanel
                tokens={theme?.tokens ?? fallbackTokens()}
                preedit={probe.typed}
                candidates={candidates}
                layout={skin.layout}
                fontFamily={skin.fontFamily}
                fontSize={skin.fontSize}
                inlinePreedit={skin.inlinePreedit}
                preeditStyle={skin.preeditStyle}
          cornerRadius={skin.cornerRadius}
          shadow={skin.shadow}
                activeIndex={0}
                compact
              />
            </div>
            <div className="preview-note">
              <Icon name="info" size={14} />
              <span>
                预览只用于说明模糊音是否生效；真实候选词由 Rime 的朙月拼音与 NiceIME 扩展词库在本地排序。
              </span>
            </div>
          </Card>

          <Card>
            <SectionHeading
              overline="RULES"
              title="将写入的拼写规则"
              description="启用模糊音后，以下 derive 规则会写入 niceime_pinyin.schema.yaml 的 speller/algebra。"
              aside={<span className="mono rule-count">{ruleLines.length} 条</span>}
            />
            {ruleLines.length === 0 ? (
              <div className="rule-empty">
                <Icon name="book" size={16} />
                <span>当前未启用任何模糊音规则，Rime 将按标准全拼解析输入。</span>
              </div>
            ) : (
              <pre className="rule-code mono">
                {ruleLines.map((line, index) => (
                  <div key={`${line}-${index}`} className="rule-line">
                    <span className="rule-num">{String(index + 1).padStart(2, "0")}</span>
                    <span>{line}</span>
                  </div>
                ))}
              </pre>
            )}
          </Card>
        </div>
      </div>

      <Card>
        <SectionHeading
          overline="PREDICTION"
          title="联想输入"
          description="上屏一个字或词后，根据静态关联词表与你的个人使用习惯给出后续候选，由 librime-lua 在 Rime 内驱动。"
          aside={
            <Badge tone={settings.prediction ? "green" : "neutral"} dot>
              {settings.prediction ? "已开启" : "已关闭"}
            </Badge>
          }
        />
        <div className="settings-layout">
          <div className="settings-main">
            <Toggle
              checked={settings.prediction}
              onChange={(value) => patch({ prediction: value })}
              label="启用联想输入"
              description="输入并选词后自动给出后续联想词；关闭后不加载联想组件，候选更简洁。"
            />
            <div className={cx("settings-subgroup", !settings.prediction && "is-dim")}>
              <div className="subgroup-grid">
                <RangeField
                  label="联想候选数量"
                  hint="一次最多展示的联想词个数（1–9）"
                  value={settings.predictMax}
                  min={1}
                  max={9}
                  disabled={!settings.prediction}
                  onChange={(value) => patch({ predictMax: value })}
                  format={(value) => `${value} 个`}
                />
                <RangeField
                  label="联想轮数"
                  hint="连续联想可以往后续接的轮数（1–4）"
                  value={settings.predictRounds}
                  min={1}
                  max={4}
                  disabled={!settings.prediction}
                  onChange={(value) => patch({ predictRounds: value })}
                  format={(value) => `${value} 轮`}
                />
              </div>
              <Toggle
                checked={settings.predictLearn}
                onChange={(value) => patch({ predictLearn: value })}
                disabled={!settings.prediction}
                label="使用个人词库自学习"
                description="记录你经常连用的词语搭配到 UserDb「niceime_predict」，越打越懂你。"
              />
            </div>
          </div>

          <aside className="settings-side">
            <div className="lua-card">
              <div className="lua-card-head">
                <span className="lua-mark mono">LUA</span>
                <span className="lua-title">联想脚本</span>
              </div>
              <p>
                NiceIME 在用户的 Rime 目录写入三个 Lua 文件：<code>niceime_predict_core.lua</code>、
                <code>niceime_predict_processor.lua</code> 与 <code>niceime_predict_translator.lua</code>，
                并附带静态关联词表。
              </p>
              <div className="lua-status">
                <Icon name={overview.environment.luaAvailable ? "check-circle" : "alert"} size={15} />
                <span>
                  {overview.environment.luaAvailable
                    ? "已检测到 librime-lua，联想可正常加载"
                    : "未检测到 librime-lua；自动应用时会自动生成不含联想的方案"}
                </span>
              </div>
            </div>
          </aside>
        </div>
      </Card>

      <Card>
        <SectionHeading
          overline="ENGINE BEHAVIOR"
          title="方案与词库行为"
          description="这些选项决定 niceime_pinyin 方案的解析方式、候选数量与输出字形。"
        />
        <div className="option-grid">
          <Toggle
            checked={settings.sentence}
            onChange={(value) => patch({ sentence: value })}
            label="长句连打"
            description="按整句切分拼音，适合连续输入较长句子。"
          />
          <Toggle
            checked={settings.wordCompletion}
            onChange={(value) => patch({ wordCompletion: value })}
            label="词语补全"
            description="输入不完整拼音时也尝试给出常用词语。"
          />
          <Toggle
            checked={settings.userDict}
            onChange={(value) => patch({ userDict: value })}
            label="用户词库"
            description="记住你选过的词与自造词，提升长尾词语的候选位置。"
          />
          <Toggle
            checked={settings.simplified}
            onChange={(value) => patch({ simplified: value })}
            label="简体中文输出"
            description="启用 OpenCC 简繁转换，优先输出简体字形。"
          />
          <Toggle
            checked={settings.chinesePunct}
            onChange={(value) => patch({ chinesePunct: value })}
            label="中文标点"
            description="在中文状态下输入标点时自动转换为全角中文标点。"
          />
          <div className="option-range">
            <RangeField
              label="每页候选数"
              hint="候选窗每页展示的候选词数量（3–9）"
              value={settings.pageSize}
              min={3}
              max={9}
              onChange={(value) => patch({ pageSize: value })}
              format={(value) => `${value} 项`}
            />
          </div>
        </div>
      </Card>

      <div className="two-col">
        <Card>
          <SectionHeading
            overline="LEXICON"
            title="词库构成"
            description="NiceIME 不替换 Rime 的基础词库，而是在方案中挂接扩展词库。"
          />
          <div className="lexicon-list">
            <div className="lexicon-item">
              <span className="lexicon-tag mono">BASE</span>
              <div>
                <strong>朙月拼音 · luna_pinyin</strong>
                <p>使用系统 Rime 数据中的朙月拼音词典与 OpenCC 简繁数据，词量充足。</p>
              </div>
            </div>
            <div className="lexicon-item">
              <span className="lexicon-tag lexicon-tag-accent mono">EXTRA</span>
              <div>
                <strong>NiceIME 扩展词库 · niceime.extra.dict.yaml</strong>
                <p>补充输入法常用词、皮肤与界面术语、新词与地名，可自由追加词条后重新应用。</p>
              </div>
            </div>
            <div className="lexicon-item">
              <span className="lexicon-tag mono">USER</span>
              <div>
                <strong>用户词库 · 自学习</strong>
                <p>{settings.userDict ? "已开启，选过的词会被 Rime 记入用户词典。" : "已关闭，不记录新的用户词。"}</p>
              </div>
            </div>
            <div className="lexicon-item">
              <span className="lexicon-tag mono">ASSOC</span>
              <div>
                <strong>关联词表 · niceime_assoc_data.lua</strong>
                <p>
                  {settings.prediction
                    ? `已开启，静态词表与自学习搭配共同参与联想，每次最多 ${settings.predictMax} 个。`
                    : "联想关闭时不会加入方案。"}
                </p>
              </div>
            </div>
          </div>
        </Card>

        <Card>
          <SectionHeading
            overline="MODES"
            title="简繁与标点"
            description="输出字形与标点在编译方案时生效，修改后会自动重新编译。"
          />
          <Segmented
            ariaLabel="输出字形"
            value={settings.simplified ? "simplified" : "original"}
            options={[
              { value: "simplified", label: "简体优先", hint: "默认，适合大陆用户" },
              { value: "original", label: "保持原样", hint: "朙月拼音原始字形" },
            ]}
            onChange={(value) => patch({ simplified: value === "simplified" })}
          />
          <div className="spacer" />
          <Segmented
            ariaLabel="标点模式"
            value={settings.chinesePunct ? "chinese" : "latin"}
            options={[
              { value: "chinese", label: "中文标点", hint: "，。？！全角符号" },
              { value: "latin", label: "英文标点", hint: "保持半角" },
            ]}
            onChange={(value) => patch({ chinesePunct: value === "chinese" })}
          />
          <p className="card-footnote">
            <Icon name="info" size={14} />
            <span>
              当前方案：每页 {settings.pageSize} 项 · {settings.sentence ? "长句连打开" : "长句连打关"} ·{" "}
              {settings.wordCompletion ? "词语补全开" : "词语补全关"}。
            </span>
          </p>
        </Card>
      </div>

      <FootbarNote storageKey="pinyin" enabled={showTips}>
        设置会自动保存；修改停下来后，NiceIME 会自动重新生成 Rime 方案并编译生效，完成时会弹出通知。
      </FootbarNote>
    </div>
  );
}

function fallbackTokens() {
  return {
    background: "#FFFDF8",
    surface: "#F6F0E6",
    text: "#26231E",
    muted: "#8A8175",
    accent: "#C15B3F",
    highlightBg: "#F6E2D7",
    highlightText: "#A8432B",
    border: "#E5DACB",
    preedit: "#B0533A",
    page: "#A39A8C",
    shadow: "rgba(41, 31, 20, 0.16)",
    ibusScheme: "azure",
  };
}
