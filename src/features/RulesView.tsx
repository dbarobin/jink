import { closestCenter, DndContext, KeyboardSensor, PointerSensor, useSensor, useSensors, type DragEndEvent } from "@dnd-kit/core";
import { arrayMove, SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { GripVertical, Link2, Plus, X } from "lucide-react";
import { Fragment, useEffect, useState } from "react";
import { AppSelect } from "../components/AppSelect";
import { FallbackPicker, findBrowser, refName, TargetLabel } from "../components/browser";
import { Leader, Track, type Signal } from "../components/track";
import { Switch } from "../components/ui";
import { api } from "../lib/api";
import { useT, type Messages } from "../lib/i18n";
import { sameBrowser, type AppRef, type Browser, type Condition, type Config, type Preview, type Rule, type SourceApps } from "../lib/types";
import { RuleEditor } from "./RuleEditor";

type Trace = Preview["rules"][number];

/** A condition as it reads in a sentence: `*.github.com and from Slack`. */
function Phrase({ condition: c, met, t }: { condition: Condition; met?: boolean; t: Messages }) {
  const lead = { domain: "", url_contains: t.sayContains, url_regex: t.sayRegex, source_app: t.sayFrom }[c.type];
  const value = c.type === "source_app" ? c.app.name : c.type === "url_contains" ? c.keyword : c.pattern;
  return (
    <span className={met ? "text-live-ink" : ""}>
      {lead && `${lead} `}
      <span className={c.type === "source_app" ? "font-medium" : "font-mono text-[0.92em]"}>{value}</span>
    </span>
  );
}

function Sentence({ rule, trace }: { rule: Rule; trace?: Trace }) {
  const t = useT();
  return rule.conditions.map((c, i) => (
    <Fragment key={i}>
      {i > 0 && <span className="text-muted"> {rule.mode === "all" ? t.and : t.or} </span>}
      <Phrase condition={c} met={trace?.conditions[i]} t={t} />
    </Fragment>
  ));
}

function RuleRow({ rule, trace, signal, at, browsers, onToggle, onEdit }: {
  rule: Rule;
  trace?: Trace;
  signal: Signal;
  at: number;
  browsers: Browser[];
  onToggle: (enabled: boolean) => void;
  onEdit: () => void;
}) {
  const t = useT();
  const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({ id: rule.id });
  const quiet = !rule.enabled || signal === "off" || signal === "pass";
  return (
    <li
      ref={setNodeRef}
      style={{ transform: CSS.Translate.toString(transform), transition }}
      className={`group relative flex min-h-[72px] items-center rounded-xl pr-4 ${isDragging ? "z-10 bg-bg shadow-lift" : ""}`}
    >
      <Track signal={signal} at={at} faded={!rule.enabled} />
      <button
        ref={setActivatorNodeRef}
        {...attributes}
        {...listeners}
        aria-label={t.reorder}
        className={`absolute top-1/2 left-0 grid h-8 w-5 -translate-y-1/2 cursor-grab touch-none place-items-center rounded text-muted opacity-0 group-hover:opacity-100 focus-visible:opacity-100 ${isDragging ? "opacity-100" : ""}`}
      >
        <GripVertical size={14} />
      </button>
      <button type="button" onClick={onEdit} className="ml-[60px] flex min-h-[72px] min-w-0 flex-1 items-center rounded-lg py-3 pl-2.5 text-left">
        <span className={`max-w-[62%] min-w-0 transition-opacity ${quiet ? "opacity-50" : ""}`}>
          {rule.name && <span className="block truncate text-[14px] font-semibold">{rule.name}</span>}
          <span className={`line-clamp-2 break-words ${rule.name ? "text-xs leading-relaxed text-muted" : "text-[14px] font-medium"}`}>
            <Sentence rule={rule} trace={trace} />
          </span>
        </span>
        <Leader signal={signal} at={at} faded={!rule.enabled} />
        <span className={`w-[168px] shrink-0 transition-opacity ${quiet ? "opacity-50" : ""}`}>
          <TargetLabel target={rule.target} browsers={browsers} />
        </span>
      </button>
      <Switch checked={rule.enabled} label={t.enableRule} onChange={onToggle} />
    </li>
  );
}

const STARTERS = [
  { key: "starterDomain", condition: { type: "domain", pattern: "*.github.com" } },
  { key: "starterApp", condition: { type: "source_app", app: { name: "", macos: [], windows: [] } } },
  { key: "starterUrl", condition: { type: "url_contains", keyword: "/meeting/" } },
] as const;

export function RulesView({ config, browsers, creating, onCreated, onChange }: {
  config: Config;
  browsers: Browser[];
  creating: boolean;
  onCreated: () => void;
  onChange: (c: Config) => Promise<boolean>;
}) {
  const t = useT();
  const [editing, setEditing] = useState<{ rule: Rule; isNew: boolean } | null>(null);
  const [apps, setApps] = useState<SourceApps>({ known: [], running: [] });
  const [url, setUrl] = useState("");
  const [source, setSource] = useState<AppRef | null>(null);
  const [preview, setPreview] = useState<Preview | null | undefined>();
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 4 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  const { rules, fallback } = config;

  useEffect(() => {
    void api.sourceApps().then(setApps);
  }, []);

  // `config` is replaced only after it was saved, so the preview is never stale.
  useEffect(() => {
    let current = true;
    if (!url.trim()) setPreview(undefined);
    else void api.explain(url, source).then((p) => current && setPreview(p));
    return () => {
      current = false;
    };
  }, [url, source, config]);

  const create = (condition: Condition = { type: "domain", pattern: "" }) => {
    const target = fallback ?? (browsers[0] && { browser: browsers[0].browser, profile: null });
    if (!target) return;
    setEditing({ isNew: true, rule: { id: crypto.randomUUID(), name: "", enabled: true, mode: "all", conditions: [condition], target } });
  };

  useEffect(() => {
    if (!creating) return;
    create();
    onCreated();
  }, [creating]);

  const setRules = (next: Rule[]) => onChange({ ...config, rules: next });

  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return;
    const index = (id: unknown) => rules.findIndex((r) => r.id === id);
    void setRules(arrayMove(rules, index(active.id), index(over.id)));
  };

  const save = async (rule: Rule) => {
    const next = editing!.isNew ? [...rules, rule] : rules.map((r) => (r.id === rule.id ? rule : r));
    if (await setRules(next)) setEditing(null);
  };

  const hit = preview ? rules.findIndex((r) => r.id === preview.decision.matched_rule) : -1;
  const signal = (i: number): Signal => {
    if (!preview) return "idle";
    if (hit < 0) return i === rules.length ? "turn" : "pass";
    return i < hit ? "pass" : i === hit ? "turn" : "off";
  };
  const wanted = preview?.decision.target;
  const opens = preview?.opens;
  const degraded = wanted && opens && (!sameBrowser(wanted.browser, opens.browser) || wanted.profile !== opens.profile);
  const opensName = opens && (findBrowser(opens.browser, browsers)?.name ?? refName(opens.browser));
  const message = preview === null ? t.notALink : preview && !opens ? t.nothingOpens : degraded ? `${t.targetMissing} ${t.opensIn} ${opensName}` : "";

  return (
    <div className="mx-auto flex min-h-0 w-full max-w-[920px] flex-1 flex-col px-7">
      {/* Where a link enters. The trunk starts under its icon. */}
      <section aria-label={t.testUrl} className="relative z-10 shrink-0 pt-2">
        <div className="flex h-13 items-center rounded-2xl bg-fill pr-2 focus-within:shadow-[inset_0_0_0_2px_var(--ink)]">
          <span aria-hidden className={`ml-[13px] grid size-7 shrink-0 place-items-center rounded-full transition-colors ${preview ? "beam text-white" : "bg-ink text-bg"}`}>
            <Link2 size={14} />
          </span>
          <input
            className="h-full min-w-0 flex-1 bg-transparent px-3.5 text-[14px] outline-none placeholder:text-muted"
            aria-label={t.testUrl}
            placeholder={t.testPlaceholder}
            spellCheck={false}
            autoCapitalize="off"
            autoCorrect="off"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            onKeyDown={(e) => e.key === "Escape" && setUrl("")}
          />
          {url && (
            <button type="button" aria-label={t.clear} onClick={() => setUrl("")} className="mr-1 grid size-8 place-items-center rounded-lg text-muted hover:text-ink">
              <X size={14} />
            </button>
          )}
          <AppSelect className="h-9 max-w-52 bg-bg" prefix={t.sayFrom} value={source} apps={apps} empty={t.anyApp} label={t.clicked} onChange={setSource} />
        </div>
        <p role="status" className={message ? "pt-2 pl-[70px] text-xs text-danger" : "sr-only"}>
          {message || (opensName && `${t.opensIn} ${opensName}`)}
        </p>
      </section>

      <div className="min-h-0 flex-1 overflow-y-auto pb-24">
        <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={onDragEnd}>
          <SortableContext items={rules} strategy={verticalListSortingStrategy}>
            <ol>
              {rules.map((rule, i) => (
                <RuleRow
                  key={rule.id}
                  rule={rule}
                  trace={preview?.rules[i]}
                  signal={signal(i)}
                  at={i}
                  browsers={browsers}
                  onToggle={(enabled) => void setRules(rules.map((r) => (r.id === rule.id ? { ...r, enabled } : r)))}
                  onEdit={() => setEditing({ rule, isNew: false })}
                />
              ))}
            </ol>
          </SortableContext>
        </DndContext>

        {rules.length === 0 && browsers.length > 0 && (
          <div className="relative py-7 pl-[70px]">
            <span aria-hidden className={`absolute inset-y-0 left-[26px] w-[3px] ${preview ? "bg-live" : "bg-track"}`} />
            <h2 className="text-xl font-semibold tracking-[-0.01em]">{t.noRules}</h2>
            <p className="mt-1 max-w-md text-muted">{t.noRulesHint}</p>
            <div className="mt-4 flex flex-wrap gap-2">
              {STARTERS.map(({ key, condition }) => (
                <button key={key} type="button" onClick={() => create(condition as Condition)} className="flex h-9 items-center gap-2 rounded-lg bg-fill px-3 font-medium hover:bg-fill-strong">
                  <Plus size={14} className="text-muted" />
                  {t[key]}
                </button>
              ))}
            </div>
          </div>
        )}

        {fallback && (
          <div className="relative flex min-h-[72px] items-center pr-4">
            <Track signal={signal(rules.length)} at={rules.length} last />
            <span className={`ml-[70px] text-[14px] font-semibold transition-opacity ${signal(rules.length) === "off" ? "opacity-50" : ""}`}>{t.everythingElse}</span>
            <Leader signal={signal(rules.length)} at={rules.length} />
            <div className={`w-[202px] shrink-0 transition-opacity ${signal(rules.length) === "off" ? "opacity-50" : ""}`}>
              <FallbackPicker target={fallback} browsers={browsers} onChange={(f) => void onChange({ ...config, fallback: f })} />
            </div>
          </div>
        )}
      </div>

      {editing && (
        <RuleEditor
          {...editing}
          browsers={browsers}
          apps={apps}
          onSave={save}
          onDelete={async () => {
            if (await setRules(rules.filter((r) => r.id !== editing.rule.id))) setEditing(null);
          }}
          onClose={() => setEditing(null)}
        />
      )}
    </div>
  );
}
