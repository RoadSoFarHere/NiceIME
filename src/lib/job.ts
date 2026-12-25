import type {
  DeployReport,
  ProgressEvent,
  RestartReport,
  SwitchReport,
} from "../types";

export type JobKind = "deploy" | "apply" | "switch" | "restart";

export type StageStatus = "pending" | "running" | "done" | "failed" | "skipped";

export interface JobStage {
  id: string;
  label: string;
  status: StageStatus;
  message?: string;
}

export interface JobLog {
  id: number;
  level: string;
  text: string;
  percent: number;
  timestamp: number;
}

export interface JobState {
  kind: JobKind;
  job: string;
  percent: number;
  status: "running" | "done" | "failed";
  message: string;
  stages: JobStage[];
  logs: JobLog[];
  result?: DeployReport | SwitchReport | RestartReport;
  error?: string;
  startedAt: number;
  finishedAt?: number;
}

export const DEPLOY_STAGE_DEFS: Array<{ id: string; label: string }> = [
  { id: "detect", label: "环境检测" },
  { id: "packages", label: "安装依赖" },
  { id: "config", label: "写入 Rime 配置" },
  { id: "build", label: "编译方案与词库" },
  { id: "theme", label: "应用皮肤" },
  { id: "engine", label: "启用输入法" },
];

export const SWITCH_STAGE_DEFS: Array<{ id: string; label: string }> = [
  { id: "check", label: "检测目标引擎" },
  { id: "config", label: "写入 Rime 配置" },
  { id: "build", label: "编译方案与词库" },
  { id: "select", label: "设置默认输入法" },
  { id: "restart", label: "重启输入法引擎" },
];

export const RESTART_STAGE_DEFS: Array<{ id: string; label: string }> = [
  { id: "restart", label: "重启输入法引擎" },
];

export const JOB_META: Record<
  JobKind,
  { overline: string; runningTitle: string; runningHint: string }
> = {
  deploy: {
    overline: "DEPLOY",
    runningTitle: "正在部署中文全拼输入法",
    runningHint: "正在准备 Rime 运行环境并生成方案。安装软件包时可能弹出系统授权窗口，请输入管理员密码。",
  },
  apply: {
    overline: "APPLY",
    runningTitle: "正在应用拼音、词库与皮肤设置",
    runningHint: "正在重新生成 Rime 方案、编译词库并应用候选窗皮肤，请稍候。",
  },
  switch: {
    overline: "SWITCH ENGINE",
    runningTitle: "正在切换系统输入法引擎",
    runningHint: "正在写入配置、编译目标引擎方案并重启输入法框架，请稍候。",
  },
  restart: {
    overline: "RESTART ENGINE",
    runningTitle: "正在重启输入法引擎",
    runningHint: "正在通知输入法框架重新加载配置，请稍候。",
  },
};

export function jobTitle(kind: JobKind): string {
  switch (kind) {
    case "deploy":
      return "一键部署";
    case "apply":
      return "应用配置";
    case "switch":
      return "切换系统引擎";
    case "restart":
      return "重启引擎";
  }
}

function stageDefsFor(kind: JobKind): Array<{ id: string; label: string }> {
  switch (kind) {
    case "deploy":
    case "apply":
      return DEPLOY_STAGE_DEFS;
    case "switch":
      return SWITCH_STAGE_DEFS;
    case "restart":
      return RESTART_STAGE_DEFS;
  }
}

export function createJobState(kind: JobKind, job: string, message: string): JobState {
  return {
    kind,
    job,
    percent: 0,
    status: "running",
    message,
    stages: stageDefsFor(kind).map((s) => ({ id: s.id, label: s.label, status: "pending" })),
    logs: [],
    startedAt: Date.now(),
  };
}

function normalizeStageStatus(status: string | undefined): StageStatus {
  switch (status) {
    case "done":
      return "done";
    case "failed":
      return "failed";
    case "skipped":
      return "skipped";
    case "running":
    default:
      return "running";
  }
}

export function applyProgressEvent(state: JobState, event: ProgressEvent): JobState {
  if (event.action === "start") {
    return {
      ...state,
      percent: Math.max(state.percent, event.percent),
      message: event.message ?? state.message,
    };
  }

  if (event.action === "stage") {
    const id = event.stage ?? "stage";
    const label = event.stageLabel ?? state.stages.find((s) => s.id === id)?.label ?? id;
    const status = normalizeStageStatus(event.status);
    const existing = state.stages.find((s) => s.id === id);
    const stages = existing
      ? state.stages.map((s) =>
          s.id === id ? { ...s, label, status, message: event.message ?? s.message } : s,
        )
      : [...state.stages, { id, label, status, message: event.message }];
    return {
      ...state,
      stages,
      percent: Math.max(state.percent, event.percent),
      message: event.message ?? state.message,
      status: status === "failed" && state.status === "running" ? "failed" : state.status,
    };
  }

  if (event.action === "log") {
    const level = event.level ?? "info";
    const log: JobLog = {
      id: state.logs.length + 1,
      level,
      text: event.text ?? "",
      percent: event.percent,
      timestamp: event.timestamp,
    };
    return {
      ...state,
      logs: [...state.logs, log].slice(-300),
      percent: Math.max(state.percent, event.percent),
    };
  }

  if (event.action === "finish") {
    const ok = event.status === "done";
    const finishMessage = event.message ?? state.message;
    return {
      ...state,
      percent: Math.max(state.percent, event.percent),
      status: ok ? "done" : "failed",
      message: finishMessage,
      error: ok ? undefined : finishMessage,
      finishedAt: Date.now(),
      stages: state.stages.map((stage) =>
        stage.status === "running" ? { ...stage, status: ok ? "done" : "failed" } : stage,
      ),
    };
  }

  return state;
}
