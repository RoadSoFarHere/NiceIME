import { useState } from "react";
import { Badge, Button, Card, PageHeader, SectionHeading, Toggle } from "../components/Ui";
import { Icon } from "../components/Icon";
import { isTauri, uninstallApp } from "../lib/api";
import { errorMessage } from "../lib/format";
import type { Overview, UninstallReport } from "../types";

interface UninstallPageProps {
  onToast: (kind: "info" | "success" | "error" | "warn", message: string) => void;
  overview: Overview;
}

const SCOPE = [
  "Rime 目录里 niceime_* 的方案、词库、Lua 脚本与编译产物",
  "Fcitx 5 的 niceime-* 候选窗主题目录",
  "被 NiceIME 改过的文件（classicui.conf、profile、~/.xinputrc 等）——有备份则恢复原样",
  "自启动项、environment.d 环境变量、D-Bus 激活屏蔽文件",
  "~/.config/niceime 全部配置与状态、应用自身的缓存数据",
];

const SAFE = ["默认保留系统软件包（可在下方选择是否移除部署时安装的依赖包）", "其它输入法的方案、词库与用户词典", "任何不含 NiceIME 标记的用户文件"];

export function UninstallPage({ onToast, overview }: UninstallPageProps) {
  const [confirmed, setConfirmed] = useState(false);
  const [removePackages, setRemovePackages] = useState(false);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<UninstallReport | null>(null);
  const trackedPackages = overview.installedPackages;

  const runUninstall = async () => {
    if (busy) return;
    setBusy(true);
    try {
      const result = await uninstallApp(removePackages);
      setReport(result);
      const pkgNote = result.removedPackages.length
        ? `，移除 ${result.removedPackages.length} 个软件包`
        : "";
      onToast("success", `NiceIME 已清理：删除 ${result.removed.length} 项，恢复 ${result.restored.length} 项${pkgNote}`);
    } catch (err) {
      onToast("error", `卸载失败：${errorMessage(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const quit = () => {
    if (isTauri()) {
      void import("@tauri-apps/api/window").then(({ getCurrentWindow }) =>
        getCurrentWindow().close(),
      );
    } else {
      window.location.reload();
    }
  };

  return (
    <div className="page">
      <PageHeader
        overline="UNINSTALL · 无情卸载"
        title="无情卸载"
        subtitle="一键清掉 NiceIME 留下的全部文件，包括缓存。你的其它配置一根毫毛都不会少。"
        actions={report ? <Badge tone="green" dot>已清理 {report.removed.length} 项</Badge> : undefined}
      />

      <Card>
        <SectionHeading
          overline="SCOPE"
          title="会删除 / 恢复什么"
          description="只碰 niceime 命名空间与 NiceIME 自己写过的文件；有备份的先恢复原样，再删除。"
        />
        <ul className="uninstall-list">
          {SCOPE.map((item) => (
            <li key={item}>
              <Icon name="trash" size={15} />
              <span>{item}</span>
            </li>
          ))}
        </ul>
        <p className="card-footnote">
          <Icon name="shield" size={14} />
          <span>不会动：{SAFE.join("；")}。</span>
        </p>
      </Card>

      {report ? (
        <Card>
          <SectionHeading
            overline="RESULT"
            title="卸载完成"
            description={`删除 ${report.removed.length} 项，恢复 ${report.restored.length} 项${
              report.removedPackages.length ? `，移除 ${report.removedPackages.length} 个软件包` : ""
            }${
              report.warnings.length ? `，${report.warnings.length} 项未成功` : ""
            }。重启输入法框架或注销后，系统里就不再有 NiceIME 的痕迹了。`}
            aside={<Badge tone={report.warnings.length ? "amber" : "green"}>{report.warnings.length ? "有残留" : "干干净净"}</Badge>}
          />
          <details className="uninstall-details">
            <summary>
              <Icon name="eye" size={14} /> 查看明细（{report.removed.length + report.restored.length + report.removedPackages.length} 条）
            </summary>
            <pre className="mono uninstall-log">
              {report.restored.map((p) => `恢复  ${p}`).join("\n")}
              {report.restored.length && report.removed.length ? "\n" : ""}
              {report.removed.map((p) => `删除  ${p}`).join("\n")}
              {report.removedPackages.length ? "\n" : ""}
              {report.removedPackages.map((p) => `移除包  ${p}`).join("\n")}
              {report.warnings.length ? "\n" : ""}
              {report.warnings.map((w) => `警告  ${w}`).join("\n")}
            </pre>
          </details>
          <div className="uninstall-quit">
            <Button variant="danger" icon="power" onClick={quit}>
              退出 NiceIME
            </Button>
          </div>
        </Card>
      ) : (
        <Card className="uninstall-confirm-card">
          <SectionHeading
            overline="CONFIRM"
            title="动手之前想清楚"
            description="默认只清理 NiceIME 自己的文件，重装并「一键部署」即可回来。当前配置（皮肤、模糊音、词库设置）会全部消失；是否同时移除依赖包由你决定。"
          />
          <Toggle
            checked={confirmed}
            onChange={setConfirmed}
            label="我已确认：删除 NiceIME 的全部文件与缓存"
            description="包括 Rime 方案、主题、自启动项、配置与缓存。"
          />
          {trackedPackages.length > 0 ? (
            <div className="uninstall-packages">
              <Toggle
                checked={removePackages}
                onChange={setRemovePackages}
                label="同时移除部署时安装的依赖包"
                description={`用软件包管理器 remove（保留配置）以下由 NiceIME 安装的包：${trackedPackages.join("、")}。`}
              />
              {removePackages ? (
                <div className="callout callout-warn callout-inline">
                  <Icon name="alert" size={16} />
                  <span>
                    移除 Fcitx 5 / IBus / Rime 等系统软件包会影响整个桌面的输入法，可能需重装才能恢复。只会移除 NiceIME 部署时记录的包，不动系统原有的包。
                  </span>
                </div>
              ) : null}
            </div>
          ) : (
            <p className="card-footnote">
              <Icon name="info" size={14} />
              <span>没有记录到部署时安装的软件包，卸载只清理文件。旧版本需重新「一键部署」一次才会留下可移除的清单。</span>
            </p>
          )}
          <div className="uninstall-actions">
            <Button
              variant="danger"
              icon="trash"
              disabled={!confirmed}
              loading={busy}
              onClick={() => void runUninstall()}
            >
              {confirmed ? "确认卸载，不留余地" : "无情卸载"}
            </Button>
          </div>
        </Card>
      )}
    </div>
  );
}
