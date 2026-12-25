import { useEffect, useState } from "react";
import { Badge, Card, PageHeader, SectionHeading, Segmented, Toggle } from "../components/Ui";
import { Icon } from "../components/Icon";
import { resetFootbarDismissals } from "../components/FootbarNote";
import { cx } from "../lib/format";
import { getTrayIconMode, setTrayIconMode } from "../lib/api";
import type { UiPrefs } from "../lib/uiPrefs";
import type { Overview, Settings } from "../types";

interface PersonalizePageProps {
  overview: Overview;
  settings: Settings;
  prefs: UiPrefs;
  onChange: (next: UiPrefs) => void;
  onToast: (kind: "info" | "success" | "error" | "warn", message: string) => void;
}

export function PersonalizePage({ overview, settings, prefs, onChange, onToast }: PersonalizePageProps) {
  const { themes } = overview;
  const [trayMode, setTrayMode] = useState<string>("default");
  const [trayBusy, setTrayBusy] = useState(false);

  useEffect(() => {
    let alive = true;
    getTrayIconMode()
      .then((mode) => alive && setTrayMode(mode))
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, []);

  const changeTrayMode = async (mode: string) => {
    if (mode === trayMode || trayBusy) return;
    setTrayBusy(true);
    try {
      const message = await setTrayIconMode(mode);
      setTrayMode(mode);
      onToast("success", `托盘图标已切换：${message}`);
    } catch (err) {
      onToast("error", `设置托盘图标失败：${err instanceof Error ? err.message : String(err)}`);
    } finally {
      setTrayBusy(false);
    }
  };

  const followingId =
    settings.skin.followSystemDark &&
    window.matchMedia?.("(prefers-color-scheme: dark)").matches
      ? settings.skin.darkPreset
      : settings.skin.preset;
  const activeId = prefs.followSkin ? followingId : prefs.preset || followingId;
  const activeTheme = themes.find((t) => t.id === activeId);

  const toggleFollow = (value: boolean) => {
    onChange({ ...prefs, followSkin: value, preset: value ? "" : prefs.preset || followingId });
  };

  const toggleTips = (value: boolean) => {
    if (value) resetFootbarDismissals();
    onChange({ ...prefs, showTips: value });
  };

  return (
    <div className="page">
      <PageHeader
        overline="PERSONALIZE · 个性化"
        title="个性化"
        subtitle="决定 NiceIME 配置台自身的外观与提示行为。这里的选择只影响本应用界面，不会改动输入法候选窗的皮肤。"
        actions={
          <Badge tone="green" dot>
            {prefs.followSkin ? "界面跟随输入法皮肤" : `界面固定为「${activeTheme?.name ?? "默认"}」`}
          </Badge>
        }
      />

      <Card>
        <SectionHeading
          overline="APP SKIN"
          title="应用皮肤"
          description="跟随模式：给候选窗换肤时，配置台界面实时同步同一套配色、字体与阴影。固定模式：界面使用你指定的皮肤，与候选窗互不影响。"
          aside={<Badge tone={prefs.followSkin ? "terra" : "neutral"}>{prefs.followSkin ? "跟随中" : "已固定"}</Badge>}
        />
        <Toggle
          checked={prefs.followSkin}
          onChange={toggleFollow}
          label="应用界面跟随输入法皮肤"
          description="开启后界面与「皮肤外观」页选择的候选窗主题保持一致。"
        />
        {!prefs.followSkin ? (
          <div className="ui-skin-grid" role="radiogroup" aria-label="应用界面皮肤">
            {themes.map((theme) => {
              const t = theme.tokens;
              const active = theme.id === activeId;
              return (
                <button
                  key={theme.id}
                  type="button"
                  role="radio"
                  aria-checked={active}
                  className={cx("ui-skin-card", active && "is-active")}
                  onClick={() => onChange({ ...prefs, preset: theme.id })}
                >
                  <span
                    className="ui-skin-swatch"
                    style={{ background: t.background, borderColor: t.border }}
                  >
                    <i style={{ background: t.accent }} />
                    <i style={{ background: t.highlightBg }} />
                    <i style={{ background: t.text }} />
                    <i style={{ background: t.surface }} />
                  </span>
                  <span className="ui-skin-name">{theme.name}</span>
                  <span className="ui-skin-sub">{theme.subtitle}</span>
                  {active ? (
                    <span className="ui-skin-check" aria-hidden="true">
                      <Icon name="check" size={13} strokeWidth={2.6} />
                    </span>
                  ) : null}
                </button>
              );
            })}
          </div>
        ) : null}
      </Card>

      <Card>
        <SectionHeading
          overline="HINTS"
          title="页面提示"
          description="「拼音与词库」「皮肤外观」页面底部有悬浮说明条，可单独点 × 关闭；在这里重新开启会恢复所有已关闭的提示。"
        />
        <Toggle
          checked={prefs.showTips}
          onChange={toggleTips}
          label="显示页面底部提示"
          description="关闭后所有页面的悬浮说明条都会隐藏；重新开启会恢复被单独关闭的提示。"
        />
      </Card>

      <Card>
        <SectionHeading
          overline="TRAY ICON"
          title="系统托盘图标"
          description="状态栏里的输入法图标默认沿用框架自带的美术字。选择 NiceIME 徽标后，会向用户图标目录写入覆盖图并重启输入法框架使其生效；切回默认即删除覆盖。注意：部分桌面（如 GNOME 的托盘扩展）会缓存旧图标，切换后若状态栏没有立即变化，请重启输入法框架，或注销并重新登录。"
          aside={<Badge tone={trayMode === "niceime" ? "terra" : "neutral"}>{trayMode === "niceime" ? "NiceIME 徽标" : "框架默认"}</Badge>}
        />
        <Segmented
          ariaLabel="系统托盘图标"
          value={trayMode}
          options={[
            { value: "default", label: "中州韵默认", hint: "跟随 Fcitx 5 / IBus 自带图标" },
            { value: "niceime", label: "NiceIME 徽标", hint: "墨绿底「拼」字标" },
          ]}
          onChange={(value) => void changeTrayMode(value)}
        />
        <p className="card-footnote">
          <Icon name="info" size={14} />
          <span>切换会重启正在运行的输入法框架，候选窗会短暂消失后恢复；个别桌面（如 GNOME 的托盘扩展）可能缓存旧图标，此时注销重登即可刷新。</span>
        </p>
      </Card>
    </div>
  );
}
