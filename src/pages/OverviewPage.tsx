import { Badge, Button, Card, SectionHeading } from "../components/Ui";
import { Icon, type IconName } from "../components/Icon";
import { TypingDemo } from "../components/TypingDemo";
import { countFuzzy } from "../lib/fuzzy";
import { FUZZY_PRESET_LABELS, engineLabel, formatDate } from "../lib/format";
import type { PageId } from "../components/Sidebar";
import type { Overview, Settings } from "../types";

interface OverviewPageProps {
  overview: Overview;
  settings: Settings;
  busy: boolean;
  onDeploy: () => void;
  onNavigate: (page: PageId) => void;
}

export function OverviewPage({
  overview,
  settings,
  busy,
  onDeploy,
  onNavigate,
}: OverviewPageProps) {
  const { status, dependencies, environment, themes, engines } = overview;
  const activeEngine =
    engines.find((e) => e.active) ?? engines.find((e) => e.id === overview.activeEngine);
  const activeTheme = themes.find((t) => t.id === settings.skin.preset) ?? themes[0];
  const fuzzyCount = countFuzzy(settings.fuzzy);
  const depsMissing = !dependencies.allReady;
  const ready = status.deployed && !status.needsApply && !depsMissing;

  const headline = depsMissing
    ? "先把 Rime 的运行环境准备好。"
    : !status.deployed
      ? "把中文输入，安放得恰到好处。"
      : status.needsApply
        ? "设置已调整，正在自动应用到 Rime。"
        : "一切就绪，落笔即文章。";

  const lede = depsMissing
    ? `检测到有 ${dependencies.total - dependencies.readyCount} 项运行依赖尚未安装。一键部署会自动安装 Rime、Fcitx 5 / IBus 及 Lua 插件，并编译 NiceIME 的全拼方案。`
    : !status.deployed
      ? "一键部署会安装 Rime 运行依赖、生成 NiceIME 全拼方案与词库、启用联想脚本并写入候选窗皮肤，全部步骤都会显示进度。"
      : status.needsApply
        ? "你在拼音、联想或皮肤页面的调整已自动保存，NiceIME 会在后台重新生成 Rime 方案并编译生效，无需任何手动操作。"
        : `NiceIME 正在使用 ${activeEngine?.name ?? engineLabel(status.activeEngine)}，候选窗皮肤为「${activeTheme?.name ?? settings.skin.preset}」。继续调整设置，或在下方直接试打一段。`;

  const primaryDeploy = depsMissing || !status.deployed;

  const fuzzyLabels = settings.fuzzy;
  const enabledFuzzyNames = [
    fuzzyLabels.zhZ ? "zh/z" : null,
    fuzzyLabels.nL ? "n/l" : null,
    fuzzyLabels.fH ? "f/h" : null,
    fuzzyLabels.rL ? "r/l" : null,
    fuzzyLabels.anAng ? "an/ang" : null,
    fuzzyLabels.enEng ? "en/eng" : null,
    fuzzyLabels.inIng ? "in/ing" : null,
    fuzzyLabels.ianIang ? "ian/iang" : null,
    fuzzyLabels.uanUang ? "uan/uang" : null,
  ].filter(Boolean) as string[];

  const quickCards: Array<{
    page: PageId;
    icon: IconName;
    overline: string;
    title: string;
    desc: string;
    chips: string[];
  }> = [
    {
      page: "pinyin",
      icon: "sparkles",
      overline: "Fuzzy Pinyin",
      title: "模糊音",
      desc:
        fuzzyCount > 0
          ? `已启用 ${fuzzyCount} 组模糊音 · ${FUZZY_PRESET_LABELS[settings.fuzzyPreset] ?? "自定义"}`
          : "标准全拼，尚未启用模糊音",
      chips: fuzzyCount > 0 ? enabledFuzzyNames.slice(0, 5) : ["zh ↔ z", "n ↔ l", "an ↔ ang", "in ↔ ing"],
    },
    {
      page: "pinyin",
      icon: "wand",
      overline: "Prediction",
      title: "联想输入",
      desc: settings.prediction
        ? `已开启 · 最多 ${settings.predictMax} 个联想词 · 自学习${settings.predictLearn ? "开" : "关"}`
        : "已关闭，仅显示方案候选词",
      chips: settings.prediction
        ? [`进行 ${settings.predictRounds} 轮`, settings.simplified ? "简体输出" : "原样输出", settings.sentence ? "长句连打" : "单字优先"]
        : ["可在拼音与词库中开启"],
    },
    {
      page: "skin",
      icon: "skin",
      overline: "Appearance",
      title: "候选窗皮肤",
      desc: `${activeTheme?.name ?? settings.skin.preset} · ${activeTheme?.subtitle ?? "NiceIME 主题"}`,
      chips: [
        settings.skin.layout === "vertical" ? "纵向排列" : "横向排列",
        `${settings.skin.fontSize}px`,
        settings.skin.inlinePreedit ? "行内预编辑" : "独立预编辑框",
        settings.skin.followSystemDark ? "跟随系统深色" : "固定主题",
      ],
    },
  ];

  return (
    <div className="page">
      <section className={`hero ${ready ? "hero-ready" : ""}`}>
        <div className="hero-top">
          <div className="hero-copy">
            <div className="overline hero-overline">NICEIME · 中文全拼输入法</div>
            <h1 className="hero-title">{headline}</h1>
            <p className="hero-lede">{lede}</p>
            <div className="hero-actions">
              {primaryDeploy ? (
                <Button variant="primary" size="lg" icon="deploy" loading={busy} onClick={onDeploy}>
                  {depsMissing ? "一键部署依赖与引擎" : "一键部署"}
                </Button>
              ) : (
                <Button variant="hero-ghost" size="lg" icon="deploy" disabled={busy} onClick={onDeploy}>
                  重新部署
                </Button>
              )}
              <button
                type="button"
                className="hero-text-link"
                onClick={() => onNavigate("deploy")}
              >
                查看部署步骤 <Icon name="arrow-right" size={14} />
              </button>
            </div>
          </div>
          <div className="hero-seal" aria-hidden="true">
            <div className="hero-seal-box">
              <span className="hero-seal-char">拼</span>
              <span className="hero-seal-sub mono">NICEIME</span>
            </div>
            <p className="hero-seal-caption">基于 Rime 引擎的全拼方案</p>
          </div>
        </div>

        <div className="hero-stats">
          <div className="hero-stat">
            <span className="hero-stat-label mono">当前引擎</span>
            <span className="hero-stat-value">
              {activeEngine?.name ?? engineLabel(status.activeEngine)}
            </span>
            <span className="hero-stat-sub">
              <span className={`status-dot ${activeEngine?.running ? "is-live" : "is-off"}`} />
              {activeEngine?.running
                ? `运行中${activeEngine.version ? ` · ${activeEngine.version}` : ""}`
                : activeEngine?.installed
                  ? "已安装 · 未运行"
                  : "尚未检测到"}
            </span>
          </div>
          <div className="hero-stat">
            <span className="hero-stat-label mono">运行依赖</span>
            <span className="hero-stat-value">
              {dependencies.readyCount}
              <span className="hero-stat-frac"> / {dependencies.total}</span>
            </span>
            <span className="hero-stat-sub">
              {dependencies.allReady ? "Rime、Lua 插件与引擎就绪" : "仍有依赖待安装"}
            </span>
          </div>
          <div className="hero-stat">
            <span className="hero-stat-label mono">候选窗皮肤</span>
            <span className="hero-stat-value">
              {activeTheme?.name ?? settings.skin.preset}
              <span className="hero-stat-swatches" aria-hidden="true">
                {activeTheme ? (
                  <>
                    <i style={{ background: activeTheme.tokens.background }} />
                    <i style={{ background: activeTheme.tokens.accent }} />
                    <i style={{ background: activeTheme.tokens.highlightBg }} />
                  </>
                ) : null}
              </span>
            </span>
            <span className="hero-stat-sub">
              {settings.skin.layout === "vertical" ? "纵向候选" : "横向候选"} · {settings.skin.fontSize}px
            </span>
          </div>
          <div className="hero-stat">
            <span className="hero-stat-label mono">联想输入</span>
            <span className="hero-stat-value">{settings.prediction ? "已开启" : "已关闭"}</span>
            <span className="hero-stat-sub">
              {settings.prediction
                ? `最多 ${settings.predictMax} 项 · 进行 ${settings.predictRounds} 轮`
                : "在「拼音与词库」中开启"}
            </span>
          </div>
        </div>
      </section>

      <Card className="card-demo">
        <SectionHeading
          overline="TYPE TO FEEL"
          title="试一试手感"
          description="直接点击练习纸输入拼音，候选窗会按照你当前的皮肤、模糊音、联想与页大小设置实时呈现。"
          aside={
            <Badge tone={status.rimeReady ? "green" : "amber"} dot>
              {status.rimeReady ? "方案已编译" : "方案尚未编译"}
            </Badge>
          }
        />
        <TypingDemo settings={settings} themes={themes} />
      </Card>

      <div className="quick-grid">
        {quickCards.map((card) => (
          <button
            key={card.page + card.title}
            type="button"
            className="quick-card"
            onClick={() => onNavigate(card.page)}
          >
            <div className="quick-card-head">
              <span className="quick-icon">
                <Icon name={card.icon} size={18} />
              </span>
              <span className="overline">{card.overline}</span>
              <span className="quick-arrow">
                <Icon name="arrow-right" size={16} />
              </span>
            </div>
            <div className="quick-title">{card.title}</div>
            <div className="quick-desc">{card.desc}</div>
            <div className="quick-chips">
              {card.chips.map((chip) => (
                <span key={chip} className="chip">
                  {chip}
                </span>
              ))}
            </div>
          </button>
        ))}
      </div>

      <Card className="env-card">
        <SectionHeading
          overline="ENVIRONMENT"
          title="运行环境"
          description="NiceIME 只写入自己的 niceime 命名空间，并在修改现有配置前保留一份备份。"
          aside={
            <Badge tone={environment.supported ? "green" : "red"} icon={environment.supported ? "shield" : "alert"}>
              {environment.supported
                ? `${environment.distro.familyLabel} · 受支持`
                : "未识别的发行版"}
            </Badge>
          }
        />
        <div className="env-grid">
          <div className="env-item">
            <span className="env-key">发行版</span>
            <span className="env-val">{environment.distro.prettyName}</span>
            <span className="env-sub mono">
              {environment.distro.familyLabel} · {environment.distro.packageManager}
            </span>
          </div>
          <div className="env-item">
            <span className="env-key">桌面会话</span>
            <span className="env-val">
              {environment.desktop} · {environment.sessionType}
            </span>
            <span className="env-sub">
              {environment.sessionType === "wayland" ? "Fcitx 5 对 Wayland 支持最佳" : "X11 会话"}
            </span>
          </div>
          <div className="env-item">
            <span className="env-key">配置目录</span>
            <span className="env-val mono env-path">{environment.configDir}</span>
            <span className="env-sub">备份保存于 backups/ 子目录</span>
          </div>
          <div className="env-item">
            <span className="env-key">共享 Rime 数据</span>
            <span className="env-val mono env-path">{environment.sharedRimeDir || "未找到"}</span>
            <span className="env-sub">
              {environment.sharedRimeReady ? "default.yaml 等基础数据可用" : "缺少基础数据"}
            </span>
          </div>
          <div className="env-item">
            <span className="env-key">部署工具</span>
            <span className="env-val mono env-path">{environment.rimeDeployer ?? "未找到"}</span>
            <span className="env-sub">
              {environment.luaAvailable ? "librime-lua 可用，支持联想" : "缺少 Lua 插件，联想不可用"}
            </span>
          </div>
          <div className="env-item">
            <span className="env-key">系统授权</span>
            <span className="env-val">
              {environment.isRoot ? "以 root 身份运行" : environment.pkexecAvailable ? "pkexec 图形授权" : "缺少 pkexec"}
            </span>
            <span className="env-sub">
              {environment.imConfigAvailable ? "im-config 可用于切换默认框架" : "未找到 im-config，将写入 ~/.xinputrc"}
            </span>
          </div>
        </div>
        <div className="env-foot">
          <span>
            <Icon name="clock" size={13} /> 上次部署：{formatDate(status.lastDeployAt)}
          </span>
          <span>
            <Icon name="refresh" size={13} /> 上次切换引擎：{formatDate(status.lastSwitchAt)}
          </span>
          <span>
            <Icon name="folder" size={13} /> 已编译引擎：
            {status.builtEngines.length > 0 ? status.builtEngines.map(engineLabel).join("、") : "暂无"}
          </span>
        </div>
      </Card>
    </div>
  );
}
