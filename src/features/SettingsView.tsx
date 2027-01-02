import { Coffee, Heart } from "lucide-react";
import type { ReactNode } from "react";
import { Button, Logo, Segmented, Switch } from "../components/ui";
import { api } from "../lib/api";
import { useT } from "../lib/i18n";
import type { Config, Snapshot, Theme } from "../lib/types";

function Row({ title, hint, children }: { title: string; hint?: string; children: ReactNode }) {
  return (
    <div className="flex min-h-[60px] items-center gap-4 border-b border-line py-3 last:border-b-0">
      <div className="min-w-0 flex-1">
        <p className="font-medium">{title}</p>
        {hint && <p className="text-xs text-muted">{hint}</p>}
      </div>
      {children}
    </div>
  );
}

const PAPER = { light: ["#ffffff", "#d2dae5"], dark: ["#0a0c11", "#2d3546"] };

/** A tiny route map in each theme's own colours. */
function Swatch({ theme }: { theme: Theme }) {
  const half = (key: "light" | "dark", clip?: string) => (
    <g clipPath={clip}>
      <rect width="96" height="60" fill={PAPER[key][0]} />
      <path d="M22 0V60" stroke={PAPER[key][1]} strokeWidth="4" />
      <path d="M22 0V14C22 26 30 30 44 30H70" stroke={key === "light" ? "#2f5bff" : "#5b9bff"} strokeWidth="4" />
      <circle cx="76" cy="30" r="6" fill={key === "light" ? "#2f5bff" : "#5b9bff"} />
    </g>
  );
  return (
    <svg viewBox="0 0 96 60" fill="none" aria-hidden className="block w-full rounded-lg border border-line">
      <clipPath id="half"><path d="M56 0H96V60H40Z" /></clipPath>
      {half(theme === "dark" ? "dark" : "light")}
      {theme === "system" && half("dark", "url(#half)")}
    </svg>
  );
}

export function SettingsView({ snapshot, onChange, onPatch, onReload, notify, attempt, defaultControl }: {
  snapshot: Snapshot;
  onChange: (c: Config) => Promise<boolean>;
  onPatch: (p: Partial<Snapshot>) => void;
  onReload: () => Promise<void>;
  notify: (message: string) => void;
  attempt: (action: () => Promise<void>) => Promise<boolean>;
  defaultControl: { title: string; hint?: string; action: ReactNode };
}) {
  const t = useT();
  const { config } = snapshot;
  const { language, theme } = config.preferences;
  const setPreference = (p: Partial<Config["preferences"]>) => void onChange({ ...config, preferences: { ...config.preferences, ...p } });
  const themes: [Theme, string][] = [["system", t.system], ["light", t.light], ["dark", t.dark]];

  const importBackup = () =>
    attempt(async () => {
      if (!(await api.importConfig())) return;
      await onReload();
      notify(t.imported);
    });

  return (
    <div className="min-h-0 flex-1 overflow-y-auto pt-4 pb-10">
      <div className="mx-auto w-full max-w-[600px] px-7">
        <h1 className="sr-only">{t.settings}</h1>
        <div role="radiogroup" aria-label={t.theme} className="grid grid-cols-3 gap-4 pb-6">
          {themes.map(([id, label]) => (
            <button key={id} type="button" role="radio" aria-checked={theme === id} onClick={() => setPreference({ theme: id })} className="group rounded-xl text-center">
              <span className={`block rounded-xl p-1 transition-shadow ${theme === id ? "shadow-[inset_0_0_0_2px_var(--ink)]" : ""}`}><Swatch theme={id} /></span>
              <span className={`mt-1.5 block ${theme === id ? "font-medium" : "text-muted group-hover:text-ink"}`}>{label}</span>
            </button>
          ))}
        </div>
        <Row title={defaultControl.title} hint={defaultControl.hint}>{defaultControl.action}</Row>
        <Row title={t.autostart} hint={t.autostartHint}>
          <Switch label={t.autostart} checked={snapshot.autostart} onChange={(v) => void attempt(async () => onPatch({ autostart: await api.setAutostart(v) }))} />
        </Row>
        <Row title={t.language}>
          <Segmented label={t.language} value={language} options={[["system", t.system], ["zh-CN", "简体中文"], ["en", "English"]]} onChange={(v) => setPreference({ language: v })} />
        </Row>
        <Row title={t.backup} hint={t.backupHint}>
          <Button onClick={() => void attempt(async () => { if (await api.exportConfig()) notify(t.exported); })}>{t.export}</Button>
          <Button onClick={() => void importBackup()}>{t.import}</Button>
        </Row>
        <Row title={t.donate} hint={t.donateHint}>
          <Button onClick={() => void attempt(() => api.openDonation("github"))}><Heart size={14} aria-hidden />GitHub Sponsors</Button>
          <Button onClick={() => void attempt(() => api.openDonation("kofi"))}><Coffee size={14} aria-hidden />Ko-fi</Button>
        </Row>
        <p className="mt-6 flex items-center gap-2 text-xs text-muted"><Logo className="size-4 text-live" />Jink {snapshot.version}</p>
      </div>
    </div>
  );
}
