import { useCallback, useEffect, useRef, useState } from "react";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { JobOverlay } from "./components/JobOverlay";
import { Sidebar, type PageId } from "./components/Sidebar";
import { ToastHost, type ToastItem } from "./components/Toast";
import { WindowControls } from "./components/WindowControls";
import { Button, Spinner } from "./components/Ui";
import { Icon } from "./components/Icon";
import { errorMessage } from "./lib/format";
import { applyAppTheme } from "./lib/appTheme";
import { loadUiPrefs, pickAppTheme, saveUiPrefs, type UiPrefs } from "./lib/uiPrefs";
import { useSystemDark } from "./lib/useSystemDark";
import {
  applyAppearance,
  applySettings,
  deploy,
  getOverview,
  getStatus,
  isTauri,
  logoutSession,
  onProgress,
  restartEngine,
  saveSettings,
  switchEngine,
} from "./lib/api";
import {
  applyProgressEvent,
  createJobState,
  type JobKind,
  type JobState,
} from "./lib/job";
import { DeployPage } from "./pages/DeployPage";
import { EnginePage } from "./pages/EnginePage";
import { OverviewPage } from "./pages/OverviewPage";
import { PinyinPage } from "./pages/PinyinPage";
import { PersonalizePage } from "./pages/PersonalizePage";
import { SkinPage } from "./pages/SkinPage";
import { TipsPage } from "./pages/TipsPage";
import { TutorialPage } from "./pages/TutorialPage";
import { UninstallPage } from "./pages/UninstallPage";
import type {
  AppearanceSyncState,
  DeployReport,
  Overview,
  ProgressEvent,
  RestartReport,
  Settings,
  SwitchReport,
} from "./types";

const PAGE_META: Record<PageId, { label: string; index: string }> = {
  tutorial: { label: "使用教程", index: "01" },
  overview: { label: "状态概览", index: "02" },
  engine: { label: "输入引擎", index: "03" },
  deploy: { label: "部署引擎", index: "04" },
  pinyin: { label: "拼音与词库", index: "05" },
  skin: { label: "皮肤外观", index: "06" },
  personalize: { label: "个性化", index: "07" },
  tips: { label: "温馨提示", index: "08" },
  uninstall: { label: "无情卸载", index: "09" },
};

/** Debounce before an automatic "apply to Rime" run; longer than the draft save
 * debounce so a burst of toggle clicks compiles only once. */
const AUTO_APPLY_DELAY_MS = 2000;

interface ConfirmRequest {
  title: string;
  message: string;
  confirmLabel: string;
  danger?: boolean;
  action: () => void;
}

function isRestartReport(report: unknown): report is RestartReport {
  return (
    !!report &&
    typeof report === "object" &&
    "success" in report &&
    "action" in report &&
    "message" in report
  );
}

function isDeployReport(report: unknown): report is DeployReport {
  return !!report && typeof report === "object" && "installedPackages" in report;
}

const RESIZE_EDGES = [
  "top",
  "right",
  "bottom",
  "left",
  "top-left",
  "top-right",
  "bottom-left",
  "bottom-right",
] as const;

/** Invisible strips in the transparent window margin for edge resizing. */
function ResizeEdges() {
  return (
    <>
      {RESIZE_EDGES.map((edge) => (
        <div key={edge} className={`resize-edge ${edge}`} data-tauri-resize-direction={edge} />
      ))}
    </>
  );
}

export default function App() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [page, setPage] = useState<PageId>("overview");
  const [bootError, setBootError] = useState<string | null>(null);
  const [booting, setBooting] = useState(true);
  const [busy, setBusy] = useState(false);
  const [job, setJob] = useState<JobState | null>(null);
  const [confirm, setConfirm] = useState<ConfirmRequest | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [appearanceState, setAppearanceState] = useState<AppearanceSyncState>("idle");
  const [lastDeployDurationMs, setLastDeployDurationMs] = useState<number | null>(null);
  const [lastDeployPackages, setLastDeployPackages] = useState<string[] | null>(null);
  const systemDark = useSystemDark();
  const [prefs, setPrefs] = useState<UiPrefs>(() => loadUiPrefs());

  const handlePrefsChange = useCallback((next: UiPrefs) => {
    setPrefs(next);
    saveUiPrefs(next);
  }, []);

  const overviewRef = useRef<Overview | null>(null);
  const settingsRef = useRef<Settings | null>(null);
  const jobRef = useRef<JobState | null>(null);
  const busyRef = useRef(false);
  const saveTimerRef = useRef<number | null>(null);
  const savingRef = useRef(false);
  const revRef = useRef(0);
  const savedRevRef = useRef(0);
  const toastIdRef = useRef(0);
  const contentRef = useRef<HTMLDivElement>(null);
  const appliedSkinRef = useRef<string>("");
  const latestAppearanceRef = useRef<{ settings: Settings; force: boolean } | null>(null);
  const pendingAppearanceRef = useRef<Settings | null>(null);
  const appearanceChainRef = useRef<Promise<void>>(Promise.resolve());
  const latestApplyRef = useRef<Settings | null>(null);
  const applyTimerRef = useRef<number | null>(null);
  const applyingRef = useRef(false);

  const isCoreReady = useCallback((ov: Overview | null) => {
    if (!ov) return false;
    return ov.dependencies.items
      .filter((item) => item.id === "rime_deployer" || item.id === "rime_data")
      .every((item) => item.installed);
  }, []);

  const pushToast = useCallback(
    (kind: ToastItem["kind"], message: string) => {
      const id = ++toastIdRef.current;
      setToasts((prev) => [...prev.slice(-3), { id, kind, message }]);
      window.setTimeout(() => {
        setToasts((prev) => prev.filter((t) => t.id !== id));
      }, 4600);
    },
    [],
  );

  const dismissToast = useCallback((id: number) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const setJobBoth = useCallback((next: JobState | null) => {
    jobRef.current = next;
    setJob(next);
  }, []);

  /**
   * Apply appearance changes (theme, font, font size, corner radius, shadow)
   * without rebuilding Rime. Requests are serialized and coalesced so dragging
   * a slider never piles up backend jobs, and a running deploy/apply job is
   * never interrupted (the pending skin is applied once the job finishes).
   */
  const scheduleAppearance = useCallback(
    (target: Settings, force = false): Promise<void> => {
      const key = JSON.stringify(target.skin);
      if (!force && key === appliedSkinRef.current) return Promise.resolve();
      latestAppearanceRef.current = { settings: target, force };
      setAppearanceState((prev) => (prev === "applying" ? prev : "pending"));
      const run = async () => {
        while (true) {
          const item = latestAppearanceRef.current;
          if (!item) return;
          latestAppearanceRef.current = null;
          const itemKey = JSON.stringify(item.settings.skin);
          if (!item.force && itemKey === appliedSkinRef.current) continue;
          if (busyRef.current) {
            pendingAppearanceRef.current = item.settings;
            return;
          }
          setAppearanceState("applying");
          try {
            const report = await applyAppearance(item.settings);
            appliedSkinRef.current = itemKey;
            if (report.success) {
              setAppearanceState("applied");
              if (!item.force) pushToast("success", "皮肤外观已生效");
            } else {
              setAppearanceState("error");
              pushToast("warn", report.message);
            }
          } catch (err) {
            setAppearanceState("error");
            pushToast("error", `应用皮肤失败：${errorMessage(err)}`);
          }
        }
      };
      const nextChain = appearanceChainRef.current.then(run, run);
      appearanceChainRef.current = nextChain.catch(() => undefined);
      return nextChain;
    },
    [pushToast],
  );

  /** Adopt a fresh overview from the backend as the new clean baseline. */
  const adoptOverview = useCallback((fresh: Overview) => {
    if (saveTimerRef.current !== null) {
      window.clearTimeout(saveTimerRef.current);
      saveTimerRef.current = null;
    }
    revRef.current += 1;
    savedRevRef.current = revRef.current;
    overviewRef.current = fresh;
    settingsRef.current = fresh.settings;
    appliedSkinRef.current = JSON.stringify(fresh.settings.skin);
    setOverview(fresh);
    setSettings(fresh.settings);
  }, []);

  /**
   * Quietly re-generate and compile the Rime schema after a settings change
   * (no job overlay). Runs are coalesced: only the latest pending settings
   * are applied, the freshest status is re-checked before compiling, and a
   * running deploy/save defers the apply until it finishes.
   */
  const runAutoApply = useCallback(async () => {
    if (applyingRef.current) return;
    applyingRef.current = true;
    try {
      while (true) {
        const target = latestApplyRef.current;
        if (!target) break;
        if (busyRef.current || savingRef.current) break;
        latestApplyRef.current = null;
        try {
          const status = await getStatus();
          if (!status.needsApply) {
            continue;
          }
          await applySettings(target);
          pushToast("success", "设置已自动应用到 Rime，方案重新编译完成");
          // Pull the fresh deployed state back into the UI baseline.
          try {
            if (
              !busyRef.current &&
              !savingRef.current &&
              saveTimerRef.current === null &&
              revRef.current === savedRevRef.current
            ) {
              const fresh = await getOverview();
              adoptOverview(fresh);
            } else {
              const nextStatus = await getStatus();
              setOverview((prev) => {
                if (!prev) return prev;
                const next = { ...prev, status: nextStatus };
                overviewRef.current = next;
                return next;
              });
            }
          } catch {
            /* the next focus refresh will correct the badges */
          }
        } catch (err) {
          pushToast("error", `自动应用配置失败：${errorMessage(err)}`);
        }
      }
    } finally {
      applyingRef.current = false;
    }
  }, [adoptOverview, pushToast]);

  const scheduleAutoApply = useCallback(
    (target: Settings) => {
      latestApplyRef.current = target;
      if (applyTimerRef.current !== null) window.clearTimeout(applyTimerRef.current);
      applyTimerRef.current = window.setTimeout(() => {
        applyTimerRef.current = null;
        void runAutoApply();
      }, AUTO_APPLY_DELAY_MS);
    },
    [runAutoApply],
  );

  const loadInitial = useCallback(async () => {
    setBooting(true);
    setBootError(null);
    try {
      const fresh = await getOverview();
      adoptOverview(fresh);
      // After upgrading NiceIME (or if a previous write was interrupted), make
      // sure the generated Fcitx 5 theme matches the saved appearance settings.
      if (fresh.status.deployed) {
        void scheduleAppearance(fresh.settings, true);
        // Changes left un-applied by a previous crash or offline edit are
        // automatically brought to Rime on startup.
        if (fresh.status.needsApply && isCoreReady(fresh)) {
          scheduleAutoApply(fresh.settings);
        }
      }
    } catch (err) {
      setBootError(errorMessage(err));
    } finally {
      setBooting(false);
    }
  }, [adoptOverview, isCoreReady, scheduleAppearance, scheduleAutoApply]);

  useEffect(() => {
    void loadInitial();
  }, [loadInitial]);

  // The whole settings UI follows the IME skin (or a pinned skin from 个性化).
  useEffect(() => {
    if (!overview || !settings) return;
    const theme = pickAppTheme(overview.themes, settings.skin, prefs, systemDark);
    if (theme) applyAppTheme(document.documentElement, theme, settings.skin);
  }, [overview, settings, prefs, systemDark]);

  // Rounded window corners only make sense in the restored state.
  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void (async () => {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      const win = getCurrentWindow();
      const apply = async () => {
        try {
          const m = await win.isMaximized();
          if (!disposed) document.documentElement.classList.toggle("is-maximized", m);
        } catch {
          /* state probe failures leave the corners as-is */
        }
      };
      await apply();
      const f = await win.onResized(apply);
      if (disposed) f();
      else unlisten = f;
    })();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  // Subscribe to backend progress events for the lifetime of the app.
  useEffect(() => {
    const unsubscribe = onProgress((event: ProgressEvent) => {
      // Keep the ref in sync synchronously: React may defer the functional
      // updater, and `runJob` reads `jobRef` right after the invoke resolves.
      const current = jobRef.current;
      if (!current) return;
      const next = applyProgressEvent(current, event);
      jobRef.current = next;
      setJob(next);
    });
    return unsubscribe;
  }, []);

  // Refresh status quietly when the window regains focus (e.g. after the user
  // changed engines or packages in a terminal). Skipped while edits/jobs are
  // in flight so local work is never clobbered.
  useEffect(() => {
    const onFocus = () => {
      if (
        busyRef.current ||
        jobRef.current ||
        saveTimerRef.current !== null ||
        savingRef.current ||
        revRef.current !== savedRevRef.current
      ) {
        return;
      }
      void (async () => {
        try {
          const fresh = await getOverview();
          if (
            busyRef.current ||
            jobRef.current ||
            saveTimerRef.current !== null ||
            savingRef.current ||
            revRef.current !== savedRevRef.current
          ) {
            return;
          }
          adoptOverview(fresh);
        } catch {
          /* transient focus refresh failures are not worth interrupting the user */
        }
      })();
    };
    window.addEventListener("focus", onFocus);
    return () => window.removeEventListener("focus", onFocus);
  }, [adoptOverview]);

  useEffect(() => {
    return () => {
      if (saveTimerRef.current !== null) window.clearTimeout(saveTimerRef.current);
      if (applyTimerRef.current !== null) window.clearTimeout(applyTimerRef.current);
    };
  }, []);

  /**
   * Persist settings, refresh `needsApply`, and resolve with the normalized
   * settings returned by the backend. State updates only apply if no newer
   * local edit happened while the request was in flight.
   */
  const persist = useCallback(
    async (target: Settings): Promise<Settings> => {
      const rev = revRef.current;
      const isLatest = () => rev === revRef.current;
      savingRef.current = true;
      try {
        const saved = await saveSettings(target);
        if (isLatest()) {
          savedRevRef.current = rev;
          settingsRef.current = saved;
          setSettings(saved);
          try {
            const status = await getStatus();
            setOverview((prev) => {
              if (!prev) return prev;
              const next = { ...prev, status };
              overviewRef.current = next;
              return next;
            });
            if (isLatest() && status.deployed && status.needsApply && isCoreReady(overviewRef.current)) {
              scheduleAutoApply(saved);
            }
          } catch {
            /* status will be refreshed on next focus or job */
          }
        }
        if (isLatest() && JSON.stringify(saved.skin) !== appliedSkinRef.current) {
          await scheduleAppearance(saved);
        }
        return saved;
      } catch (err) {
        if (isLatest()) {
          pushToast("error", `保存设置失败：${errorMessage(err)}`);
        }
        throw err;
      } finally {
        if (isLatest()) savingRef.current = false;
      }
    },
    [isCoreReady, pushToast, scheduleAppearance, scheduleAutoApply],
  );

  const handleChange = useCallback(
    (next: Settings) => {
      const previous = settingsRef.current;
      const skinChanged =
        !!previous && JSON.stringify(previous.skin) !== JSON.stringify(next.skin);
      revRef.current += 1;
      settingsRef.current = next;
      setSettings(next);
      if (skinChanged) setAppearanceState("pending");
      if (saveTimerRef.current !== null) window.clearTimeout(saveTimerRef.current);
      saveTimerRef.current = window.setTimeout(() => {
        saveTimerRef.current = null;
        const current = settingsRef.current;
        if (current) {
          void persist(current).catch(() => undefined);
        }
      }, 500);
    },
    [persist],
  );

  /** Flush any pending debounce and make sure the backend has the latest settings. */
  const flushSave = useCallback(async (): Promise<Settings | null> => {
    if (saveTimerRef.current !== null) {
      window.clearTimeout(saveTimerRef.current);
      saveTimerRef.current = null;
    }
    const current = settingsRef.current;
    if (!current) return null;
    return persist(current);
  }, [persist]);

  const runJob = useCallback(
    async (
      kind: JobKind,
      jobName: string,
      startMessage: string,
      task: () => Promise<DeployReport | SwitchReport | RestartReport>,
    ) => {
      if (busyRef.current) {
        pushToast("warn", "已有任务正在进行中，请等待当前任务完成。");
        return;
      }
      busyRef.current = true;
      setBusy(true);
      const initial = createJobState(kind, jobName, startMessage);
      setJobBoth(initial);

      let report: DeployReport | SwitchReport | RestartReport | null = null;
      let failure: string | null = null;
      try {
        report = await task();
      } catch (err) {
        failure = errorMessage(err);
      }

      const prev = jobRef.current ?? initial;
      if (failure === null && report) {
        const finishedAt = Date.now();
        let next: JobState = { ...prev, result: report, finishedAt };
        const restartFailed =
          isRestartReport(report) && report.success === false && kind === "restart";
        if (restartFailed && isRestartReport(report)) {
          next = {
            ...next,
            status: "failed",
            error: report.message,
            message: report.message,
            stages: next.stages.map((stage) =>
              stage.status === "running" || stage.status === "pending"
                ? { ...stage, status: "failed" }
                : stage,
            ),
          };
        } else if (next.status === "running") {
          // The invoke resolved but no finish event arrived; complete locally.
          next = {
            ...next,
            status: "done",
            percent: 100,
            stages: next.stages.map((stage) =>
              stage.status === "running" || stage.status === "pending"
                ? { ...stage, status: "done", message: stage.message ?? "已完成" }
                : stage,
            ),
          };
        } else if (next.status === "done") {
          next = {
            ...next,
            percent: Math.max(next.percent, 100),
            stages: next.stages.map((stage) =>
              stage.status === "pending" ? { ...stage, status: "done" } : stage,
            ),
          };
        }
        setJobBoth(next);

        if (kind === "deploy" && isDeployReport(report)) {
          setLastDeployDurationMs(report.durationMs);
          setLastDeployPackages(report.installedPackages);
        }

        if (next.status === "done") {
          const label =
            kind === "deploy"
              ? "部署完成，Rime 方案与皮肤已就绪"
              : kind === "apply"
                ? "配置已应用并编译完成"
                : kind === "switch"
                  ? "系统输入法引擎已切换"
                  : "输入法引擎已重新加载";
          pushToast("success", label);
        } else {
          pushToast("error", next.error ?? next.message);
        }
      } else {
        const message = failure ?? "任务未能完成";
        const next: JobState = {
          ...prev,
          status: "failed",
          error: message,
          message: prev.status === "failed" && prev.message ? prev.message : message,
          finishedAt: Date.now(),
          stages: prev.stages.map((stage) =>
            stage.status === "running" ? { ...stage, status: "failed" } : stage,
          ),
        };
        setJobBoth(next);
        pushToast("error", message);
      }

      // Refresh the overview from the backend so status, engines and settings
      // reflect whatever actually happened on disk.
      try {
        const fresh = await getOverview();
        adoptOverview(fresh);
      } catch {
        /* keep the previous overview; the job result is still shown */
      }
      busyRef.current = false;
      setBusy(false);
      const pendingAppearance = pendingAppearanceRef.current;
      if (pendingAppearance) {
        pendingAppearanceRef.current = null;
        void scheduleAppearance(pendingAppearance, true);
      }
      if (latestApplyRef.current) void runAutoApply();
    },
    [adoptOverview, pushToast, runAutoApply, scheduleAppearance, setJobBoth],
  );

  const runDeploy = useCallback(async () => {
    try {
      await flushSave();
    } catch {
      return;
    }
    await runJob("deploy", "deploy", "正在准备中文全拼输入法…", () =>
      deploy({ installDependencies: true }),
    );
  }, [flushSave, runJob]);

  const handleDeploy = useCallback(() => {
    if (busyRef.current) return;
    setConfirm({
      title: "开始一键部署？",
      message:
        "将安装缺失的依赖、写入并编译 Rime 配置，过程中可能弹出系统授权窗口，需要输入管理员密码。",
      confirmLabel: "开始部署",
      action: () => void runDeploy(),
    });
  }, [runDeploy]);

  const runSwitch = useCallback(
    async (engine: string) => {
      try {
        await flushSave();
      } catch {
        return;
      }
      const target = overviewRef.current?.engines.find((e) => e.id === engine);
      const name = target?.name ?? engine;
      await runJob("switch", "switch", `正在切换到 ${name}…`, () => switchEngine(engine));
    },
    [flushSave, runJob],
  );

  const handleSwitch = useCallback(
    (engine: string) => {
      if (busyRef.current) return;
      const target = overviewRef.current?.engines.find((e) => e.id === engine);
      const name = target?.name ?? engine;
      setConfirm({
        title: "切换系统输入法引擎？",
        message: `将把系统默认输入法切换到 ${name}，写入环境变量与自启动项并重启引擎。切换后需要注销并重新登录桌面才能全面生效。`,
        confirmLabel: "确认切换",
        action: () => void runSwitch(engine),
      });
    },
    [runSwitch],
  );

  const handleRestart = useCallback(
    async (engine: string) => {
      if (busyRef.current) return;
      try {
        await flushSave();
      } catch {
        return;
      }
      const target = overviewRef.current?.engines.find((e) => e.id === engine);
      const name = target?.name ?? engine;
      await runJob("restart", "switch", `正在重启 ${name}…`, () => restartEngine(engine));
    },
    [flushSave, runJob],
  );

  const handleRefresh = useCallback(async () => {
    if (busyRef.current) return;
    try {
      await flushSave();
    } catch {
      return;
    }
    try {
      const fresh = await getOverview();
      adoptOverview(fresh);
      pushToast("info", "已重新检测系统环境与输入法引擎");
    } catch (err) {
      pushToast("error", `重新检测失败：${errorMessage(err)}`);
    }
  }, [adoptOverview, flushSave, pushToast]);

  const handleNavigate = useCallback((next: PageId) => {
    setPage(next);
    if (contentRef.current) contentRef.current.scrollTop = 0;
  }, []);

  const handleLogout = useCallback(() => {
    setConfirm({
      title: "立即注销并重新登录？",
      message:
        "注销将关闭所有正在运行的应用，请先保存工作。注销后重新登录桌面，输入法更改才会全面生效。",
      confirmLabel: "立即注销",
      danger: true,
      action: () => {
        void logoutSession().catch((err) => {
          pushToast("error", `注销失败：${errorMessage(err)}`);
        });
      },
    });
  }, [pushToast]);

  const closeJob = useCallback(() => {
    setJobBoth(null);
  }, [setJobBoth]);

  if (booting && !overview) {
    return (
      <div className="window-frame">
        {isTauri() ? <ResizeEdges /> : null}
        <div className="boot-screen">
          <div className="boot-mark" aria-hidden="true">
            <span>拼</span>
          </div>
          <div className="boot-title">Nice<span>IME</span></div>
          <div className="boot-hint">
            <Spinner size={16} /> 正在检测系统环境与输入法引擎…
          </div>
        </div>
      </div>
    );
  }

  if (!overview || !settings) {
    return (
      <div className="window-frame">
        {isTauri() ? <ResizeEdges /> : null}
        <div className="boot-screen">
          <div className="boot-mark boot-mark-error" aria-hidden="true">
            <Icon name="alert" size={30} />
          </div>
          <div className="boot-title">无法读取 NiceIME 状态</div>
          <p className="boot-error">{bootError ?? "未知错误"}</p>
          <Button variant="primary" icon="refresh" onClick={() => void loadInitial()}>
            重试
          </Button>
        </div>
      </div>
    );
  }

  const meta = PAGE_META[page];

  return (
    <div className="window-frame">
      {isTauri() ? <ResizeEdges /> : null}
      <div className="app-shell">
      <Sidebar page={page} onNavigate={handleNavigate} overview={overview} busy={busy} />

      <main className="main">
        <header className="topbar" data-tauri-drag-region>
          <div className="topbar-crumb" data-tauri-drag-region>
            <span className="mono topbar-index">{meta.index}</span>
            <span className="topbar-sep">/</span>
            <span className="topbar-page">{meta.label}</span>
            {!isTauri() ? <span className="topbar-mock mono">DEMO</span> : null}
          </div>
          <div className="topbar-actions">
            <span className="topbar-note">
              <Icon name="info" size={13} />
              由于系统限制，修改后不生效请注销系统重新登录
            </span>
            <span className="topbar-divider" aria-hidden="true" />
            <Button
              variant="primary"
              icon="deploy"
              size="sm"
              disabled={busy}
              loading={busy}
              onClick={() => void handleDeploy()}
            >
              一键部署
            </Button>
            <Button
              variant="secondary"
              icon="power"
              size="sm"
              disabled={busy}
              onClick={handleLogout}
            >
              注销重登
            </Button>
            {isTauri() ? <WindowControls /> : null}
          </div>
        </header>

        <div className="content" ref={contentRef}>
          <div className="content-inner">
            {page === "overview" ? (
              <OverviewPage
                overview={overview}
                settings={settings}
                busy={busy}
                onDeploy={() => void handleDeploy()}
                onNavigate={handleNavigate}
              />
            ) : null}
            {page === "deploy" ? (
              <DeployPage
                overview={overview}
                busy={busy}
                lastDeployDurationMs={lastDeployDurationMs}
                lastDeployPackages={lastDeployPackages}
                onDeploy={() => void handleDeploy()}
              />
            ) : null}
            {page === "pinyin" ? (
              <PinyinPage
                overview={overview}
                settings={settings}
                onChange={handleChange}
                showTips={prefs.showTips}
              />
            ) : null}
            {page === "skin" ? (
              <SkinPage
                overview={overview}
                settings={settings}
                appearanceState={appearanceState}
                onChange={handleChange}
                showTips={prefs.showTips}
              />
            ) : null}
            {page === "personalize" ? (
              <PersonalizePage
                overview={overview}
                settings={settings}
                prefs={prefs}
                onChange={handlePrefsChange}
                onToast={pushToast}
              />
            ) : null}
            {page === "engine" ? (
              <EnginePage
                overview={overview}
                busy={busy}
                onSwitch={(engine) => void handleSwitch(engine)}
                onRestart={(engine) => void handleRestart(engine)}
                onRefresh={() => void handleRefresh()}
              />
            ) : null}
            {page === "tutorial" ? <TutorialPage /> : null}
            {page === "tips" ? <TipsPage /> : null}
            {page === "uninstall" ? <UninstallPage onToast={pushToast} overview={overview} /> : null}
          </div>
        </div>
      </main>

      {confirm ? (
        <ConfirmDialog
          title={confirm.title}
          message={confirm.message}
          confirmLabel={confirm.confirmLabel}
          danger={confirm.danger}
          onCancel={() => setConfirm(null)}
          onConfirm={() => {
            const action = confirm.action;
            setConfirm(null);
            action();
          }}
        />
      ) : null}
      {job ? <JobOverlay job={job} onClose={closeJob} /> : null}
      {/* The overlay already reports the job outcome; keep toasts from covering its actions. */}
      {job ? null : <ToastHost toasts={toasts} onDismiss={dismissToast} />}
      </div>
    </div>
  );
}
