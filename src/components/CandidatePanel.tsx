import type { CSSProperties } from "react";
import { cx } from "../lib/format";
import type { ThemeTokens } from "../types";

export interface CandidatePanelProps {
  tokens: ThemeTokens;
  preedit: string;
  candidates: string[];
  layout?: string;
  fontFamily?: string;
  fontSize?: number;
  inlinePreedit?: boolean;
  preeditStyle?: string;
  cornerRadius?: number;
  shadow?: boolean;
  activeIndex?: number;
  onPick?: (index: number) => void;
  assoc?: string[];
  onPickAssoc?: (word: string) => void;
  pageLabel?: string;
  compact?: boolean;
  emptyHint?: string;
}

export function CandidatePanel({
  tokens,
  preedit,
  candidates,
  layout = "horizontal",
  fontFamily = "Noto Sans CJK SC",
  fontSize = 15,
  inlinePreedit = true,
  preeditStyle = "preview",
  cornerRadius = 12,
  shadow = true,
  activeIndex = 0,
  onPick,
  assoc,
  onPickAssoc,
  pageLabel = "第 1 页",
  compact,
  emptyHint,
}: CandidatePanelProps) {
  const vertical = layout === "vertical";
  const borderRadius = Math.max(0, Math.min(8, cornerRadius));
  const chipRadius = Math.max(0, Math.min(4, borderRadius - 4));
  const panelStyle: CSSProperties = {
    background: tokens.background,
    color: tokens.text,
    borderColor: tokens.border,
    borderRadius: `${borderRadius}px`,
    boxShadow: shadow
      ? compact
        ? `0 10px 22px -16px ${tokens.shadow}`
        : `0 18px 36px -18px ${tokens.shadow}`
      : undefined,
    fontFamily: `"${fontFamily}", "Noto Sans CJK SC", "Noto Sans SC", sans-serif`,
    fontSize: `${fontSize}px`,
  };

  // Inline preedit (the default) renders in the application's own text field
  // above the candidate window; turning it off moves the preedit into the top
  // of the candidate panel.
  const preeditBox = inlinePreedit && preedit ? (
    <div
      className="cand-preedit-standalone"
      style={{
        background: tokens.surface,
        color: tokens.preedit,
        borderColor: tokens.border,
      }}
    >
      <span className="cand-preedit-text">{preedit}</span>
      <span className="cand-caret" style={{ background: tokens.accent }} />
    </div>
  ) : null;

  return (
    <div className={cx("cand-wrap", compact && "is-compact-wrap")}>
      {preeditBox}
      <div
        className={cx(
          "cand-panel",
          vertical && "is-vertical",
          compact && "is-compact",
          preeditStyle === "composition" && "is-composition",
        )}
        style={panelStyle}
        role="listbox"
        aria-label="候选词预览"
      >
        {!inlinePreedit && preedit ? (
          <div className="cand-preedit" style={{ color: tokens.preedit }}>
            <span className="cand-preedit-text">{preedit}</span>
            <span className="cand-caret" style={{ background: tokens.accent }} />
          </div>
        ) : null}
        <div className={cx("cand-row", vertical && "is-vertical")}>
          {candidates.length === 0 && emptyHint ? (
            <span className="cand-empty" style={{ color: tokens.muted }}>
              {emptyHint}
            </span>
          ) : null}
          {candidates.map((candidate, index) => {
            const active = index === activeIndex;
            const style: CSSProperties = {
              borderRadius: `${chipRadius}px`,
              ...(active
                ? { background: tokens.highlightBg, color: tokens.highlightText }
                : {}),
            };
            return (
              <button
                key={`${candidate}-${index}`}
                type="button"
                role="option"
                aria-selected={active}
                className={cx("cand-item", active && "is-active")}
                style={style}
                tabIndex={-1}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => onPick?.(index)}
              >
                <span
                  className="cand-index mono"
                  style={{ color: active ? tokens.highlightText : tokens.muted }}
                >
                  {index + 1}
                </span>
                <span className="cand-word">{candidate}</span>
              </button>
            );
          })}
        </div>
        {assoc && assoc.length > 0 && onPickAssoc ? (
          <div className="cand-assoc" style={{ borderTopColor: tokens.border }}>
            <span className="cand-assoc-label" style={{ color: tokens.accent }}>
              联想
            </span>
            <div className="cand-assoc-list">
              {assoc.map((word) => (
                <button
                  key={word}
                  type="button"
                  className="cand-assoc-chip"
                  style={{
                    background: tokens.surface,
                    color: tokens.text,
                    borderColor: tokens.border,
                    fontFamily: "inherit",
                  }}
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => onPickAssoc(word)}
                >
                  {word}
                </button>
              ))}
            </div>
          </div>
        ) : null}
        {!compact ? (
          <div className="cand-foot mono" style={{ color: tokens.page, borderTopColor: tokens.border }}>
            <span>NiceIME · Rime</span>
            <span>{pageLabel}</span>
          </div>
        ) : null}
      </div>
    </div>
  );
}
