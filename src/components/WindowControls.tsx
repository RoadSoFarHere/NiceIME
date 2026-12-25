import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Icon } from "./Icon";

/** Minimize / maximize / close buttons for the undecorated NiceIME window. */
export function WindowControls() {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    const win = getCurrentWindow();
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void win
      .isMaximized()
      .then((m) => !disposed && setMaximized(m))
      .catch(() => undefined);
    void win
      .onResized(async () => {
        try {
          const m = await win.isMaximized();
          if (!disposed) setMaximized(m);
        } catch {
          /* transient maximized-state probe failures are not actionable */
        }
      })
      .then((f) => {
        if (disposed) f();
        else unlisten = f;
      })
      .catch(() => undefined);
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  return (
    <div className="win-controls" data-tauri-drag-region="false">
      <button
        type="button"
        className="win-btn"
        title="最小化"
        aria-label="最小化窗口"
        onClick={() => void getCurrentWindow().minimize()}
      >
        <Icon name="win-min" size={15} strokeWidth={1.5} />
      </button>
      <button
        type="button"
        className="win-btn"
        title={maximized ? "向下还原" : "最大化"}
        aria-label={maximized ? "向下还原窗口" : "最大化窗口"}
        onClick={() => void getCurrentWindow().toggleMaximize()}
      >
        <Icon name={maximized ? "win-restore" : "win-max"} size={13} strokeWidth={1.5} />
      </button>
      <button
        type="button"
        className="win-btn win-btn-close"
        title="关闭"
        aria-label="关闭窗口"
        onClick={() => void getCurrentWindow().close()}
      >
        <Icon name="x" size={15} strokeWidth={1.7} />
      </button>
    </div>
  );
}
