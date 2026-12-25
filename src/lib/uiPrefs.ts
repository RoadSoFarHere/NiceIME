import { pickActiveTheme } from "./appTheme";
import type { Settings, ThemePreset } from "../types";

export interface UiPrefs {
  /** When true the app UI follows the IME candidate-window skin. */
  followSkin: boolean;
  /** App-only skin preset used when followSkin is false. */
  preset: string;
  /** Show the dismissible hint bars at the bottom of setting pages. */
  showTips: boolean;
}

const KEY = "niceime.uiprefs.v1";

export const DEFAULT_UI_PREFS: UiPrefs = {
  followSkin: true,
  preset: "",
  showTips: true,
};

export function loadUiPrefs(): UiPrefs {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return DEFAULT_UI_PREFS;
    return { ...DEFAULT_UI_PREFS, ...(JSON.parse(raw) as Partial<UiPrefs>) };
  } catch {
    return DEFAULT_UI_PREFS;
  }
}

export function saveUiPrefs(prefs: UiPrefs): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {
    /* private-mode storage failures must not break the UI */
  }
}

/** Resolve which candidate-window theme paints the settings UI itself. */
export function pickAppTheme(
  themes: ThemePreset[],
  skin: Settings["skin"],
  prefs: UiPrefs,
  systemDark: boolean,
): ThemePreset | undefined {
  if (!prefs.followSkin && prefs.preset) {
    const pinned = themes.find((t) => t.id === prefs.preset);
    if (pinned) return pinned;
  }
  return pickActiveTheme(themes, skin, systemDark);
}
