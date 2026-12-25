import { useState, type ReactNode } from "react";
import { Icon } from "./Icon";

const DISMISS_PREFIX = "niceime.footbar.dismissed.";

export function resetFootbarDismissals(): void {
  Object.keys(localStorage)
    .filter((k) => k.startsWith(DISMISS_PREFIX))
    .forEach((k) => localStorage.removeItem(k));
}

function isDismissed(storageKey: string): boolean {
  return localStorage.getItem(DISMISS_PREFIX + storageKey) === "1";
}

interface FootbarNoteProps {
  storageKey: string;
  /** Master switch from 个性化; false hides regardless of dismissal. */
  enabled: boolean;
  children: ReactNode;
}

/** Dismissible hint bar pinned to the bottom of a settings page. */
export function FootbarNote({ storageKey, enabled, children }: FootbarNoteProps) {
  const [dismissed, setDismissed] = useState(() => isDismissed(storageKey));
  if (!enabled || dismissed) return null;
  return (
    <div className="page-footbar">
      <span className="page-footbar-text">
        <Icon name="info" size={14} />
        {children}
      </span>
      <button
        type="button"
        className="footbar-dismiss"
        title="关闭提示"
        aria-label="关闭提示"
        onClick={() => {
          localStorage.setItem(DISMISS_PREFIX + storageKey, "1");
          setDismissed(true);
        }}
      >
        <Icon name="x" size={14} />
      </button>
    </div>
  );
}
