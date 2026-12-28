import { useT } from "../lib/i18n";
import { sameApp, type AppRef, type SourceApps } from "../lib/types";
import { Picker } from "./ui";

export function AppSelect({ value, apps, empty, label, prefix, className, onChange }: {
  value: AppRef | null;
  apps: SourceApps;
  empty: string;
  label: string;
  prefix?: string;
  className?: string;
  onChange: (app: AppRef | null) => void;
}) {
  const t = useT();
  const all = [...apps.known, ...apps.running];
  const index = value ? all.findIndex((a) => sameApp(a, value)) : -1;
  return (
    <Picker
      label={label}
      value={index}
      className={className}
      display={
        <span className="truncate">
          {prefix && <span className="text-muted">{prefix} </span>}
          <span className={value ? "font-medium" : "text-muted"}>{value?.name ?? empty}</span>
        </span>
      }
      onChange={(v) => onChange(all[Number(v)] ?? null)}
    >
      {/* An app that is neither common nor running still has to be shown. */}
      <option value={-1}>{(value && index < 0 && value.name) || empty}</option>
      <optgroup label={t.commonApps}>
        {apps.known.map((a, i) => <option key={a.name} value={i}>{a.name}</option>)}
      </optgroup>
      {apps.running.length > 0 && (
        <optgroup label={t.runningApps}>
          {apps.running.map((a, i) => <option key={a.macos[0] ?? a.windows[0]} value={apps.known.length + i}>{a.name}</option>)}
        </optgroup>
      )}
    </Picker>
  );
}
