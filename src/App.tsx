import { Plus, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Button, Segmented } from "./components/ui";
import { BrowsersView } from "./features/BrowsersView";
import { RulesView } from "./features/RulesView";
import { SettingsView } from "./features/SettingsView";
import { api } from "./lib/api";
import { I18n, messages } from "./lib/i18n";
import type { Config, Snapshot, Theme } from "./lib/types";

type View = "rules" | "browsers" | "settings";

function useTheme(theme: Theme) {
  useEffect(() => {
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const isDark = theme === "dark" || (theme === "system" && dark.matches);
      document.documentElement.dataset.theme = isDark ? "dark" : "light";
    };
    apply();
    dark.addEventListener("change", apply);
    return () => dark.removeEventListener("change", apply);
  }, [theme]);
}

export function App() {
  const [snapshot, setSnapshot] = useState<Snapshot>();
  const [view, setView] = useState<View>("rules");
  const [toast, setToast] = useState<{ text: string; error: boolean }>();
  const [asked, setAsked] = useState(false);
  const [creating, setCreating] = useState(false);

  const load = useCallback(async () => setSnapshot(await api.snapshot()), []);
  const patch = (p: Partial<Snapshot>) => setSnapshot((s) => s && { ...s, ...p });

  useEffect(() => {
    load().catch((e) => setToast({ text: String(e), error: true }));
  }, [load]);

  // The user confirms outside this window, so look again whenever it matters.
  useEffect(() => {
    const check = () => void api.defaultStatus().then((s) => patch({ default_status: s }));
    window.addEventListener("focus", check);
    const timer = asked ? setInterval(check, 1500) : undefined;
    return () => {
      window.removeEventListener("focus", check);
      clearInterval(timer);
    };
  }, [asked]);

  useEffect(() => {
    if (snapshot?.default_status === "default") setAsked(false);
  }, [snapshot?.default_status]);

  useEffect(() => {
    if (!toast || toast.error) return;
    const timer = setTimeout(() => setToast(undefined), 2500);
    return () => clearTimeout(timer);
  }, [toast]);

  const preferences = snapshot?.config.preferences;
  useTheme(preferences?.theme ?? "system");
  const language = preferences?.language ?? "system";
  const chinese = language === "zh-CN" || (language === "system" && !!snapshot?.system_chinese);
  const t = chinese ? messages.zh : messages.en;
  useEffect(() => {
    document.documentElement.lang = chinese ? "zh-CN" : "en";
  }, [chinese]);

  const attempt = async (action: () => Promise<void>) => {
    try {
      await action();
      return true;
    } catch (e) {
      setToast({ text: `${t.failed}: ${e}`, error: true });
      return false;
    }
  };

  const save = (config: Config) =>
    attempt(async () => {
      const before = snapshot!.config;
      patch({ config });
      try {
        await api.save(config);
        // A fresh object makes the tester ask again, now that the rules are in effect.
        patch({ config: { ...config } });
      } catch (e) {
        patch({ config: before });
        throw e;
      }
    });

  if (!snapshot) return <p className="grid h-full place-items-center text-muted">{toast?.text ?? t.loading}</p>;

  const status = snapshot.default_status;
  const requestDefault = () => void attempt(async () => { await api.requestDefault(); setAsked(true); });
  const askedHint = snapshot.platform === "windows" ? t.confirmWindows : t.confirmMac;
  const defaultHint = status === "unavailable" ? t.unavailable : asked ? askedHint : t.notDefaultHint;
  const defaultControl = {
    title: status === "default" ? t.isDefault : t.notDefault,
    hint: status === "default" ? undefined : defaultHint,
    action: status === "not_default" && <Button variant="primary" onClick={requestDefault}>{t.makeDefault}</Button>,
  };

  return (
    <I18n.Provider value={t}>
      <div className="flex h-full flex-col">
        <header data-tauri-drag-region className="grid h-14 shrink-0 grid-cols-[1fr_auto_1fr] items-center px-4">
          <span />
          <nav>
            <Segmented
              label="Jink"
              value={view}
              options={[["rules", t.rules], ["browsers", t.browsers], ["settings", t.settings]]}
              onChange={setView}
            />
          </nav>
          <span className="pointer-events-none flex justify-end *:pointer-events-auto">
            <Button
              variant="primary"
              disabled={!snapshot.browsers.length}
              onClick={() => {
                setView("rules");
                setCreating(true);
              }}
            >
              <Plus size={14} />
              {t.newRule}
            </Button>
          </span>
        </header>
        <main className="flex min-h-0 flex-1 flex-col">
          {snapshot.was_reset && <p role="alert" className="mx-7 mb-2 rounded-lg bg-live-soft px-4 py-2 text-live-ink">{t.wasReset}</p>}
          {view === "rules" && (
            <RulesView config={snapshot.config} browsers={snapshot.browsers} creating={creating} onCreated={() => setCreating(false)} onChange={save} />
          )}
          {view === "browsers" && <BrowsersView config={snapshot.config} browsers={snapshot.browsers} onChange={save} />}
          {view === "settings" && (
            <SettingsView
              snapshot={snapshot}
              onChange={save}
              onPatch={patch}
              onReload={load}
              notify={(text) => setToast({ text, error: false })}
              attempt={attempt}
              defaultControl={defaultControl}
            />
          )}
        </main>
        {status === "not_default" && view !== "settings" && !toast && (
          <aside className="fixed bottom-4 left-1/2 flex w-max max-w-[calc(100vw-32px)] -translate-x-1/2 items-center gap-5 rounded-2xl bg-ink py-2.5 pr-2.5 pl-5 text-bg shadow-lift">
            <span className="min-w-0">
              <span className="block font-medium">{t.notDefault}</span>
              <span className="block text-xs opacity-70">{defaultHint}</span>
            </span>
            <button type="button" onClick={requestDefault} className="h-9 shrink-0 rounded-[10px] bg-bg px-4 font-medium text-ink hover:opacity-90">{t.makeDefault}</button>
          </aside>
        )}
        {toast && (
          <div role="status" className="fixed bottom-4 left-1/2 z-50 flex max-w-[80vw] -translate-x-1/2 items-center gap-3 rounded-2xl bg-ink py-2 pr-2 pl-5 text-bg shadow-lift">
            <span className="min-w-0 py-1 break-words">{toast.text}</span>
            <button type="button" aria-label={t.dismiss} onClick={() => setToast(undefined)} className="grid size-7 shrink-0 place-items-center rounded-lg hover:opacity-70">
              <X size={14} />
            </button>
          </div>
        )}
      </div>
    </I18n.Provider>
  );
}
