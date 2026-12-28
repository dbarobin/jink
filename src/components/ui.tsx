import { ChevronsUpDown } from "lucide-react";
import type { ButtonHTMLAttributes, ReactNode } from "react";

const variants = {
  primary: "bg-ink text-bg hover:opacity-85",
  plain: "bg-fill text-ink hover:bg-fill-strong",
  ghost: "text-muted hover:bg-fill hover:text-ink",
  danger: "text-danger hover:bg-fill",
};

export function Button({
  variant = "plain",
  className = "",
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: keyof typeof variants }) {
  return (
    <button
      type="button"
      className={`inline-flex h-8 shrink-0 items-center justify-center gap-1.5 rounded-lg px-3 font-medium whitespace-nowrap transition disabled:opacity-40 ${variants[variant]} ${className}`}
      {...props}
    />
  );
}

export function Switch({ checked, label, onChange }: { checked: boolean; label: string; onChange: (v: boolean) => void }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`relative h-5 w-[34px] shrink-0 rounded-full transition-colors ${checked ? "bg-ink" : "bg-track"}`}
    >
      <span className={`absolute top-0.5 left-0.5 size-4 rounded-full shadow-sm transition-transform ${checked ? "translate-x-3.5 bg-bg" : "bg-white"}`} />
    </button>
  );
}

export function Segmented<T extends string>({
  value,
  options,
  label,
  onChange,
}: {
  value: T;
  options: [T, ReactNode][];
  label: string;
  onChange: (v: T) => void;
}) {
  return (
    <div role="radiogroup" aria-label={label} className="flex rounded-[10px] bg-fill p-0.5">
      {options.map(([id, text]) => (
        <button
          key={id}
          type="button"
          role="radio"
          aria-checked={id === value}
          onClick={() => onChange(id)}
          className={`h-7 rounded-lg px-3 whitespace-nowrap transition-colors ${id === value ? "bg-bg font-medium text-ink shadow-sm dark-raise" : "text-muted hover:text-ink"}`}
        >
          {text}
        </button>
      ))}
    </div>
  );
}

/** Our own look on top of the system's menu: a transparent select covers it. */
export function Picker({ value, label, className = "", display, children, onChange }: {
  value: string | number;
  label: string;
  className?: string;
  display: ReactNode;
  children: ReactNode;
  onChange: (value: string) => void;
}) {
  return (
    <span className={`picker relative flex h-9 min-w-0 items-center gap-2 rounded-lg px-3 transition-colors ${className || "bg-fill hover:bg-fill-strong"}`}>
      <span className="flex min-w-0 flex-1 items-center gap-2 truncate">{display}</span>
      <ChevronsUpDown size={12} className="shrink-0 text-muted" aria-hidden />
      <select aria-label={label} value={value} onChange={(e) => onChange(e.target.value)} className="absolute inset-0 w-full opacity-0">
        {children}
      </select>
    </span>
  );
}

export function Logo({ className = "" }: { className?: string }) {
  return (
    <svg viewBox="0 0 44 44" fill="none" stroke="currentColor" strokeWidth="5" strokeLinecap="round" aria-hidden className={className}>
      <path d="M13 38V34C13 25 30 27 30 18V15" />
      <circle cx="30" cy="10" r="4.600" strokeWidth="4" />
      <path d="M13 20V9" opacity=".4" />
    </svg>
  );
}
