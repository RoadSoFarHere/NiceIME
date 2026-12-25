import { cx, engineLabel } from "../lib/format";
import type { Overview } from "../types";
import { Icon, type IconName } from "./Icon";

export type PageId =
  | "overview"
  | "engine"
  | "deploy"
  | "pinyin"
  | "skin"
  | "personalize"
  | "tutorial"
  | "tips"
  | "uninstall";

interface NavItem {
  id: PageId;
  label: string;
  en: string;
  icon: IconName;
}

const NAV_ITEMS: NavItem[] = [
  { id: "tutorial", label: "使用教程", en: "Guide", icon: "book" },
  { id: "overview", label: "状态概览", en: "Overview", icon: "overview" },
  { id: "engine", label: "输入引擎", en: "Input Engine", icon: "engine" },
  { id: "deploy", label: "部署引擎", en: "Deploy", icon: "deploy" },
  { id: "pinyin", label: "拼音与词库", en: "Pinyin & Lexicon", icon: "pinyin" },
  { id: "skin", label: "皮肤外观", en: "Appearance", icon: "skin" },
  { id: "personalize", label: "个性化", en: "Personalize", icon: "wand" },
  { id: "tips", label: "温馨提示", en: "Tips", icon: "star" },
  { id: "uninstall", label: "无情卸载", en: "Uninstall", icon: "trash" },
];

interface SidebarProps {
  page: PageId;
  onNavigate: (page: PageId) => void;
  overview: Overview;
  busy: boolean;
}

export function Sidebar({ page, onNavigate, overview, busy }: SidebarProps) {
  const missing = overview.dependencies.total - overview.dependencies.readyCount;
  const pending = overview.status.needsApply;
  const activeEngine =
    overview.engines.find((e) => e.active) ??
    overview.engines.find((e) => e.id === overview.activeEngine);
  const activeName = activeEngine ? activeEngine.name : engineLabel(overview.activeEngine);

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark" aria-hidden="true">
          <span>拼</span>
        </div>
        <div className="brand-text">
          <div className="brand-name">
            Nice<span>IME</span>
          </div>
          <div className="brand-tag">中文全拼 · RIME 内核</div>
        </div>
      </div>

      <div className="sidebar-section-label mono">工作台 · WORKBENCH</div>

      <nav className="nav" aria-label="主导航">
        {NAV_ITEMS.map((item) => {
          const active = item.id === page;
          let badge: React.ReactNode = null;
          if (item.id === "deploy" && missing > 0) {
            badge = <span className="nav-badge nav-badge-warn">{missing}</span>;
          } else if ((item.id === "pinyin" || item.id === "skin") && pending) {
            badge = <span className="nav-dot" title="有未应用的更改" aria-label="有未应用的更改" />;
          }
          return (
            <button
              key={item.id}
              type="button"
              className={cx("nav-item", active && "is-active")}
              aria-current={active ? "page" : undefined}
              disabled={busy && !active}
              onClick={() => onNavigate(item.id)}
            >
              <span className="nav-icon">
                <Icon name={item.icon} size={18} />
              </span>
              <span className="nav-text">
                <span className="nav-label">{item.label}</span>
                <span className="nav-en mono">{item.en}</span>
              </span>
              {badge}
            </button>
          );
        })}
      </nav>

      <div className="sidebar-foot">
        <p className="sidebar-motto">一字一句，落笔从容。</p>
        <div className="sidebar-engine-card">
          <div className="sidebar-engine-head">
            <span className="mono sidebar-engine-overline">当前引擎</span>
            <span
              className={cx(
                "status-dot",
                activeEngine?.running ? "is-live" : activeEngine?.installed ? "is-idle" : "is-off",
              )}
            />
          </div>
          <div className="sidebar-engine-name">{activeName}</div>
          <div className="sidebar-engine-meta">
            {activeEngine
              ? activeEngine.running
                ? `运行中${activeEngine.version ? ` · ${activeEngine.version}` : ""}`
                : activeEngine.installed
                  ? "已安装 · 尚未运行"
                  : "尚未安装"
              : "尚未检测到输入法框架"}
          </div>
        </div>
        <div className="sidebar-version mono">v{overview.environment.appVersion} · NICEIME</div>
      </div>
    </aside>
  );
}
