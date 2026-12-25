import type { Settings, ThemePreset } from "../types";

type RGB = [number, number, number];

function parseHex(hex: string): RGB {
  let h = hex.trim().replace("#", "");
  if (h.length === 3) h = h.split("").map((c) => c + c).join("");
  if (h.length >= 6) h = h.slice(0, 6);
  const n = Number.parseInt(h, 16);
  if (h.length !== 6 || Number.isNaN(n)) return [128, 128, 128];
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function toHex([r, g, b]: RGB): string {
  const p = (v: number) =>
    Math.round(Math.min(255, Math.max(0, v)))
      .toString(16)
      .padStart(2, "0");
  return `#${p(r)}${p(g)}${p(b)}`;
}

/** Blend two hex colors: t=0 → a, t=1 → b. */
function mix(a: string, b: string, t: number): string {
  const ca = parseHex(a);
  const cb = parseHex(b);
  return toHex([
    ca[0] + (cb[0] - ca[0]) * t,
    ca[1] + (cb[1] - ca[1]) * t,
    ca[2] + (cb[2] - ca[2]) * t,
  ]);
}

const lighten = (c: string, t: number) => mix(c, "#ffffff", t);
const darken = (c: string, t: number) => mix(c, "#000000", t);

function alpha(c: string, a: number): string {
  const [r, g, b] = parseHex(c);
  return `rgba(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)}, ${a})`;
}

function luminance(c: string): number {
  const [r, g, b] = parseHex(c).map((v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  }) as RGB;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function pickActiveTheme(
  themes: ThemePreset[],
  skin: Settings["skin"],
  systemDark: boolean,
): ThemePreset | undefined {
  const id = skin.followSystemDark && systemDark ? skin.darkPreset : skin.preset;
  return themes.find((t) => t.id === id) ?? themes[0];
}

/* Status hues stay fixed across skins; only their lightness adapts. */
const HUES = {
  jade: "#2f7a66",
  amber: "#b6731f",
  red: "#b03a2e",
};

function hueFamily(base: string, bg: string, isDark: boolean): Record<string, string> {
  const solid = isDark ? lighten(base, 0.38) : base;
  return {
    solid,
    dark: isDark ? lighten(base, 0.55) : darken(base, 0.1),
    soft: mix(bg, solid, isDark ? 0.16 : 0.14),
    line: mix(bg, solid, isDark ? 0.34 : 0.38),
  };
}

/**
 * Re-skin the whole settings UI from the active IME skin: every color token in
 * base.css :root is derived from the candidate-window theme, plus the sans
 * font and card shadow follow the skin settings.
 */
export function applyAppTheme(
  root: HTMLElement,
  theme: ThemePreset,
  skin: Settings["skin"],
): void {
  const { tokens } = theme;
  const isDark = theme.isDark;
  const bg = tokens.background;
  const sf = tokens.surface;
  const tx = tokens.text;
  const ac = tokens.accent;
  const bd = tokens.border;

  const ink = isDark ? darken(sf, 0.42) : darken(mix(tx, sf, 0.25), 0.55);
  // A near-white "paper" tone used for text standing on the dark ink sidebar.
  const bright = isDark ? lighten(sf, 0.72) : mix("#fffaf2", ac, 0.1);
  const terraSoftBg = isDark ? bg : lighten(bg, 0.5);
  const jade = hueFamily(HUES.jade, bg, isDark);
  const amber = hueFamily(HUES.amber, bg, isDark);
  const red = hueFamily(HUES.red, bg, isDark);

  const vars: Record<string, string> = {
    "--ink": ink,
    "--ink-2": lighten(ink, 0.1),
    "--ink-3": lighten(ink, 0.16),
    "--paper": sf,
    "--paper-2": isDark ? lighten(sf, 0.06) : darken(sf, 0.05),
    "--card": bg,
    "--card-bright": isDark ? lighten(bg, 0.05) : lighten(bg, 0.5),
    "--line": bd,
    "--line-soft": mix(bd, bg, 0.45),
    "--line-strong": mix(bd, tx, 0.22),
    "--text": tx,
    "--heading": isDark ? lighten(tx, 0.04) : darken(tx, 0.08),
    "--text-soft": mix(tx, bg, 0.35),
    "--muted": tokens.muted,
    "--terra": ac,
    "--terra-dark": darken(ac, 0.16),
    "--terra-hover": darken(ac, 0.12),
    "--terra-soft": mix(terraSoftBg, ac, 0.16),
    "--terra-line": mix(bg, ac, 0.35),
    "--accent-on": luminance(ac) > 0.6 ? darken(ac, 0.82) : "#fffaf4",
    "--jade": jade.solid,
    "--jade-dark": jade.dark,
    "--jade-soft": jade.soft,
    "--jade-line": jade.line,
    "--amber": amber.solid,
    "--amber-dark": amber.dark,
    "--amber-soft": amber.soft,
    "--amber-line": amber.line,
    "--red": red.solid,
    "--red-dark": red.dark,
    "--red-soft": red.soft,
    "--red-line": red.line,
    "--red-hover": darken(red.solid, 0.12),
    "--ring": alpha(ac, 0.5),
    "--ring-soft": alpha(ac, 0.15),
    "--terra-glow": alpha(lighten(ac, 0.25), 0.25),
    "--terra-glow-strong": alpha(ac, 0.75),
    "--hover-veil": alpha(tx, 0.07),
    "--ink-text": mix(bright, ink, 0.12),
    "--ink-text-strong": bright,
    "--ink-soft": mix(bright, ink, 0.4),
    "--ink-muted": mix(bright, ink, 0.62),
    "--ink-faint": mix(bright, ink, 0.78),
    "--ink-surface": lighten(ink, isDark ? 0.05 : 0.1),
    "--ink-surface-line": lighten(ink, isDark ? 0.1 : 0.18),
    "--ink-badge-bg": mix(ink, HUES.amber, isDark ? 0.2 : 0.3),
    "--ink-badge-line": mix(ink, HUES.amber, isDark ? 0.32 : 0.55),
    "--ink-accent": lighten(ac, isDark ? 0.16 : 0.42),
    "--ink-amber": lighten(HUES.amber, isDark ? 0.3 : 0.45),
    "--ink-live": lighten(HUES.jade, isDark ? 0.3 : 0.5),
    "--ink-danger": lighten(HUES.red, isDark ? 0.35 : 0.55),
    "--shadow-card": skin.shadow
      ? `0 1px 0 ${alpha(tx, 0.03)}, 0 18px 40px -28px ${tokens.shadow}`
      : `0 1px 0 ${alpha(tx, 0.04)}`,
    // Beveled window frame: theme-tinted outer ring + inner light hairline
    // on top, darker edge along the bottom.
    "--window-ring": mix(bd, ac, 0.3),
    "--window-edge-hi": isDark ? alpha(bright, 0.14) : "rgba(255, 255, 255, 0.5)",
    "--window-edge-lo": isDark ? "rgba(0, 0, 0, 0.5)" : alpha(darken(bd, 0.35), 0.45),
  };

  if (skin.fontFamily) {
    const family = skin.fontFamily.replace(/["\\]/g, "");
    vars["--sans"] =
      `"${family}", "Noto Sans CJK SC", "Noto Sans SC", "Source Han Sans SC", "WenQuanYi Micro Hei", "Microsoft YaHei", sans-serif`;
  }

  for (const [name, value] of Object.entries(vars)) {
    root.style.setProperty(name, value);
  }
}
