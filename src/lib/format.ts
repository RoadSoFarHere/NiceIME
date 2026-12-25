export function cx(...parts: Array<string | false | null | undefined>): string {
  return parts.filter(Boolean).join(" ");
}

export function errorMessage(err: unknown): string {
  if (typeof err === "string") return err;
  if (err && typeof err === "object" && "message" in err) {
    const msg = (err as { message?: unknown }).message;
    if (typeof msg === "string") return msg;
  }
  return String(err);
}

export function formatDate(unixSeconds: number | null | undefined): string {
  if (!unixSeconds) return "尚未进行";
  const d = new Date(unixSeconds * 1000);
  const now = new Date();
  const sameDay =
    d.getFullYear() === now.getFullYear() &&
    d.getMonth() === now.getMonth() &&
    d.getDate() === now.getDate();
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  if (sameDay) return `今天 ${hh}:${mm}`;
  const month = d.getMonth() + 1;
  const day = d.getDate();
  return `${d.getFullYear() === now.getFullYear() ? "" : `${d.getFullYear()} 年 `}${month} 月 ${day} 日 ${hh}:${mm}`;
}

export function formatClock(unixSeconds: number): string {
  const d = new Date(unixSeconds * 1000);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  const ss = String(d.getSeconds()).padStart(2, "0");
  return `${hh}:${mm}:${ss}`;
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms} 毫秒`;
  return `${(ms / 1000).toFixed(1)} 秒`;
}

export function truncateMiddle(text: string, max = 46): string {
  if (text.length <= max) return text;
  const keep = Math.max(8, Math.floor((max - 1) / 2));
  return `${text.slice(0, keep)}…${text.slice(-keep)}`;
}

export const ENGINE_LABELS: Record<string, string> = {
  fcitx5: "Fcitx 5",
  ibus: "IBus",
  fcitx: "Fcitx 4",
};

export const FUZZY_PRESET_LABELS: Record<string, string> = {
  none: "不启用",
  lite: "轻度",
  common: "常用",
  full: "完整",
  custom: "自定义",
};

export const THEME_LABELS: Record<string, string> = {
  chenwu: "晨雾",
  songyan: "松烟",
  zhehuang: "蔗黄",
  qingci: "青瓷",
  yingxia: "樱霞",
  mohui: "墨灰",
};

export function engineLabel(id: string | null | undefined): string {
  if (!id) return "未检测到";
  return ENGINE_LABELS[id] ?? id;
}

export function themeLabel(id: string): string {
  return THEME_LABELS[id] ?? id;
}
