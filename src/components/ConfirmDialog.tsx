import { useEffect } from "react";
import { cx } from "../lib/format";
import { Icon } from "./Icon";
import { Button } from "./Ui";

interface ConfirmDialogProps {
  title: string;
  message: string;
  confirmLabel: string;
  danger?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  title,
  message,
  confirmLabel,
  danger = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onCancel]);

  return (
    <div
      className="overlay-backdrop"
      role="presentation"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onCancel();
      }}
    >
      <div
        className="confirm-card"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-dialog-title"
        aria-describedby="confirm-dialog-message"
      >
        <div className="confirm-head">
          <span className={cx("confirm-icon", danger && "is-danger")}>
            <Icon name={danger ? "alert" : "info"} size={18} />
          </span>
          <h2 id="confirm-dialog-title" className="confirm-title">
            {title}
          </h2>
        </div>
        <p id="confirm-dialog-message" className="confirm-message">
          {message}
        </p>
        <div className="confirm-actions">
          <Button variant="secondary" autoFocus onClick={onCancel}>
            取消
          </Button>
          <Button variant={danger ? "danger" : "primary"} onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}