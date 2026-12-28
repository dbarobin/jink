import { BrowserIcon } from "../components/browser";
import { useT } from "../lib/i18n";
import { sameBrowser, type Browser, type Config } from "../lib/types";

export function BrowsersView({ config, browsers, onChange }: { config: Config; browsers: Browser[]; onChange: (c: Config) => Promise<boolean> }) {
  const t = useT();
  return (
    <div className="mx-auto min-h-0 w-full max-w-[920px] flex-1 overflow-y-auto px-7 pt-4 pb-24">
      <h1 className="text-xl font-semibold tracking-[-0.01em]">{t.chooseFallback}</h1>
      <p className="mt-1 mb-5 text-muted">{browsers.length ? t.browsersHint : t.noBrowsers}</p>
      <div role="radiogroup" aria-label={t.fallback} className="grid grid-cols-[repeat(auto-fill,minmax(200px,1fr))] gap-3">
        {browsers.map((b) => {
          const on = !!config.fallback && sameBrowser(config.fallback.browser, b.browser);
          return (
            <button
              key={b.path}
              type="button"
              role="radio"
              aria-checked={on}
              title={b.path}
              onClick={() => !on && void onChange({ ...config, fallback: { browser: b.browser, profile: null } })}
              className={`flex min-w-0 flex-col items-start rounded-2xl p-4 text-left transition-colors ${on ? "shadow-[inset_0_0_0_2px_var(--ink)]" : "bg-fill hover:bg-fill-strong"}`}
            >
              <span className="flex w-full items-start justify-between">
                <BrowserIcon browser={b} target={b.browser} size={44} />
                {on && <span className="rounded-full bg-ink px-2 py-0.5 text-xs font-medium text-bg">{t.fallback}</span>}
              </span>
              <span className="mt-4 w-full truncate text-[14px] font-semibold">{b.name}</span>
              <span className="w-full truncate text-xs text-muted">{b.profiles.length > 1 ? b.profiles.map((p) => p.name).join(", ") : t.oneProfile}</span>
            </button>
          );
        })}
      </div>
    </div>
  );
}
