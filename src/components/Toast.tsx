import { cx } from "../lib/format";
import { Icon, type IconName } from "./Icon";

export interface ToastItem {
  id: number;
  kind: "info" | "success" | "error" | "warn";
  message: string;
}

interface ToastProps {
  toasts: ToastItem[];
  onDismiss: (id: number) => void;
}

const ICON_BY_KIND: Record<ToastItem["kind"], IconName> = {
  info: "info",
  success: "check-circle",
  error: "alert",
  warn: "alert",
};

export function ToastHost({ toasts, onDismiss }: ToastProps) {
  if (toasts.length === 0) return null;
  return (
    <div className="toast-host" aria-live="polite" aria-atomic="false">
      {toasts.map((toast) => (
        <div key={toast.id} className={cx("toast", `toast-${toast.kind}`)} role="status">
          <span className="toast-icon">
            <Icon name={ICON_BY_KIND[toast.kind]} size={16} />
          </span>
          <span className="toast-message">{toast.message}</span>
          <button
            type="button"
            className="toast-close"
            aria-label="关闭提示"
            onClick={() => onDismiss(toast.id)}
          >
            <Icon name="x" size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}
