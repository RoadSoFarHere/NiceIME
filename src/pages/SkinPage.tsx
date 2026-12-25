import { useState } from "react";
import { CandidatePanel } from "../components/CandidatePanel";
import { FootbarNote } from "../components/FootbarNote";
import { Icon } from "../components/Icon";
import { Badge, Button, Card, PageHeader, RangeField, SectionHeading, Segmented, Toggle } from "../components/Ui";
import { cx } from "../lib/format";
import { useSystemDark } from "../lib/useSystemDark";
import type { AppearanceSyncState, Overview, Settings, ThemePreset } from "../types";

interface SkinPageProps {
  overview: Overview;
  settings: Settings;
  appearanceState: AppearanceSyncState;
  onChange: (next: Settings) => void;
  showTips: boolean;
}

const APPEARANCE_BADGE: Record<
  AppearanceSyncState,
  { tone: "neutral" | "green" | "red" | "amber"; label: string }
> = {
  idle: { tone: "neutral", label: "外观修改后自动生效" },
  pending: { tone: "amber", label: "正在保存外观…" },
  applying: { tone: "amber", label: "正在应用外观…" },
  applied: { tone: "green", label: "外观已自动生效" },
  error: { tone: "red", label: "外观应用失败" },
};

const FONT_CANDIDATES = [
  "Noto Sans CJK SC",
  "Noto Serif CJK SC",
  "Noto Sans SC",
  "Source Han Sans SC",
  "WenQuanYi Micro Hei",
  "Droid Sans Fallback",
  "PingFang SC",
  "Microsoft YaHei",
];

const PREEDIT_STYLES: Array<{ value: string; label: string; hint: string }> = [
  { value: "preview", label: "候选内高亮", hint: "预编辑文本以强调色显示在候选窗顶部" },
  { value: "composition", label: "随候选显示", hint: "预编辑与候选合并为紧凑样式" },
];

function ThemeCard({
  theme,
  active,
  onSelect,
  roleLabel,
  cornerRadius,
  shadow,
}: {
  theme: ThemePreset;
  active: boolean;
  onSelect: () => void;
  roleLabel?: string;
  cornerRadius: number;
  shadow: boolean;
}) {
  const t = theme.tokens;
  return (
    <button
      type="button"
      role="radio"
      aria-checked={active}
      className={cx("theme-card", active && "is-active")}
      onClick={onSelect}
    >
      <div className="theme-swatch" style={{ background: t.surface, borderColor: t.border }}>
        <div
          className="theme-swatch-panel"
          style={{
            background: t.background,
            borderColor: t.border,
            borderRadius: `${Math.min(8, Math.max(0, cornerRadius))}px`,
            boxShadow: shadow ? `0 8px 16px -10px ${t.shadow}` : "none",
          }}
        >
          <div className="theme-swatch-preedit" style={{ color: t.preedit, fontFamily: '"JetBrains Mono", monospace' }}>
            ni hao
          </div>
          <div className="theme-swatch-row">
            <span className="theme-swatch-chip" style={{ background: t.highlightBg, color: t.highlightText }}>
              <i>1</i>你好
            </span>
            <span className="theme-swatch-plain" style={{ color: t.text }}>
              <i style={{ color: t.muted }}>2</i>你号
            </span>
            <span className="theme-swatch-plain" style={{ color: t.text }}>
              <i style={{ color: t.muted }}>3</i>拟好
            </span>
          </div>
          <div className="theme-swatch-foot" style={{ borderColor: t.border }}>
            <span style={{ background: t.accent }} />
            <span style={{ color: t.page }}>1 / 3</span>
          </div>
        </div>
        <div className="theme-swatch-dots">
          <span style={{ background: t.accent }} title="强调色" />
          <span style={{ background: t.text }} title="正文色" />
          <span style={{ background: t.highlightBg }} title="高亮底色" />
          <span style={{ background: t.border }} title="描边色" />
        </div>
      </div>
      <div className="theme-meta">
        <div className="theme-name-row">
          <span className="theme-name">{theme.name}</span>
          {theme.isDark ? (
            <span className="theme-mode">
              <Icon name="moon" size={11} /> 深色
            </span>
          ) : (
            <span className="theme-mode">
              <Icon name="sun" size={11} /> 浅色
            </span>
          )}
          {roleLabel ? <span className="theme-role mono">{roleLabel}</span> : null}
        </div>
        <div className="theme-subtitle">{theme.subtitle}</div>
        <div className="theme-tags mono">
          <span>{theme.id}</span>
          <span>IBus · {t.ibusScheme}</span>
        </div>
      </div>
      <span className="theme-check" aria-hidden="true">
        {active ? <Icon name="check" size={13} strokeWidth={2.6} /> : null}
      </span>
    </button>
  );
}

export function SkinPage({
  overview,
  settings,
  appearanceState,
  onChange,
  showTips,
}: SkinPageProps) {
  const { themes } = overview;
  const systemDark = useSystemDark();
  const skin = settings.skin;
  const [customFont, setCustomFont] = useState("");
  const [previewVertical, setPreviewVertical] = useState(false);

  const isSystemDark = skin.followSystemDark && systemDark;
  const activeThemeId = isSystemDark ? skin.darkPreset : skin.preset;
  const activeTheme = themes.find((t) => t.id === activeThemeId) ?? themes[0];
  const lightTheme = themes.find((t) => t.id === skin.preset) ?? themes[0];
  const darkTheme = themes.find((t) => t.id === skin.darkPreset) ?? themes[1] ?? themes[0];

  const patchSkin = (partial: Partial<Settings["skin"]>) =>
    onChange({ ...settings, skin: { ...settings.skin, ...partial } });

  const setPreset = (id: string) => {
    const next = themes.find((t) => t.id === id);
    if (!next) return;
    // Choosing a light theme while 跟随系统深色 is enabled would have no visible
    // effect in light mode; that's expected. Choosing a dark theme for the main
    // preset switches the follow-system-dark mode off so the choice is visible.
    if (next.isDark && skin.followSystemDark) {
      patchSkin({ preset: id, followSystemDark: false });
      return;
    }
    patchSkin({ preset: id });
  };

  const setDarkPreset = (id: string) => {
    const next = themes.find((t) => t.id === id);
    if (!next) return;
    patchSkin({ darkPreset: id, followSystemDark: true });
  };

  const commitCustomFont = () => {
    const cleaned = customFont.replace(/["\r\n]/g, "").trim();
    if (!cleaned) return;
    patchSkin({ fontFamily: cleaned.slice(0, 60) });
    setCustomFont("");
  };

  const previewLayout = previewVertical ? "vertical" : skin.layout;
  const previewText = skin.layout === "vertical" ? "纵向排列" : "横向排列";
  const appearanceBadge = APPEARANCE_BADGE[appearanceState];

  return (
    <div className="page">
      <PageHeader
        overline="APPEARANCE · 皮肤外观"
        title="皮肤外观"
        subtitle="选择候选窗主题、排列方式、字体、圆角与阴影，并实时预览。皮肤与字号修改后会自动写入并重新加载输入法，无需手动点击重启或应用。"
        actions={
          <Badge tone={appearanceBadge.tone} dot>
            {appearanceBadge.label}
          </Badge>
        }
      />

      <Card>
        <SectionHeading
          overline="THEMES"
          title="候选窗主题"
          description={`${themes.length} 套主题：既有晨雾、松烟等新中式配色，也有月白（macOS 通透风）与黛蓝、绛檀、霜华、玄金、茶白等高级感配色。点击任意主题即可在页面内实时查看。`}
          aside={
            activeTheme ? (
              <Badge tone={activeTheme.isDark ? "ink" : "terra"} icon={activeTheme.isDark ? "moon" : "sun"}>
                当前生效：{activeTheme.name}
              </Badge>
            ) : undefined
          }
        />
        <div className="theme-grid" role="radiogroup" aria-label="皮肤主题">
          {themes.map((theme) => {
            const active = theme.id === activeThemeId;
            let roleLabel: string | undefined;
            if (skin.followSystemDark && theme.id === skin.darkPreset) roleLabel = "深色方案";
            else if (theme.id === skin.preset) roleLabel = "主主题";
            return (
              <ThemeCard
                key={theme.id}
                theme={theme}
                active={active}
                roleLabel={roleLabel}
                cornerRadius={skin.cornerRadius}
                shadow={skin.shadow}
                onSelect={() => setPreset(theme.id)}
              />
            );
          })}
        </div>

        <div className="follow-dark">
          <Toggle
            checked={skin.followSystemDark}
            onChange={(value) => patchSkin({ followSystemDark: value })}
            label="跟随系统深浅色"
            description="系统处于深色模式时自动改用深色方案；浅色模式仍使用上方选择的主主题。"
          />
          <div className={cx("dark-picker", !skin.followSystemDark && "is-dim")} aria-disabled={!skin.followSystemDark}>
            <span className="dark-picker-label">
              <Icon name="moon" size={14} /> 深色方案
              {isSystemDark ? <em className="dark-live">当前系统为深色</em> : null}
            </span>
            <div className="dark-picker-options" role="radiogroup" aria-label="深色方案">
              {themes
                .filter((t) => t.isDark)
                .map((theme) => {
                  const checked = skin.darkPreset === theme.id;
                  return (
                    <button
                      key={theme.id}
                      type="button"
                      role="radio"
                      aria-checked={checked}
                      disabled={!skin.followSystemDark}
                      className={cx("dark-option", checked && "is-active")}
                      onClick={() => setDarkPreset(theme.id)}
                    >
                      <span
                        className="dark-option-swatch"
                        style={{
                          background: theme.tokens.background,
                          borderColor: theme.tokens.border,
                          color: theme.tokens.text,
                        }}
                      >
                        <i style={{ background: theme.tokens.accent }} />
                        <i style={{ background: theme.tokens.highlightBg }} />
                      </span>
                      <span>{theme.name}</span>
                      {checked ? <Icon name="check" size={13} strokeWidth={2.4} /> : null}
                    </button>
                  );
                })}
            </div>
          </div>
        </div>
        <p className="card-footnote">
          <Icon name="info" size={14} />
          <span>
            主主题当前为「{lightTheme.name}」，深色方案为「{darkTheme.name}」。
            {skin.followSystemDark
              ? " 跟随系统已开启：部署时会按当前系统深浅色写入实际生效的主题。"
              : " 未开启跟随系统时，始终使用主主题。"}
          </span>
        </p>
      </Card>

      <div className="two-col two-col-wide">
        <Card>
          <SectionHeading
            overline="CANDIDATE WINDOW"
            title="候选窗设置"
            description="控制候选窗的排列方向、字体、字号、圆角、阴影与预编辑显示方式；修改后自动生效。"
          />
          <div className="skin-settings">
            <div className="setting-block">
              <div className="field-label">候选排列</div>
              <div className="field-hint">横向适合宽屏与短词输入；纵向更接近传统输入法列表。</div>
              <Segmented
                ariaLabel="候选排列方式"
                value={skin.layout === "vertical" ? "vertical" : "horizontal"}
                options={[
                  { value: "horizontal", label: "横向", icon: "layout-h" },
                  { value: "vertical", label: "纵向", icon: "layout-v" },
                ]}
                onChange={(value) => {
                  patchSkin({ layout: value });
                  setPreviewVertical(false);
                }}
              />
            </div>

            <div className="setting-block">
              <div className="field-label">候选字体</div>
              <div className="field-hint">优先使用系统已安装的字体；未安装时回退到 Noto Sans CJK SC。</div>
              <div className="font-row">
                <input
                  className="text-input mono"
                  type="text"
                  list="niceime-fonts"
                  placeholder={skin.fontFamily}
                  value={customFont}
                  onChange={(event) => setCustomFont(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") {
                      event.preventDefault();
                      commitCustomFont();
                    }
                  }}
                  aria-label="自定义字体名称"
                />
                <datalist id="niceime-fonts">
                  {FONT_CANDIDATES.map((font) => (
                    <option key={font} value={font} />
                  ))}
                </datalist>
                <Button variant="secondary" icon="check" onClick={commitCustomFont} disabled={!customFont.trim()}>
                  使用
                </Button>
              </div>
              <div className="font-chips">
                {FONT_CANDIDATES.slice(0, 6).map((font) => (
                  <button
                    key={font}
                    type="button"
                    className={cx("font-chip", skin.fontFamily === font && "is-active")}
                    onClick={() => patchSkin({ fontFamily: font })}
                  >
                    {font}
                  </button>
                ))}
              </div>
              <div className="font-current">
                当前字体：<span className="mono">{skin.fontFamily}</span>
              </div>
            </div>

            <RangeField
              label="候选字号"
              hint="候选词与预编辑文字的大小（10–28 px），调整后自动生效。"
              value={skin.fontSize}
              min={10}
              max={28}
              onChange={(value) => patchSkin({ fontSize: value })}
              format={(value) => `${value} px`}
            />

            <RangeField
              label="候选框圆角"
              hint="候选窗四角的圆润程度（0–8 px），0 为直角；选中项圆角会随外框同心变化，调整后自动生效。"
              value={skin.cornerRadius}
              min={0}
              max={8}
              onChange={(value) => patchSkin({ cornerRadius: value })}
              format={(value) => `${value} px`}
            />

            <Toggle
              checked={skin.shadow}
              onChange={(value) => patchSkin({ shadow: value })}
              label="候选框阴影"
              description="在候选窗下方绘制柔和投影，增强候选框与背景之间的层次感，调整后自动生效。"
            />

            <Toggle
              checked={skin.inlinePreedit}
              onChange={(value) => patchSkin({ inlinePreedit: value })}
              label="行内预编辑"
              description="开启后，正在输入的拼音会直接显示在应用输入框的光标处；关闭后，拼音会显示在候选窗顶部。修改后自动生效。"
            />

            <div className={cx("setting-block", !skin.inlinePreedit && "is-dim")}>
              <div className="field-label">预编辑样式（IBus）</div>
              <div className="field-hint">仅对 IBus Rime 生效，决定拼音在候选框中的呈现方式；Fcitx 5 使用系统级行内预编辑开关。</div>
              <Segmented
                ariaLabel="预编辑样式"
                value={skin.preeditStyle === "composition" ? "composition" : "preview"}
                options={PREEDIT_STYLES.map((item) => ({ value: item.value, label: item.label, hint: item.hint }))}
                onChange={(value) => patchSkin({ preeditStyle: value })}
              />
            </div>
          </div>
        </Card>

        <div className="stack">
          <Card className="preview-card skin-preview-card">
            <SectionHeading
              overline="LIVE PREVIEW"
              title="实时预览"
              description={`${activeTheme?.name ?? "主题"} · ${previewLayout === "vertical" ? "纵向" : "横向"}排列 · ${skin.fontSize}px`}
              aside={
                <div className="preview-toggle">
                  <button
                    type="button"
                    className={cx("mini-toggle-btn", !previewVertical && "is-active")}
                    title="以当前排列方式预览"
                    onClick={() => setPreviewVertical(false)}
                  >
                    当前
                  </button>
                  <button
                    type="button"
                    className={cx("mini-toggle-btn", previewVertical && "is-active")}
                    title="临时切到纵向查看"
                    onClick={() => setPreviewVertical(true)}
                  >
                    纵向
                  </button>
                </div>
              }
            />
            <div
              className={cx("preview-canvas skin-canvas", activeTheme?.isDark && "is-dark-canvas")}
              style={{
                background: activeTheme?.isDark ? "#0f1513" : undefined,
              }}
            >
              <div className="preview-typed" style={{ color: activeTheme?.isDark ? "#cfd8d3" : undefined }}>
                <span>上屏文字：</span>
                <strong>今天天气</strong>
                <span className="preview-caret" style={{ background: activeTheme?.tokens.accent }} />
              </div>
              <CandidatePanel
                tokens={activeTheme?.tokens ?? fallbackTokens()}
                preedit="zhen de hen hao"
                candidates={["真的很好", "真的很号", "真得很好", "真的很豪", "榛的很好", "真的很耗"]}
                assoc={["看", "听", "用", "吃"]}
                onPickAssoc={() => undefined}
                layout={previewLayout}
                fontFamily={skin.fontFamily}
                fontSize={skin.fontSize}
                inlinePreedit={skin.inlinePreedit}
                preeditStyle={skin.preeditStyle}
          cornerRadius={skin.cornerRadius}
          shadow={skin.shadow}
                activeIndex={0}
                pageLabel="第 1 页"
              />
            </div>
            <div className="preview-note">
              <Icon name="info" size={14} />
              <span>
                {previewText}预览使用的是{activeTheme?.isDark ? "深色画布" : "浅色画布"}；
                修改会自动写入 Fcitx 5 的 niceime-{activeTheme?.id ?? "chenwu"} 主题（含圆角与阴影图片）并重新加载，无需手动重启。
              </span>
            </div>
          </Card>

          <Card>
            <SectionHeading
              overline="OUTPUT"
              title="皮肤会写入哪里"
              description="不同输入法框架对候选窗皮肤的支持程度不同。"
            />
            <ul className="write-list">
              <li>
                <span className="write-badge">Fcitx 5</span>
                <div>
                  <strong>完整生效</strong>
                  <p>
                    写入 ~/.local/share/fcitx5/themes/niceime-{activeTheme?.id ?? "chenwu"}/ 下的 theme.conf 与
                    panel.png（圆角、描边、阴影），并在 classicui.conf 中设置 Theme、字体、字号、纵向候选与强调色，
                    随后通知 Fcitx 5 重新加载；修改皮肤或字号会自动完成这一流程。
                  </p>
                </div>
              </li>
              <li>
                <span className="write-badge">IBus</span>
                <div>
                  <strong>部分生效</strong>
                  <p>
                    写入 ~/.config/ibus/rime/ibus_rime.yaml：排列方向、行内预编辑与配色方案「
                    {activeTheme?.tokens.ibusScheme ?? "azure"}」。字体与精确配色由 IBus 自身主题控制。
                  </p>
                </div>
              </li>
              <li>
                <span className="write-badge">Fcitx 4</span>
                <div>
                  <strong>仅方案与配置</strong>
                  <p>旧版 Fcitx 4 外观跟随系统经典皮肤，NiceIME 只写入 Rime 方案、词库与联想脚本。</p>
                </div>
              </li>
            </ul>
          </Card>
        </div>
      </div>

      <FootbarNote storageKey="skin" enabled={showTips}>
        皮肤、字号、圆角与阴影修改后会自动写入并通知 Fcitx 5 重新加载，生效后会有通知；最终效果以 Fcitx 5 候选窗为准，可在「状态概览」页的打字练习中预览。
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
