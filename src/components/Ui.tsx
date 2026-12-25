import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cx } from "../lib/format";
import { Icon, type IconName } from "./Icon";

export function Spinner({ size = 16, className }: { size?: number; className?: string }) {
  return <Icon name="spinner" size={size} className={cx("spin", className)} strokeWidth={2} />;
}

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "ghost" | "dark" | "danger" | "hero-ghost";
  size?: "sm" | "md" | "lg";
  icon?: IconName;
  iconRight?: IconName;
  loading?: boolean;
  children?: ReactNode;
}

export function Button({
  variant = "secondary",
  size = "md",
  icon,
  iconRight,
  loading,
  children,
  className,
  disabled,
  type = "button",
  ...rest
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cx("btn", `btn-${variant}`, `btn-${size}`, !children && "btn-icon-only", className)}
      disabled={disabled || loading}
      {...rest}
    >
      {loading ? <Spinner size={size === "sm" ? 14 : 16} /> : icon ? <Icon name={icon} size={size === "sm" ? 14 : 16} /> : null}
      {children ? <span className="btn-label">{children}</span> : null}
      {iconRight ? <Icon name={iconRight} size={size === "sm" ? 14 : 16} /> : null}
    </button>
  );
}

interface BadgeProps {
  tone?: "neutral" | "green" | "red" | "amber" | "ink" | "terra";
  icon?: IconName;
  dot?: boolean;
  children: ReactNode;
  className?: string;
}

export function Badge({ tone = "neutral", icon, dot, children, className }: BadgeProps) {
  return (
    <span className={cx("badge", `badge-${tone}`, className)}>
      {dot ? <span className="badge-dot" aria-hidden="true" /> : null}
      {icon ? <Icon name={icon} size={12} strokeWidth={2} /> : null}
      {children}
    </span>
  );
}

interface ToggleProps {
  checked: boolean;
  onChange: (value: boolean) => void;
  label: ReactNode;
  description?: ReactNode;
  disabled?: boolean;
  className?: string;
}

export function Toggle({ checked, onChange, label, description, disabled, className }: ToggleProps) {
  return (
    <label className={cx("toggle", disabled && "is-disabled", className)}>
      <span className="toggle-text">
        <span className="toggle-label">{label}</span>
        {description ? <span className="toggle-desc">{description}</span> : null}
      </span>
      <input
        type="checkbox"
        className="sr-only"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
      <span className="toggle-track" aria-hidden="true">
        <span className="toggle-thumb" />
      </span>
    </label>
  );
}

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  hint?: string;
  icon?: IconName;
  disabled?: boolean;
}

interface SegmentedProps<T extends string> {
  value: T;
  options: SegmentedOption<T>[];
  onChange: (value: T) => void;
  ariaLabel: string;
  size?: "sm" | "md";
  className?: string;
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  ariaLabel,
  size = "md",
  className,
}: SegmentedProps<T>) {
  return (
    <div className={cx("segmented", `segmented-${size}`, className)} role="radiogroup" aria-label={ariaLabel}>
      {options.map((option) => {
        const active = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={option.disabled}
            className={cx("seg-item", active && "is-active")}
            onClick={() => onChange(option.value)}
            title={option.hint}
          >
            {option.icon ? <Icon name={option.icon} size={14} /> : null}
            <span>{option.label}</span>
          </button>
        );
      })}
    </div>
  );
}

interface RangeFieldProps {
  label: ReactNode;
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (value: number) => void;
  hint?: ReactNode;
  format?: (value: number) => string;
  disabled?: boolean;
}

export function RangeField({
  label,
  value,
  min,
  max,
  step = 1,
  onChange,
  hint,
  format,
  disabled,
}: RangeFieldProps) {
  return (
    <div className={cx("range-field", disabled && "is-disabled")}>
      <div className="range-head">
        <div>
          <div className="field-label">{label}</div>
          {hint ? <div className="field-hint">{hint}</div> : null}
        </div>
        <span className="range-value mono">{format ? format(value) : value}</span>
      </div>
      <div className="range-track-row">
        <span className="range-min mono">{min}</span>
        <input
          type="range"
          min={min}
          max={max}
          step={step}
          value={value}
          disabled={disabled}
          aria-label={typeof label === "string" ? label : undefined}
          onChange={(event) => onChange(Number(event.target.value))}
        />
        <span className="range-max mono">{max}</span>
      </div>
    </div>
  );
}

interface PageHeaderProps {
  overline: string;
  title: string;
  subtitle?: ReactNode;
  actions?: ReactNode;
}

export function PageHeader({ overline, title, subtitle, actions }: PageHeaderProps) {
  return (
    <header className="page-header">
      <div className="page-header-text">
        <div className="overline">{overline}</div>
        <h1 className="page-title">{title}</h1>
        {subtitle ? <p className="page-subtitle">{subtitle}</p> : null}
      </div>
      {actions ? <div className="page-actions">{actions}</div> : null}
    </header>
  );
}

interface SectionHeadingProps {
  overline?: string;
  title: ReactNode;
  description?: ReactNode;
  aside?: ReactNode;
}

export function SectionHeading({ overline, title, description, aside }: SectionHeadingProps) {
  return (
    <div className="section-heading">
      <div>
        {overline ? <div className="overline">{overline}</div> : null}
        <h2 className="section-title">{title}</h2>
        {description ? <p className="section-desc">{description}</p> : null}
      </div>
      {aside ? <div className="section-aside">{aside}</div> : null}
    </div>
  );
}

export function Card({
  children,
  className,
  as: Tag = "section",
}: {
  children: ReactNode;
  className?: string;
  as?: "section" | "div" | "article";
}) {
  return <Tag className={cx("card", className)}>{children}</Tag>;
}

export function Kbd({ children }: { children: ReactNode }) {
  return <kbd className="kbd">{children}</kbd>;
}
