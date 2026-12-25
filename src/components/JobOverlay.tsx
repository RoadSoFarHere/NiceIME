import { useEffect, useRef } from "react";
import { cx, formatClock, formatDuration } from "../lib/format";
import { JOB_META, jobTitle, type JobState } from "../lib/job";
import type { DeployReport, RestartReport, SwitchReport } from "../types";
import { Icon } from "./Icon";
import { Badge, Button, Spinner } from "./Ui";

interface JobOverlayProps {
  job: JobState;
  onClose: () => void;
}

function isDeployReport(report: JobState["result"]): report is DeployReport {
  return !!report && "installedPackages" in report;
}

function isSwitchReport(report: JobState["result"]): report is SwitchReport {
  return !!report && "logoutRecommended" in report;
}

function isRestartReport(report: JobState["result"]): report is RestartReport {
  return !!report && "success" in report && "action" in report;
}

function resultTitle(job: JobState): string {
  if (job.status === "failed") {
    return job.kind === "switch" ? "引擎切换未完成" : job.kind === "restart" ? "重启未完成" : "操作未完成";
  }
  switch (job.kind) {
    case "deploy":
      return "部署完成，可以开始打字了";
    case "apply":
      return "配置已应用到 Rime";
    case "switch":
      return "系统输入法引擎已切换";
    case "restart":
      return "输入法引擎已重新加载";
  }
}

export function JobOverlay({ job, onClose }: JobOverlayProps) {
  const logRef = useRef<HTMLDivElement>(null);
  const meta = JOB_META[job.kind];
  const finished = job.status !== "running";

  useEffect(() => {
    const el = logRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [job.logs.length]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && finished) onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [finished, onClose]);

  const runningStage =
    job.stages.find((s) => s.status === "running") ??
    (job.status === "done" ? [...job.stages].reverse().find((s) => s.status === "done" || s.status === "skipped") : undefined) ??
    job.stages[0];

  const doneCount = job.stages.filter((s) => s.status === "done" || s.status === "skipped").length;
  const durationMs = job.result && "durationMs" in job.result
    ? job.result.durationMs
    : job.finishedAt
      ? job.finishedAt - job.startedAt
      : Date.now() - job.startedAt;

  const warnings: string[] = [];
  if (job.result && (isDeployReport(job.result) || isSwitchReport(job.result))) {
    warnings.push(...job.result.warnings);
  }

  return (
    <div
      className="overlay-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && finished) onClose();
      }}
    >
      <div
        className={cx("job-card", `job-${job.status}`)}
        role="dialog"
        aria-modal="true"
        aria-labelledby="job-dialog-title"
      >
        <div className="job-head">
          <div>
            <div className="overline">
              {meta.overline} · {jobTitle(job.kind)}
            </div>
            <h2 id="job-dialog-title" className="job-title">
              {finished ? resultTitle(job) : meta.runningTitle}
            </h2>
          </div>
          {finished ? (
            <button type="button" className="icon-ghost" aria-label="关闭" onClick={onClose}>
              <Icon name="x" size={18} />
            </button>
          ) : (
            <Badge tone="terra" className="job-live-badge">
              <Spinner size={12} /> 进行中
            </Badge>
          )}
        </div>

        <div className="job-progress-panel">
          <div className="job-progress-top">
            <div className="job-percent">
              <span className="job-percent-num">{job.percent}</span>
              <span className="job-percent-sign">%</span>
            </div>
            <div className="job-progress-info">
              <div className="job-stage-label">
                {job.status === "failed" && runningStage
                  ? `停在「${runningStage.label}」`
                  : runningStage
                    ? runningStage.label
                    : "准备中"}
                <span className="job-stage-count mono">
                  {doneCount}/{job.stages.length}
                </span>
              </div>
              <div className="job-message">{job.message}</div>
            </div>
          </div>

          <div
            className="job-bar"
            role="progressbar"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={job.percent}
            aria-label="任务进度"
          >
            <div className="job-bar-fill" style={{ width: `${Math.min(100, Math.max(0, job.percent))}%` }} />
          </div>

          <ol className="job-stages">
            {job.stages.map((stage, index) => (
              <li key={stage.id} className={cx("job-stage", `is-${stage.status}`)} title={stage.message}>
                <span className="job-stage-icon">
                  {stage.status === "done" ? (
                    <Icon name="check" size={12} strokeWidth={2.4} />
                  ) : stage.status === "failed" ? (
                    <Icon name="x" size={12} strokeWidth={2.4} />
                  ) : stage.status === "running" ? (
                    <Spinner size={12} />
                  ) : stage.status === "skipped" ? (
                    <Icon name="check" size={12} strokeWidth={2.2} />
                  ) : (
                    <span className="mono">{index + 1}</span>
                  )}
                </span>
                <span className="job-stage-text">{stage.label}</span>
              </li>
            ))}
          </ol>
        </div>

        <div className="job-log-panel">
          <div className="job-log-head">
            <span>
              <Icon name="terminal" size={14} /> 实时日志
            </span>
            <span className="mono job-log-count">{job.logs.length} 行</span>
          </div>
          <div className="job-log-body mono" ref={logRef} aria-live="polite">
            {job.logs.length === 0 ? (
              <div className="job-log-empty">等待任务输出…</div>
            ) : (
              job.logs.map((log) => (
                <div key={log.id} className={cx("job-log-line", `log-${log.level}`)}>
                  <span className="job-log-time">{formatClock(log.timestamp)}</span>
                  <span className="job-log-text">{log.text}</span>
                </div>
              ))
            )}
          </div>
        </div>

        {finished && job.status === "failed" ? (
          <div className="job-result job-result-fail">
            <div className="job-result-head">
              <Icon name="alert" size={18} />
              <span className="job-result-title">任务未能完成</span>
            </div>
            <p className="job-result-message">{job.error ?? job.message}</p>
            <p className="job-result-note">
              已完成的步骤不会破坏现有配置；请根据上面的日志排查后重试。如果问题与系统权限有关，请确认已通过系统授权窗口输入管理员密码。
            </p>
          </div>
        ) : null}

        {finished && job.status === "done" && job.result ? (
          <div className="job-result job-result-ok">
            <div className="job-result-head">
              <Icon name="check-circle" size={18} />
              <span className="job-result-title">任务摘要</span>
              <span className="job-result-duration mono">{formatDuration(durationMs)}</span>
            </div>
            {isDeployReport(job.result) ? (
              <div className="result-grid">
                <div>
                  <span className="result-key">目标引擎</span>
                  <span className="result-val">{job.result.engineName}</span>
                </div>
                <div>
                  <span className="result-key">Rime 依赖</span>
                  <span className="result-val">
                    {job.result.skippedInstall
                      ? "全部就绪，无需安装"
                      : `本次安装 ${job.result.installedPackages.length} 个软件包`}
                  </span>
                </div>
                <div>
                  <span className="result-key">联想输入</span>
                  <span className="result-val">
                    {job.result.luaAvailable ? "librime-lua 已启用" : "未检测到 Lua 插件，已使用无联想方案"}
                  </span>
                </div>
                <div>
                  <span className="result-key">皮肤与方案</span>
                  <span className="result-val">已写入并编译 niceime_pinyin</span>
                </div>
              </div>
            ) : null}
            {isSwitchReport(job.result) ? (
              <>
                <div className="result-grid">
                  <div>
                    <span className="result-key">目标引擎</span>
                    <span className="result-val">{job.result.engineName}</span>
                  </div>
                  <div>
                    <span className="result-key">默认框架设置</span>
                    <span className="result-val">
                      {job.result.method === "im-config" ? "im-config" : "~/.xinputrc"}
                    </span>
                  </div>
                  <div>
                    <span className="result-key">引擎状态</span>
                    <span className="result-val">
                      {job.result.restartAction === "restarted"
                        ? "已重新加载配置"
                        : job.result.restartAction === "started"
                          ? "已启动"
                          : job.result.restartMessage}
                    </span>
                  </div>
                  <div>
                    <span className="result-key">生效方式</span>
                    <span className="result-val">
                      {job.result.logoutRecommended ? "建议注销并重新登录" : "已即时生效"}
                    </span>
                  </div>
                </div>
                {job.result.logoutRecommended ? (
                  <div className="job-callout">
                    <Icon name="info" size={15} />
                    <span>
                      配置已保存。请注销并重新登录桌面，让所有应用都改用 {job.result.engineName}；部分应用重启后即可生效。
                    </span>
                  </div>
                ) : null}
              </>
            ) : null}
            {isRestartReport(job.result) ? (
              <p className="job-result-message">{job.result.message}</p>
            ) : null}
            {warnings.length > 0 ? (
              <ul className="job-warnings">
                {warnings.map((warning, index) => (
                  <li key={index}>
                    <Icon name="alert" size={13} /> {warning}
                  </li>
                ))}
              </ul>
            ) : null}
          </div>
        ) : null}

        <div className="job-foot">
          {!finished ? (
            <p className="job-foot-hint">
              <Spinner size={14} />
              <span>{meta.runningHint}</span>
            </p>
          ) : (
            <>
              <p className="job-foot-hint job-foot-done">
                {job.status === "done" && (job.kind === "deploy" || job.kind === "switch") ? (
                  <>
                    <Icon name="alert" size={14} />
                    <span>请注销并重新登录桌面，或重启电脑，让更改在所有应用中生效。</span>
                  </>
                ) : job.status === "done" ? (
                  <span>
                    {job.kind === "apply" ? "配置已写入并编译完成。" : "所有更改已写入磁盘。"}
                  </span>
                ) : (
                  <span>可以关闭此窗口并查看任务日志。</span>
                )}
              </p>
              <Button variant={job.status === "done" ? "primary" : "secondary"} onClick={onClose}>
                完成
              </Button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
