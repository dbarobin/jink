import { AppWindow, Globe, Plus, Regex, TextSearch, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { AppSelect } from "../components/AppSelect";
import { TargetPicker } from "../components/browser";
import { Button, Picker, Segmented } from "../components/ui";
import { api } from "../lib/api";
import { useT } from "../lib/i18n";
import type { Browser, Condition, Rule, SourceApps } from "../lib/types";

const TYPES = { domain: Globe, url_contains: TextSearch, url_regex: Regex, source_app: AppWindow };
type Kind = Condition["type"];

const blank = (type: Kind): Condition => {
  if (type === "url_contains") return { type, keyword: "" };
  if (type === "source_app") return { type, app: { name: "", macos: [], windows: [] } };
  return { type, pattern: "" };
};

const textOf = (c: Condition) => (c.type === "url_contains" ? c.keyword : c.type === "source_app" ? "" : c.pattern);

/** Keeps what was typed when switching between the text conditions. */
const convert = (c: Condition, type: Kind): Condition => {
  const next = blank(type);
  if (next.type === "url_contains") return { ...next, keyword: textOf(c) };
  if (next.type === "source_app") return next;
  return { ...next, pattern: textOf(c) };
};

export function RuleEditor({ rule, isNew, browsers, apps, onSave, onDelete, onClose }: {
  rule: Rule;
  isNew: boolean;
  browsers: Browser[];
  apps: SourceApps;
  onSave: (rule: Rule) => void;
  onDelete: () => void;
  onClose: () => void;
}) {
  const t = useT();
  const dialog = useRef<HTMLDialogElement>(null);
  const [draft, setDraft] = useState(rule);
  const [errors, setErrors] = useState<(string | null)[]>([]);
  const [confirming, setConfirming] = useState(false);

  useEffect(() => {
    if (dialog.current?.open) return;
    dialog.current?.showModal();
    // The dialog focuses the name; a new rule starts with its condition.
    if (isNew) dialog.current?.querySelector<HTMLElement>("section input, section select")?.focus();
  }, []);

  const setCondition = (index: number, next: Condition) => {
    setDraft({ ...draft, conditions: draft.conditions.map((c, i) => (i === index ? next : c)) });
    setErrors(errors.map((e, i) => (i === index ? null : e)));
  };

  const submit = async () => {
    const found = await Promise.all(draft.conditions.map(api.checkCondition));
    setErrors(found);
    if (found.every((e) => !e)) onSave({ ...draft, name: draft.name.trim() });
  };

  const placeholder = { domain: t.domainPlaceholder, url_contains: t.containsPlaceholder, url_regex: t.regexPlaceholder };

  return (
    <dialog
      ref={dialog}
      onClose={onClose}
      onMouseDown={(e) => e.target === dialog.current && dialog.current.close()}
      aria-label={isNew ? t.newRule : t.editRule}
      className="sheet w-[420px] max-w-[90vw] bg-bg text-ink shadow-lift"
    >
      <form
        className="flex h-full flex-col"
        onSubmit={(e) => {
          e.preventDefault();
          void submit();
        }}
      >
        <div className="flex items-start gap-2 px-6 pt-6">
          <input
            className="-mx-1.5 min-w-0 flex-1 rounded-md bg-transparent px-1.5 text-xl font-semibold tracking-[-0.01em] outline-none placeholder:text-muted/60 focus:bg-fill"
            aria-label={t.name}
            placeholder={isNew ? t.newRule : t.namePlaceholder}
            value={draft.name}
            onChange={(e) => setDraft({ ...draft, name: e.target.value })}
          />
          <Button variant="ghost" className="-mt-0.5 -mr-2 !px-2" aria-label={t.cancel} onClick={() => dialog.current?.close()}><X size={16} /></Button>
        </div>

        <div className="flex min-h-0 flex-1 flex-col gap-7 overflow-y-auto px-6 pt-6 pb-6">
          <section className="flex flex-col gap-2.5">
            <div className="flex min-h-8 items-center justify-between gap-3">
              <h3 className="font-semibold">{t.when}</h3>
              {draft.conditions.length > 1 && (
                <Segmented label={t.when} value={draft.mode} options={[["all", t.all], ["any", t.any]]} onChange={(mode) => setDraft({ ...draft, mode })} />
              )}
            </div>
            {draft.conditions.map((c, i) => {
              const Icon = TYPES[c.type];
              return (
                <div key={i} className="rounded-xl bg-fill p-1.5">
                  <div className="flex items-center">
                    <Picker
                      label={t.conditionType}
                      value={c.type}
                      className="h-8 flex-1 !px-2 hover:bg-fill-strong"
                      display={<><Icon size={14} className="shrink-0 text-muted" /><span className="truncate font-medium">{t[c.type]}</span></>}
                      onChange={(v) => setCondition(i, convert(c, v as Kind))}
                    >
                      {(Object.keys(TYPES) as Kind[]).map((type) => <option key={type} value={type}>{t[type]}</option>)}
                    </Picker>
                    {draft.conditions.length > 1 && (
                      <button
                        type="button"
                        aria-label={t.removeCondition}
                        className="grid size-8 shrink-0 place-items-center rounded-lg text-muted hover:bg-fill-strong hover:text-ink"
                        onClick={() => {
                          setDraft({ ...draft, conditions: draft.conditions.filter((_, j) => j !== i) });
                          setErrors(errors.filter((_, j) => j !== i));
                        }}
                      >
                        <X size={14} />
                      </button>
                    )}
                  </div>
                  <div className="mt-1">
                    {c.type === "source_app" ? (
                      <AppSelect
                        value={c.app.name ? c.app : null}
                        apps={apps}
                        empty={t.chooseApp}
                        label={t.source_app}
                        className="bg-bg"
                        onChange={(app) => setCondition(i, app ? { ...c, app } : blank("source_app"))}
                      />
                    ) : (
                      <input
                        className="field !bg-bg font-mono text-xs"
                        aria-label={t[c.type]}
                        aria-invalid={!!errors[i]}
                        spellCheck={false}
                        autoCapitalize="off"
                        autoCorrect="off"
                        placeholder={placeholder[c.type]}
                        value={textOf(c)}
                        onChange={(e) => setCondition(i, c.type === "url_contains" ? { ...c, keyword: e.target.value } : { ...c, pattern: e.target.value })}
                      />
                    )}
                  </div>
                  {errors[i] ? (
                    <p role="alert" className="px-2 pt-1.5 pb-0.5 text-xs break-words whitespace-pre-wrap text-danger">{`${t.invalid}: ${errors[i]}`}</p>
                  ) : (
                    c.type === "domain" && c.pattern.startsWith("*.") && <p className="px-2 pt-1.5 pb-0.5 text-xs text-muted">{t.domainHint}</p>
                  )}
                </div>
              );
            })}
            <Button variant="ghost" className="-ml-2 self-start !px-2" onClick={() => setDraft({ ...draft, conditions: [...draft.conditions, blank("domain")] })}>
              <Plus size={14} />
              {t.addCondition}
            </Button>
          </section>

          <section className="flex flex-col gap-2.5">
            <h3 className="font-semibold">{t.openIn}</h3>
            <TargetPicker target={draft.target} browsers={browsers} onChange={(target) => setDraft({ ...draft, target })} />
          </section>
        </div>

        <footer className="flex items-center gap-2 border-t border-line px-6 py-4">
          {!isNew && (
            <Button variant="danger" className="-ml-3" onClick={() => (confirming ? onDelete() : setConfirming(true))} onBlur={() => setConfirming(false)}>
              {confirming ? t.confirmDelete : t.delete}
            </Button>
          )}
          <span className="flex-1" />
          <Button onClick={() => dialog.current?.close()}>{t.cancel}</Button>
          <Button variant="primary" type="submit" className="!px-5">{t.save}</Button>
        </footer>
      </form>
    </dialog>
  );
}
