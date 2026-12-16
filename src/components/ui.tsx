import { useState, type ButtonHTMLAttributes, type ReactNode } from "react";
import { X } from "lucide-react";
import type { Status } from "../types";
import { statusText } from "../store";
import { useT } from "../i18n";

export const cx = (...c: (string | false | null | undefined)[]) => c.filter(Boolean).join(" ");

type Variant = "primary" | "secondary" | "ghost" | "danger";
export function Button({
  variant = "secondary",
  size = "md",
  className,
  icon,
  children,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; size?: "sm" | "md" | "lg"; icon?: ReactNode }) {
  return (
    <button
      {...rest}
      className={cx(
        "inline-flex items-center justify-center gap-1.5 rounded-md font-medium whitespace-nowrap transition-colors disabled:opacity-45 disabled:cursor-not-allowed",
        size === "sm" && "h-7 px-2.5 text-xs",
        size === "md" && "h-8 px-3 text-[13px]",
        size === "lg" && "h-9 px-5 text-[13px] font-semibold",
        variant === "primary" && "bg-accent text-white hover:bg-accent-hover",
        variant === "secondary" && "bg-hover text-fg hover:bg-active border border-line-strong",
        variant === "ghost" && "text-fg-2 hover:bg-hover hover:text-fg",
        variant === "danger" && "bg-bad-bg text-bad hover:brightness-125 border border-bad/30",
        className,
      )}
    >
      {icon}
      {children}
    </button>
  );
}

export function IconButton({ title, children, className, ...rest }: ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button
      title={title}
      aria-label={title}
      {...rest}
      className={cx(
        "inline-flex h-7 w-7 items-center justify-center rounded-md text-fg-2 hover:bg-hover hover:text-fg disabled:opacity-40",
        className,
      )}
    >
      {children}
    </button>
  );
}

export function Toggle({ checked, onChange, disabled }: { checked: boolean; onChange: (v: boolean) => void; disabled?: boolean }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={cx(
        "relative h-[18px] w-8 shrink-0 rounded-full transition-colors disabled:opacity-40",
        checked ? "bg-accent" : "bg-line-strong",
      )}
    >
      <span
        className={cx(
          "absolute top-[2px] left-0 h-[14px] w-[14px] rounded-full bg-white shadow transition-transform",
          checked ? "translate-x-[16px]" : "translate-x-[2px]",
        )}
      />
    </button>
  );
}

export function TextInput({
  value,
  onChange,
  placeholder,
  className,
  mono,
  ...rest
}: {
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  className?: string;
  mono?: boolean;
} & Omit<React.InputHTMLAttributes<HTMLInputElement>, "value" | "onChange">) {
  return (
    <input
      {...rest}
      value={value}
      placeholder={placeholder}
      spellCheck={false}
      onChange={(e) => onChange(e.target.value)}
      className={cx(
        "h-8 rounded-md border border-line-strong bg-sunken px-2.5 text-[13px] text-fg placeholder:text-fg-3 focus:border-accent focus:outline-none",
        mono && "font-mono text-xs",
        className,
      )}
    />
  );
}

export function NumberInput({
  value,
  onChange,
  min,
  max,
  step = 1,
  className,
}: {
  value: number;
  onChange: (v: number) => void;
  min?: number;
  max?: number;
  step?: number;
  className?: string;
}) {
  return (
    <input
      type="number"
      value={Number.isFinite(value) ? value : ""}
      min={min}
      max={max}
      step={step}
      onChange={(e) => {
        let v = Number(e.target.value);
        if (!Number.isFinite(v)) return;
        if (min !== undefined) v = Math.max(min, v);
        if (max !== undefined) v = Math.min(max, v);
        onChange(v);
      }}
      className={cx(
        "tabular h-8 w-24 rounded-md border border-line-strong bg-sunken px-2.5 text-[13px] text-fg focus:border-accent focus:outline-none",
        className,
      )}
    />
  );
}

export function Select<T extends string>({
  value,
  onChange,
  options,
  className,
}: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: string }[];
  className?: string;
}) {
  return (
    <select
      value={value}
      onChange={(e) => onChange(e.target.value as T)}
      className={cx(
        "h-8 rounded-md border border-line-strong bg-sunken px-2 text-[13px] text-fg focus:border-accent focus:outline-none",
        className,
      )}
    >
      {options.map((o) => (
        <option key={o.value} value={o.value}>
          {o.label}
        </option>
      ))}
    </select>
  );
}

/** Chips input for column specs (header name, letter or #n). */
export function TagInput({ value, onChange, placeholder }: { value: string[]; onChange: (v: string[]) => void; placeholder?: string }) {
  const { t: tr } = useT();
  const [draft, setDraft] = useState("");
  const add = (raw: string) => {
    const parts = raw
      .split(/[,\n\t]/)
      .map((s) => s.trim())
      .filter(Boolean)
      .filter((s) => !value.includes(s));
    if (parts.length) onChange([...value, ...parts]);
    setDraft("");
  };
  return (
    <div className="flex min-h-8 flex-wrap items-center gap-1 rounded-md border border-line-strong bg-sunken px-1.5 py-1 focus-within:border-accent">
      {value.map((t) => (
        <span key={t} className="inline-flex items-center gap-1 rounded bg-active px-1.5 py-0.5 text-xs text-fg">
          {t}
          <button className="text-fg-3 hover:text-fg" onClick={() => onChange(value.filter((x) => x !== t))} aria-label={tr("{name} 삭제", { name: t })}>
            <X size={11} />
          </button>
        </span>
      ))}
      <input
        value={draft}
        spellCheck={false}
        placeholder={value.length ? "" : placeholder}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === ",") {
            e.preventDefault();
            add(draft);
          } else if (e.key === "Backspace" && !draft && value.length) {
            onChange(value.slice(0, -1));
          }
        }}
        onBlur={() => draft && add(draft)}
        onPaste={(e) => {
          const t = e.clipboardData.getData("text");
          if (/[,\n\t]/.test(t)) {
            e.preventDefault();
            add(t);
          }
        }}
        className="min-w-[120px] flex-1 bg-transparent px-1 text-[13px] text-fg placeholder:text-fg-3 focus:outline-none"
      />
    </div>
  );
}

/** A labelled setting row: title + description on the left, control on the right. */
export function Field({ label, hint, children, wide }: { label: string; hint?: ReactNode; children: ReactNode; wide?: boolean }) {
  return (
    <div className={cx("flex gap-6 border-b border-line py-3 last:border-b-0", wide ? "flex-col gap-2" : "items-center justify-between")}>
      <div className="min-w-0">
        <div className="text-[13px] font-medium text-fg">{label}</div>
        {hint && <div className="mt-0.5 text-xs leading-relaxed text-fg-2">{hint}</div>}
      </div>
      <div className={cx(wide ? "w-full" : "shrink-0")}>{children}</div>
    </div>
  );
}

export const statusColor: Record<Status, string> = {
  same: "text-ok",
  different: "text-bad",
  leftOnly: "text-warn",
  rightOnly: "text-info",
  error: "text-bad",
};

export function StatusDot({ status, className }: { status?: Status; className?: string }) {
  const bg: Record<Status, string> = {
    same: "bg-ok",
    different: "bg-bad",
    leftOnly: "bg-warn",
    rightOnly: "bg-info",
    error: "bg-bad",
  };
  return <span className={cx("inline-block h-2 w-2 shrink-0 rounded-full", status ? bg[status] : "bg-fg-3", className)} />;
}

export function StatusBadge({ status, className }: { status?: Status; className?: string }) {
  const { t } = useT();
  if (!status) return <span className={cx("rounded px-1.5 py-0.5 text-[11px] font-semibold text-fg-3", className)}>{t("대기")}</span>;
  const tone: Record<Status, string> = {
    same: "bg-ok-bg text-ok",
    different: "bg-bad-bg text-bad",
    leftOnly: "bg-warn-bg text-warn",
    rightOnly: "bg-info-bg text-info",
    error: "bg-bad-bg text-bad",
  };
  return (
    <span className={cx("inline-flex items-center rounded px-1.5 py-0.5 text-[11px] font-semibold whitespace-nowrap", tone[status], className)}>
      {statusText(status)}
    </span>
  );
}

/** Postman-style underlined sub tabs. */
export function SubTabs<T extends string>({
  value,
  onChange,
  items,
  right,
}: {
  value: T;
  onChange: (v: T) => void;
  items: { value: T; label: ReactNode; count?: number; tone?: "bad" | "warn" | "info" }[];
  right?: ReactNode;
}) {
  return (
    <div className="flex items-center border-b border-line px-3">
      <div className="flex min-w-0 gap-1 overflow-x-auto">
        {items.map((it) => (
          <button
            key={it.value}
            onClick={() => onChange(it.value)}
            className={cx(
              "relative flex h-9 items-center gap-1.5 px-2.5 text-[13px] whitespace-nowrap",
              value === it.value ? "text-fg" : "text-fg-2 hover:text-fg",
            )}
          >
            {it.label}
            {it.count !== undefined && (
              <span
                className={cx(
                  "tabular rounded px-1 text-[11px]",
                  it.count === 0
                    ? "text-fg-3"
                    : it.tone === "bad"
                      ? "bg-bad-bg text-bad"
                      : it.tone === "warn"
                        ? "bg-warn-bg text-warn"
                        : it.tone === "info"
                          ? "bg-info-bg text-info"
                          : "bg-active text-fg-2",
                )}
              >
                {it.count.toLocaleString()}
              </span>
            )}
            {value === it.value && <span className="absolute right-2 bottom-0 left-2 h-[2px] rounded-t bg-brand" />}
          </button>
        ))}
      </div>
      <div className="ml-auto flex shrink-0 items-center gap-1 pl-2">{right}</div>
    </div>
  );
}

export function EmptyState({ icon, title, children }: { icon: ReactNode; title: string; children?: ReactNode }) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-3 p-8 text-center">
      <div className="text-fg-3">{icon}</div>
      <div className="text-sm font-semibold text-fg">{title}</div>
      {children && <div className="max-w-md text-xs leading-relaxed text-fg-2">{children}</div>}
    </div>
  );
}

export function Kbd({ children }: { children: ReactNode }) {
  return <kbd className="rounded border border-line-strong bg-sunken px-1 font-mono text-[10px] text-fg-2">{children}</kbd>;
}
