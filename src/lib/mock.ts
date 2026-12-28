// A stand-in backend for `npm run dev` in a normal browser. Never bundled.
import { mockIPC } from "@tauri-apps/api/mocks";
import type { AppRef, Condition, Config, Preview, Snapshot } from "./types";

const slack: AppRef = { name: "Slack", macos: ["com.tinyspeck.slackmacgap"], windows: ["slack.exe"] };
const target = (id: string, profile: string | null = null) => ({ browser: { type: "known" as const, id }, profile });
const query = new URLSearchParams(location.search);

let config: Config = {
  schema_version: 1,
  rules: query.has("empty")
    ? []
    : [
        { id: "1", name: "Work repos", enabled: true, mode: "all", target: target("chrome", "Profile 1"),
          conditions: [{ type: "domain", pattern: "*.github.com" }, { type: "source_app", app: slack }] },
        { id: "2", name: "", enabled: true, mode: "any", target: target("arc"),
          conditions: [{ type: "domain", pattern: "figma.com" }, { type: "url_contains", keyword: "/design/" }, { type: "url_regex", pattern: "^https://.*\\.fig$" }] },
        { id: "3", name: "Video", enabled: false, mode: "all", target: target("firefox"),
          conditions: [{ type: "domain", pattern: "*.youtube.com" }] },
      ],
  fallback: target("safari"),
  preferences: { language: (query.get("lang") as "en") ?? "system", theme: (query.get("theme") as "dark") ?? "system" },
};

const browser = (id: string, name: string, profiles: string[] = []) => ({
  browser: { type: "known" as const, id }, name, path: `/Applications/${name}.app`, icon: null, profile_names_hidden: true,
  profiles: profiles.map((n, i) => ({ id: i ? `Profile ${i}` : "Default", name: n })),
});

/** Rough: exact enough to look at the UI, the real logic is in Rust. */
function matches(c: Condition, url: URL, source: AppRef | null) {
  if (c.type === "domain") {
    const root = c.pattern.replace("*.", "");
    return url.hostname === root || (c.pattern.startsWith("*.") && url.hostname.endsWith(`.${root}`));
  }
  if (c.type === "url_contains") return url.href.includes(c.keyword);
  if (c.type === "url_regex") return new RegExp(c.pattern).test(url.href);
  return source?.name === c.app.name;
}

function explain(text: string, source: AppRef | null): Preview | null {
  let url: URL;
  try {
    url = new URL(text.includes("://") ? text : `https://${text}`);
  } catch {
    return null;
  }
  const rules = config.rules.map((r) => {
    const conditions = r.conditions.map((c) => matches(c, url, source));
    const matched = r.mode === "all" ? conditions.every(Boolean) : conditions.some(Boolean);
    return { rule_id: r.id, enabled: r.enabled, matched, conditions };
  });
  const hit = rules.find((r) => r.enabled && r.matched);
  const to = config.rules.find((r) => r.id === hit?.rule_id)?.target ?? config.fallback;
  return {
    decision: { matched_rule: hit?.rule_id ?? null, target: to, reason: hit ? "rule" : "fallback" },
    rules, url: url.href, opens: to,
  };
}

mockIPC((command, args) => {
  const a = args as Record<string, never>;
  switch (command) {
    case "get_snapshot":
      return {
        config,
        browsers: [browser("arc", "Arc"), browser("chrome", "Google Chrome", ["Personal", "Work"]), browser("safari", "Safari")],
        default_status: "not_default", autostart: false, system_chinese: navigator.language.startsWith("zh"),
        platform: "macos", version: "0.1.0", was_reset: false,
      } satisfies Snapshot;
    case "save_config":
      config = a.config;
      return;
    case "explain":
      return explain(a.url, a.source);
    case "check_condition":
      return null;
    case "source_apps":
      return { known: [slack], running: [{ name: "Notes", macos: ["com.apple.Notes"], windows: [] }] };
    case "default_status":
      return "not_default";
    case "set_autostart":
      return a.enabled;
  }
});
