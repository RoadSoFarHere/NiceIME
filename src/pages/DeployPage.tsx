import { Badge, Button, Card, PageHeader, SectionHeading } from "../components/Ui";
import { Icon, type IconName } from "../components/Icon";
import { cx, engineLabel, formatDate, formatDuration } from "../lib/format";
import type { Overview } from "../types";

interface DeployPageProps {
  overview: Overview;
  busy: boolean;
  lastDeployDurationMs: number | null;
  lastDeployPackages: string[] | null;
  onDeploy: () => void;
}

const STEPS: Array<{
  index: string;
  label: string;
  range: string;
  icon: IconName;
  desc: string;
  detail: string;
}> = [
  {
    index: "01",
    label: "环境检测",
    range: "0–8%",
    icon: "cpu",
    desc: "识别发行版家族、桌面会话、包管理器与已有引擎。",
    detail: "读取 /etc/os-release，区分 Debian 系与 RedHat 系，并定位共享 Rime 数据。",
  },
  {
    index: "02",
    label: "安装依赖",
    range: "8–38%",
    icon: "download",
    desc: "检查并安装 Rime、引擎框架、Lua 插件与简繁数据。",
    detail: "Debian 系使用 apt-get，RedHat 系使用 dnf；通过 pkexec 弹出图形授权窗口。",
  },
  {
    index: "03",
    label: "写入 Rime 配置",
    range: "38–52%",
    icon: "folder",
    desc: "在 niceime 命名空间生成全拼方案、扩展词库与联想脚本。",
    detail: "写入 fcitx5 / ibus / fcitx 各自的 Rime 用户目录，并合并 default.custom.yaml。",
  },
  {
    index: "04",
    label: "编译方案与词库",
    range: "52–82%",
    icon: "zap",
    desc: "调用 rime_deployer 编译 niceime_pinyin 方案。",
    detail: "构建 prism.bin、table.bin 与 reverse.bin，并验证方案可正常加载。",
  },
  {
    index: "05",
    label: "应用皮肤",
    range: "82–92%",
    icon: "skin",
    desc: "写入当前主题的 Fcitx 5 主题、Classic UI 配置与 IBus 样式。",
    detail: "写入 ~/.local/share/fcitx5/themes/niceime-<主题>，并保留已有配置中的其他键。",
  },
  {
    index: "06",
    label: "启用输入法",
    range: "92–100%",
    icon: "power",
    desc: "把 Rime 设为默认输入法并通知引擎重新加载配置。",
    detail: "合并 Fcitx 5 profile 的 DefaultIM=rime，并尝试刷新 / 启动目标引擎。",
  },
];

const CATEGORY_LABELS: Record<string, string> = {
  core: "核心",
  data: "数据",
  engine: "引擎",
  plugin: "插件",
};

function packageHint(family: string, debian: string[], rhel: string[]): string {
  const list = family === "debian" ? debian : rhel;
  return list.join(" ");
}

export function DeployPage({
  overview,
  busy,
  lastDeployDurationMs,
  lastDeployPackages,
  onDeploy,
}: DeployPageProps) {
  const { status, dependencies, environment, engines } = overview;
  const missing = dependencies.items.filter((item) => !item.installed);
  const activeEngine =
    engines.find((e) => e.active) ?? engines.find((e) => e.id === overview.activeEngine);
  const targetName = activeEngine?.name ?? engineLabel(overview.activeEngine);
  const family = environment.distro.family;
  const installCommand =
    family === "debian"
      ? "apt-get update && apt-get install -y"
      : "dnf install -y";

  return (
    <div className="page">
      <PageHeader
        overline="DEPLOY · 一键部署"
        title="部署引擎"
        subtitle="一次点击完成 Rime 运行依赖安装、方案生成、词库编译与皮肤写入。全程展示六个阶段的进度与日志；日常修改设置后会自动应用，无需重复部署。"
        actions={
          <Button variant="primary" icon="deploy" loading={busy} onClick={onDeploy}>
            一键部署
          </Button>
        }
      />

      {!environment.supported ? (
        <div className="callout callout-danger">
          <Icon name="alert" size={18} />
          <div>
            <strong>当前发行版可能不受支持</strong>
            <p>
              未能识别 {environment.distro.prettyName || environment.distro.id} 的包管理器家族（仅识别 Debian 系与
              RedHat 系）。你仍然可以写入配置与皮肤，但自动安装依赖可能会失败。
            </p>
          </div>
        </div>
      ) : null}

      <div className="stat-strip">
        <div className="stat-tile">
          <span className="stat-label mono">部署状态</span>
          <span className={cx("stat-value", status.deployed ? "is-ok" : "is-warn")}>
            {status.deployed ? "已部署" : "尚未部署"}
          </span>
          <span className="stat-sub">
            {status.deployed
              ? status.needsApply
                ? "设置已修改，正在自动应用"
                : `上次部署 ${formatDate(status.lastDeployAt)}`
              : "点击右上角「一键部署」开始"}
          </span>
        </div>
        <div className="stat-tile">
          <span className="stat-label mono">运行依赖</span>
          <span className={cx("stat-value", dependencies.allReady ? "is-ok" : "is-warn")}>
            {dependencies.readyCount}
            <span className="stat-frac"> / {dependencies.total}</span>
          </span>
          <span className="stat-sub">
            {missing.length === 0 ? "全部依赖均已就绪" : `待安装：${missing.map((m) => m.name).slice(0, 3).join("、")}`}
          </span>
        </div>
        <div className="stat-tile">
          <span className="stat-label mono">目标引擎</span>
          <span className="stat-value">{targetName}</span>
          <span className="stat-sub">
            {activeEngine?.rimeReady ? "NiceIME 方案已编译" : "方案尚未编译"}
          </span>
        </div>
        <div className="stat-tile">
          <span className="stat-label mono">包管理器</span>
          <span className="stat-value mono">{environment.distro.packageManager || "未知"}</span>
          <span className="stat-sub">{environment.distro.prettyName}</span>
        </div>
      </div>

      {status.deployed && status.needsApply ? (
        <div className="callout callout-info">
          <Icon name="info" size={18} />
          <div className="callout-grow">
            <strong>设置已修改，正在自动应用到 Rime</strong>
            <p>你调整了拼音、联想或皮肤设置。NiceIME 会在后台重新生成方案并编译，不会重新安装软件包，完成后会收到通知。</p>
          </div>
        </div>
      ) : null}

      <Card>
        <SectionHeading
          overline="PIPELINE"
          title="部署流程"
          description="部署任务在后台线程执行；关闭进度窗口不会中断任务，完成后会在「状态概览」中看到最新状态。"
          aside={
            lastDeployDurationMs !== null ? (
              <Badge tone="green" icon="clock">
                上次耗时 {formatDuration(lastDeployDurationMs)}
              </Badge>
            ) : undefined
          }
        />
        <ol className="deploy-steps">
          {STEPS.map((step) => (
            <li key={step.index} className="deploy-step">
              <div className="deploy-step-rail">
                <span className="deploy-step-dot">
                  <Icon name={step.icon} size={16} />
                </span>
                <span className="deploy-step-line" aria-hidden="true" />
              </div>
              <div className="deploy-step-body">
                <div className="deploy-step-head">
                  <span className="mono deploy-step-index">{step.index}</span>
                  <h3 className="deploy-step-title">{step.label}</h3>
                  <span className="mono deploy-step-range">{step.range}</span>
                </div>
                <p className="deploy-step-desc">{step.desc}</p>
                <p className="deploy-step-detail">{step.detail}</p>
              </div>
            </li>
          ))}
        </ol>
      </Card>

      <Card>
        <SectionHeading
          overline="DEPENDENCIES"
          title="运行依赖清单"
          description={`已根据发行版家族（${environment.distro.familyLabel}）映射到对应软件包；一键部署只会安装缺失项。`}
          aside={
            <Badge tone={dependencies.allReady ? "green" : "amber"} icon={dependencies.allReady ? "check-circle" : "alert"}>
              {dependencies.readyCount}/{dependencies.total} 已就绪
            </Badge>
          }
        />
        <div className="dep-table" role="table" aria-label="运行依赖清单">
          <div className="dep-row dep-row-head" role="row">
            <span role="columnheader">依赖项</span>
            <span role="columnheader">类别</span>
            <span role="columnheader">{family === "debian" ? "Debian 软件包" : "RedHat 软件包"}</span>
            <span role="columnheader">检测路径</span>
            <span role="columnheader">状态</span>
          </div>
          {dependencies.items.map((item) => {
            const pkgs = packageHint(family, item.packagesDebian, item.packagesRhel);
            return (
              <div key={item.id} className={cx("dep-row", item.installed && "is-ready")} role="row">
                <div className="dep-name-cell" role="cell">
                  <span className="dep-name">{item.name}</span>
                  <span className="dep-id mono">{item.id}</span>
                </div>
                <div role="cell">
                  <span className="dep-cat">{CATEGORY_LABELS[item.category] ?? item.category}</span>
                </div>
                <div role="cell" className="mono dep-pkgs">
                  {pkgs || "—"}
                </div>
                <div role="cell" className="mono dep-path" title={item.detectedPath ?? undefined}>
                  {item.detectedPath ?? "未找到"}
                </div>
                <div role="cell">
                  {item.installed ? (
                    <Badge tone="green" icon="check">
                      已就绪
                    </Badge>
                  ) : (
                    <Badge tone="amber" icon="download">
                      待安装
                    </Badge>
                  )}
                </div>
              </div>
            );
          })}
        </div>
        {missing.length > 0 ? (
          <details className="dep-command">
            <summary>
              <Icon name="terminal" size={14} /> 查看等价的手动安装命令（{missing.length} 个软件包）
            </summary>
            <pre className="mono">
              sudo {installCommand}{" "}
              {missing
                .flatMap((item) => (family === "debian" ? item.packagesDebian : item.packagesRhel))
                .join(" ")}
            </pre>
          </details>
        ) : null}
      </Card>

      <div className="two-col">
        <Card>
          <SectionHeading
            overline="FILES"
            title="会写入哪些文件"
            description="所有 NiceIME 内容都使用 niceime 前缀；修改已有文件前会在 ~/.config/niceime/backups 留下备份。"
          />
          <ul className="file-list">
            <li>
              <Icon name="folder" size={15} />
              <div>
                <span className="mono">~/.local/share/fcitx5/rime</span>
                <small>Fcitx 5 的 Rime 方案、词库、Lua 脚本与 default.custom.yaml</small>
              </div>
            </li>
            <li>
              <Icon name="folder" size={15} />
              <div>
                <span className="mono">~/.config/ibus/rime</span>
                <small>IBus 的 Rime 方案与配置（同步写入，便于随时切换引擎）</small>
              </div>
            </li>
            <li>
              <Icon name="folder" size={15} />
              <div>
                <span className="mono">~/.local/share/fcitx5/themes/niceime-&lt;主题&gt;</span>
                <small>Fcitx 5 候选窗主题与 theme.conf</small>
              </div>
            </li>
            <li>
              <Icon name="sliders" size={15} />
              <div>
                <span className="mono">~/.config/fcitx5/conf/classicui.conf</span>
                <small>合并写入 Theme、字体、纵向候选、预编辑等键，保留其他设置</small>
              </div>
            </li>
            <li>
              <Icon name="sliders" size={15} />
              <div>
                <span className="mono">~/.config/ibus/rime/ibus_rime.yaml</span>
                <small>IBus 的排列方式、内嵌预编辑与配色方案</small>
              </div>
            </li>
            <li>
              <Icon name="folder" size={15} />
              <div>
                <span className="mono">{overview.environment.configDir}</span>
                <small>NiceIME 自身的 settings.json、部署状态、备份与任务记录</small>
              </div>
            </li>
          </ul>
        </Card>

        <Card>
          <SectionHeading
            overline="SAFETY"
            title="安全与回退"
            description="NiceIME 不会接管或覆盖其他输入法方案的目录结构，也不会在未确认时改动系统文件。"
          />
          <ul className="safety-list">
            <li>
              <span className="safety-icon">
                <Icon name="shield" size={16} />
              </span>
              <div>
                <strong>独立命名空间</strong>
                <p>方案名为 niceime_pinyin，Rime 用户目录中的其他方案、用户词库与配置保持不动。</p>
              </div>
            </li>
            <li>
              <span className="safety-icon">
                <Icon name="shield" size={16} />
              </span>
              <div>
                <strong>修改前备份</strong>
                <p>classicui.conf、profile、~/.xinputrc 等已有文件在合并或改写前会备份到 niceime 的备份目录。</p>
              </div>
            </li>
            <li>
              <span className="safety-icon">
                <Icon name="shield" size={16} />
              </span>
              <div>
                <strong>最小权限安装</strong>
                <p>只有软件包安装需要管理员授权；其余步骤以当前用户身份完成，授权通过 pkexec 图形窗口进行。</p>
              </div>
            </li>
            <li>
              <span className="safety-icon">
                <Icon name="shield" size={16} />
              </span>
              <div>
                <strong>幂等可重跑</strong>
                <p>重复部署会跳过已就绪的依赖、覆盖生成文件并重新编译，不会累积重复配置。</p>
              </div>
            </li>
          </ul>
          {lastDeployPackages && lastDeployPackages.length > 0 ? (
            <div className="last-packages">
              <span className="overline">上次安装的软件包</span>
              <div className="chip-row">
                {lastDeployPackages.map((pkg) => (
                  <span key={pkg} className="chip mono">
                    {pkg}
                  </span>
                ))}
              </div>
            </div>
          ) : null}
        </Card>
      </div>
    </div>
  );
}
