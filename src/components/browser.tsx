import { useT } from "../lib/i18n";
import { sameBrowser, type Browser, type BrowserRef, type Target } from "../lib/types";
import { Picker } from "./ui";

export const findBrowser = (ref: BrowserRef, browsers: Browser[]) => browsers.find((b) => sameBrowser(b.browser, ref));

export const refName = (ref: BrowserRef) => (ref.type === "custom" ? ref.app.name : ref.id[0].toUpperCase() + ref.id.slice(1));

/** Stand-ins where the system gives us no icon: one cool family, told apart by letter. */
const COLORS: Record<string, string> = {
  safari: "#2f9df4",
  chrome: "#3f6fff",
  arc: "#8b7bff",
  edge: "#14a3b8",
  firefox: "#a274f5",
  brave: "#5f7290",
  vivaldi: "#5a6bd6",
  opera: "#7487a6",
  chromium: "#4f8df0",
  zen: "#6b7688",
  dia: "#a070e8",
  orion: "#5e5fc9",
  duckduckgo: "#3fa796",
};
const badgeColor = (ref: BrowserRef) => (ref.type === "known" && COLORS[ref.id]) || "#6b7a94";

export function BrowserIcon({ browser, target, size = 24 }: { browser?: Browser; target: BrowserRef; size?: number }) {
  if (browser?.icon) return <img src={browser.icon} alt="" width={size} height={size} className="shrink-0" />;
  return (
    <span
      aria-hidden
      style={{ width: size, height: size, fontSize: size * 0.5, background: badgeColor(target) }}
      className="grid shrink-0 place-items-center rounded-full font-semibold text-white"
    >
      {(browser?.name ?? refName(target)).replace(/^(Google|Microsoft) /, "")[0]}
    </span>
  );
}

export function TargetLabel({ target, browsers }: { target: Target; browsers: Browser[] }) {
  const t = useT();
  const browser = findBrowser(target.browser, browsers);
  const profile = browser?.profiles.find((p) => p.id === target.profile);
  return (
    <span className="flex min-w-0 items-center gap-2.5">
      <BrowserIcon browser={browser} target={target.browser} size={28} />
      <span className="min-w-0 leading-tight">
        <span className="block truncate font-medium">{browser?.name ?? refName(target.browser)}</span>
        {profile && <span className="block truncate text-xs text-muted">{profile.name}</span>}
        {!browser && <span className="block truncate text-xs text-danger">{t.notInstalled}</span>}
      </span>
    </span>
  );
}

/** Compact picker for the fallback at the end of the line. */
export function FallbackPicker({ target, browsers, onChange }: { target: Target; browsers: Browser[]; onChange: (t: Target) => void }) {
  const t = useT();
  const options = browsers.flatMap((b) => [
    { target: { browser: b.browser, profile: null } as Target, text: b.name },
    ...(b.profiles.length > 1 ? b.profiles.map((p) => ({ target: { browser: b.browser, profile: p.id }, text: `${b.name} · ${p.name}` })) : []),
  ]);
  const index = options.findIndex((o) => sameBrowser(o.target.browser, target.browser) && o.target.profile === target.profile);
  return (
    <Picker
      label={t.fallback}
      value={index}
      className="-mr-1 h-11 pr-2 pl-0 hover:bg-fill"
      display={<TargetLabel target={target} browsers={browsers} />}
      onChange={(v) => onChange(options[Number(v)].target)}
    >
      {index < 0 && <option value={-1}>{refName(target.browser)}</option>}
      {options.map((o, i) => <option key={i} value={i}>{o.text}</option>)}
    </Picker>
  );
}

const tile = (on: boolean) =>
  `rounded-xl transition-colors ${on ? "bg-bg shadow-[inset_0_0_0_2px_var(--ink)]" : "bg-fill hover:bg-fill-strong"}`;

/** Browser tiles, then the profiles of the chosen one. */
export function TargetPicker({ target, browsers, onChange }: { target: Target; browsers: Browser[]; onChange: (t: Target) => void }) {
  const t = useT();
  const chosen = findBrowser(target.browser, browsers);
  const profiles = [{ id: "", name: t.anyProfile }, ...(chosen?.profiles ?? [])];
  const lost = target.profile && !chosen?.profiles.some((p) => p.id === target.profile);
  if (lost) profiles.push({ id: target.profile!, name: `${target.profile} (${t.notInstalled})` });
  return (
    <>
      <div role="radiogroup" aria-label={t.openIn} className="grid grid-cols-4 gap-2">
        {browsers.map((b) => {
          const on = b === chosen;
          return (
            <button
              key={b.path}
              type="button"
              role="radio"
              aria-checked={on}
              title={b.name}
              onClick={() => !on && onChange({ browser: b.browser, profile: null })}
              className={`flex min-w-0 flex-col items-center gap-1.5 px-1 pt-3 pb-2 ${tile(on)}`}
            >
              <BrowserIcon browser={b} target={b.browser} size={32} />
              <span className="w-full truncate text-center text-xs">{b.name.replace(/^(Google|Microsoft) /, "")}</span>
            </button>
          );
        })}
      </div>
      {!chosen && <p className="text-xs text-danger">{`${refName(target.browser)}: ${t.notInstalled}`}</p>}
      {chosen && (chosen.profiles.length > 1 || lost) && (
        <div role="radiogroup" aria-label={t.profile} className="flex flex-wrap gap-1.5">
          {profiles.map((p) => (
            <button
              key={p.id}
              type="button"
              role="radio"
              aria-checked={(target.profile ?? "") === p.id}
              onClick={() => onChange({ ...target, profile: p.id || null })}
              className={`h-8 max-w-full truncate px-3 ${tile((target.profile ?? "") === p.id)}`}
            >
              {p.name}
            </button>
          ))}
        </div>
      )}
      {chosen?.profile_names_hidden && chosen.profiles.length > 1 && <p className="text-xs text-muted">{t.namesHidden}</p>}
    </>
  );
}
