import { Icon, type IconName } from "../components/Icon";
import { Badge, Button, Card, PageHeader, SectionHeading } from "../components/Ui";
import { cx, formatDate } from "../lib/format";
import type { EngineInfo, Overview } from "../types";

interface EnginePageProps {
  overview: Overview;
  busy: boolean;
  onSwitch: (engine: string) => void;
  onRestart: (engine: string) => void;
  onRefresh: () => void;
}

const ENGINE_ICONS: Record<string, IconName> = {
  fcitx5: "zap",
  ibus: "monitor",
  fcitx: "box",
};

const SWITCH_STEPS: Array<{ n: string; title: string; desc: string }> = [
  { n: "01", title: "检测目标引擎", desc: "确认二进制、Rime 组件与 Rime 用户目录可用。" },
  { n: "02", title: "写入 Rime 配置", desc: "同步方案、扩展词库、联想脚本、default.custom.yaml 与皮肤配置。" },
  { n: "03", title: "编译方案与词库", desc: "仅为目标引擎调用 rime_deployer 编译 niceime_pinyin。" },
  { n: "04", title: "设置默认输入法", desc: "通过 im-config -n 写入默认框架；失败时回退到 ~/.xinputrc（先备份）。" },
  { n: "05", title: "重启输入法引擎", desc: "刷新运行中的引擎；未运行时启动它，并切换到 Rime。" },
];

function EngineCard({
  engine,
  busy,
  onSwitch,
  onRestart,
}: {
  engine: EngineInfo;
  busy: boolean;
  onSwitch: () => void;
  onRestart: () => void;
}) {
  const icon = ENGINE_ICONS[engine.id] ?? "engine";

  return (
    <article
      className={cx(
        "engine-card",
        engine.active && "is-current",
        !engine.installed && "is-missing",
        engine.recommended && "is-recommended",
      )}
    >
      <div className="engine-card-head">
        <div className="engine-icon">
          <Icon name={icon} size={22} />
        </div>
        <div className="engine-heading">
          <div className="engine-name-row">
            <h3 className="engine-name">{engine.name}</h3>
            {engine.recommended ? (
              <span className="engine-flag engine-flag-rec">
                <Icon name="star" size={11} filled /> 推荐
              </span>
            ) : null}
            {engine.active ? (
              <span className="engine-flag engine-flag-active">
                <span className="status-dot is-live" /> 当前使用
              </span>
            ) : null}
          </div>
          <p className="engine-tagline">{engine.tagline}</p>
        </div>
      </div>

      <div className="engine-status-row">
        <Badge tone={engine.installed ? "green" : "neutral"} icon={engine.installed ? "check" : "x"}>
          {engine.installed ? "已安装" : "未安装"}
        </Badge>
        <Badge tone={engine.running ? "green" : "neutral"} dot>
          {engine.running ? "运行中" : "未运行"}
        </Badge>
        <Badge tone={engine.rimeReady ? "terra" : "amber"} icon="layers">
          {engine.rimeReady ? "NiceIME 方案已编译" : "NiceIME 方案未编译"}
        </Badge>
      </div>

      <p className="engine-desc">{engine.description}</p>

      <dl className="engine-facts">
        <div>
          <dt>版本</dt>
          <dd className="mono">{engine.version ?? "—"}</dd>
        </div>
        <div>
          <dt>可执行文件</dt>
          <dd className="mono" title={engine.binaryPath ?? undefined}>
            {engine.binaryPath ?? "未找到"}
          </dd>
        </div>
        <div>
          <dt>Rime 用户目录</dt>
          <dd className="mono" title={engine.rimeDir}>
            {engine.rimeDir}
          </dd>
        </div>
      </dl>

      {engine.notes.length > 0 ? (
        <ul className="engine-notes">
          {engine.notes.map((note, index) => (
            <li key={index}>
              <Icon name="info" size={13} />
              <span>{note}</span>
            </li>
          ))}
        </ul>
      ) : null}

      <div className="engine-actions">
        {engine.active ? (
          <>
            <Button
              variant="secondary"
              icon="refresh"
              disabled={busy || !engine.installed}
              onClick={onRestart}
            >
              重启引擎
            </Button>
            <span className="engine-active-hint">
              <Icon name="check-circle" size={14} /> 当前系统正在使用此引擎
            </span>
          </>
        ) : engine.installed ? (
          <Button variant="primary" icon="arrow-right" disabled={busy} onClick={onSwitch}>
            切换到此引擎
          </Button>
        ) : (
          <Button variant="secondary" icon="download" disabled title="NiceIME 不会自动安装 Fcitx 4">
            需要先安装
          </Button>
        )}
      </div>
    </article>
  );
}

export function EnginePage({ overview, busy, onSwitch, onRestart, onRefresh }: EnginePageProps) {
  const { engines, status, environment } = overview;
  const activeEngine =
    engines.find((e) => e.active) ?? engines.find((e) => e.id === overview.activeEngine);
  const installedCount = engines.filter((e) => e.installed).length;

  return (
    <div className="page">
      <PageHeader
        overline="INPUT ENGINE · 输入引擎"
        title="输入引擎"
        subtitle="检测系统已安装的输入法框架，一键把 NiceIME 的 Rime 方案部署到目标引擎并切换系统默认输入法。"
        actions={
          <Button variant="secondary" icon="refresh" disabled={busy} onClick={onRefresh}>
            重新检测
          </Button>
        }
      />

      <div className="callout callout-warn">
        <Icon name="alert" size={18} />
        <div className="callout-grow">
          <strong>切换引擎后，必须注销并重新登录才会全面生效</strong>
          <p>
            已打开的应用在启动时就固定了输入法环境变量，「重新启动」只能重启引擎进程，改变不了它们。
            切换完成后请点右上角的「注销重登」，这是唯一可靠的方式。
          </p>
        </div>
      </div>

      <section className="engine-hero">
        <div className="engine-hero-main">
          <div className="overline engine-hero-overline">ACTIVE FRAMEWORK</div>
          <div className="engine-hero-name">
            {activeEngine ? activeEngine.name : "尚未检测到可用的输入法框架"}
            {activeEngine ? (
              <span className={cx("engine-hero-state", activeEngine.running ? "is-live" : "is-idle")}>
                <span className={cx("status-dot", activeEngine.running ? "is-live" : "is-idle")} />
                {activeEngine.running ? "运行中" : "已安装 · 未运行"}
              </span>
            ) : null}
          </div>
          <p className="engine-hero-desc">
            {activeEngine
              ? `${activeEngine.description} NiceIME 当前方案${activeEngine.rimeReady ? "已经编译到该引擎" : "尚未编译到该引擎"}。${
                  status.needsApply ? "设置中的新更改正在自动应用。" : ""
                }`
              : "请先在「部署引擎」页一键部署，或手动安装 Fcitx 5 / IBus 后重新检测。"}
          </p>
          <div className="engine-hero-meta">
            <span>
              <Icon name="clock" size={13} /> 上次切换：{formatDate(status.lastSwitchAt)}
            </span>
            <span>
              <Icon name="layers" size={13} /> 已编译引擎：
              {status.builtEngines.length > 0
                ? status.builtEngines.map((id) => engines.find((e) => e.id === id)?.name ?? id).join("、")
                : "暂无"}
            </span>
            <span>
              <Icon name="cpu" size={13} /> 已安装 {installedCount} / {engines.length} 个框架
            </span>
          </div>
        </div>
        <div className="engine-hero-side">
          <div className="engine-hero-side-item">
            <span className="mono">im-config</span>
            <strong>{environment.imConfigAvailable ? "可用" : "未找到"}</strong>
            <small>{environment.imConfigAvailable ? "优先通过 im-config 设置默认框架" : "将直接写入 ~/.xinputrc"}</small>
          </div>
          <div className="engine-hero-side-item">
            <span className="mono">系统授权</span>
            <strong>{environment.isRoot ? "root" : environment.pkexecAvailable ? "pkexec" : "不可用"}</strong>
            <small>切换引擎本身不需要管理员权限</small>
          </div>
        </div>
      </section>

      <div className="engine-grid">
        {engines.map((engine) => (
          <EngineCard
            key={engine.id}
            engine={engine}
            busy={busy}
            onSwitch={() => onSwitch(engine.id)}
            onRestart={() => onRestart(engine.id)}
          />
        ))}
      </div>

      <div className="two-col">
        <Card>
          <SectionHeading
            overline="SWITCH PIPELINE"
            title="切换流程"
            description="切换引擎会完成五个步骤，并在进度窗口中实时显示阶段与日志。"
          />
          <ol className="switch-steps">
            {SWITCH_STEPS.map((step) => (
              <li key={step.n}>
                <span className="mono switch-step-n">{step.n}</span>
                <div>
                  <strong>{step.title}</strong>
                  <p>{step.desc}</p>
                </div>
              </li>
            ))}
          </ol>
        </Card>

        <Card>
          <SectionHeading
            overline="SYSTEM FILES"
            title="切换会改动什么"
            description="所有写入都限定在当前用户范围内；已有文件在修改前自动备份。"
          />
          <ul className="write-list">
            <li>
              <span className="write-badge">默认框架</span>
              <div>
                <strong>im-config -n &lt;引擎&gt; / ~/.xinputrc</strong>
                <p>
                  优先执行 im-config 设置默认输入法框架，并检查 ~/.xinputrc 的 run_im 行是否写入成功；
                  若不可用则直接写入，原文件备份为 ~/.xinputrc.niceime.bak。
                </p>
              </div>
            </li>
            <li>
              <span className="write-badge">环境变量</span>
              <div>
                <strong>~/.config/environment.d/80-niceime.conf</strong>
                <p>为 Wayland 会话写入对应的 XMODIFIERS、GTK_IM_MODULE、QT_IM_MODULE 等变量。</p>
              </div>
            </li>
            <li>
              <span className="write-badge">自启动</span>
              <div>
                <strong>~/.config/autostart/niceime-ime-&lt;引擎&gt;.desktop</strong>
                <p>登录桌面时自动启动所选引擎；切换后会清理旧的 niceime-ime-*.desktop 自启动项。</p>
              </div>
            </li>
            <li>
              <span className="write-badge">重启</span>
              <div>
                <strong>重新加载或启动目标引擎</strong>
                <p>
                  Fcitx 5 使用 fcitx5-remote -r（未运行时启动 fcitx5 -d --replace）；IBus 使用 ibus restart 并切换到
                  rime；Fcitx 4 使用 fcitx-remote -r。
                </p>
              </div>
            </li>
          </ul>
          <div className="callout callout-info callout-inline">
            <Icon name="info" size={16} />
            <span>
              切换默认框架后，已经启动的应用不会立刻改用新框架。建议注销并重新登录桌面，或在切换完成后逐一重启应用。
            </span>
          </div>
        </Card>
      </div>
    </div>
  );
}
