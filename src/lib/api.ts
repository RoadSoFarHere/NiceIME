import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppearanceReport,
  DeployOptions,
  DeployReport,
  Overview,
  ProgressEvent,
  RestartReport,
  Settings,
  StatusInfo,
  SwitchReport,
  UninstallReport,
} from "../types";
import * as mock from "./mock";

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function getOverview(): Promise<Overview> {
  if (isTauri()) return invoke<Overview>("get_overview");
  return mock.mockGetOverview();
}

export async function saveSettings(settings: Settings): Promise<Settings> {
  if (isTauri()) return invoke<Settings>("save_settings_cmd", { settings });
  return mock.mockSaveSettings(settings);
}

export async function applySettings(settings: Settings): Promise<DeployReport> {
  if (isTauri()) return invoke<DeployReport>("apply_settings", { settings });
  return mock.mockApplySettings(settings);
}

export async function applyAppearance(settings: Settings): Promise<AppearanceReport> {
  if (isTauri()) return invoke<AppearanceReport>("apply_appearance_cmd", { settings });
  return mock.mockApplyAppearance(settings);
}

export async function deploy(options?: DeployOptions): Promise<DeployReport> {
  if (isTauri()) return invoke<DeployReport>("deploy_cmd", { options: options ?? null });
  return mock.mockDeploy(options ?? { installDependencies: true });
}

export async function switchEngine(engine: string): Promise<SwitchReport> {
  if (isTauri()) return invoke<SwitchReport>("switch_engine_cmd", { engine });
  return mock.mockSwitchEngine(engine);
}

export async function restartEngine(engine: string): Promise<RestartReport> {
  if (isTauri()) return invoke<RestartReport>("restart_engine_cmd", { engine });
  return mock.mockRestartEngine(engine);
}

export async function getStatus(): Promise<StatusInfo> {
  if (isTauri()) return invoke<StatusInfo>("get_status_cmd");
  return mock.mockGetStatus();
}

export async function getTrayIconMode(): Promise<string> {
  if (isTauri()) return invoke<string>("get_tray_icon_mode_cmd");
  return mock.mockGetTrayIconMode();
}

export async function setTrayIconMode(mode: string): Promise<string> {
  if (isTauri()) return invoke<string>("set_tray_icon_cmd", { mode });
  return mock.mockSetTrayIconMode(mode);
}

export async function uninstallApp(removePackages: boolean): Promise<UninstallReport> {
  if (isTauri()) return invoke<UninstallReport>("uninstall_cmd", { removePackages });
  return mock.mockUninstall(removePackages);
}

export async function logoutSession(): Promise<void> {
  if (isTauri()) return invoke<void>("logout_session_cmd");
  return mock.mockLogoutSession();
}

/**
 * Subscribe to `niceime-progress` events (or the mock event bus in browser
 * mode). Returns an unsubscribe function.
 */
export function onProgress(handler: (event: ProgressEvent) => void): () => void {
  if (isTauri()) {
    let disposed = false;
    let unlisten: UnlistenFn | undefined;
    listen<ProgressEvent>("niceime-progress", (event) => handler(event.payload))
      .then((fn) => {
        if (disposed) fn();
        else unlisten = fn;
      })
      .catch((err) => console.error("[niceime] failed to listen for progress", err));
    return () => {
      disposed = true;
      unlisten?.();
    };
  }
  return mock.mockOnProgress(handler);
}
