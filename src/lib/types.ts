// Mirrors crates/jink-core/src/model.rs and src-tauri/src/commands.rs.

export interface AppRef {
  name: string;
  macos: string[];
  windows: string[];
}

export type BrowserRef = { type: "known"; id: string } | { type: "custom"; app: AppRef };

export interface Target {
  browser: BrowserRef;
  profile: string | null;
}

export type Condition =
  | { type: "domain"; pattern: string }
  | { type: "url_contains"; keyword: string }
  | { type: "url_regex"; pattern: string }
  | { type: "source_app"; app: AppRef };

export interface Rule {
  id: string;
  name: string;
  enabled: boolean;
  mode: "all" | "any";
  conditions: Condition[];
  target: Target;
}

export type Language = "system" | "zh-CN" | "en";
export type Theme = "system" | "light" | "dark";

export interface Config {
  schema_version: number;
  rules: Rule[];
  fallback: Target | null;
  preferences: { language: Language; theme: Theme };
}

export interface Browser {
  browser: BrowserRef;
  name: string;
  path: string;
  profiles: { id: string; name: string }[];
  profile_names_hidden: boolean;
  icon: string | null;
}

export type DefaultStatus = "default" | "not_default" | "unavailable";

export interface Snapshot {
  config: Config;
  browsers: Browser[];
  default_status: DefaultStatus;
  autostart: boolean;
  system_chinese: boolean;
  platform: string;
  version: string;
  was_reset: boolean;
}

export interface Preview {
  decision: { matched_rule: string | null; target: Target | null; reason: "rule" | "fallback" | "no_target" };
  rules: { rule_id: string; enabled: boolean; matched: boolean; conditions: boolean[] }[];
  url: string;
  opens: Target | null;
}

export interface SourceApps {
  known: AppRef[];
  running: AppRef[];
}

const overlap = (a: string[], b: string[]) =>
  a.some((x) => b.some((y) => x.toLowerCase() === y.toLowerCase()));

export const sameApp = (a: AppRef, b: AppRef) =>
  overlap(a.macos, b.macos) || overlap(a.windows, b.windows);

export const sameBrowser = (a: BrowserRef, b: BrowserRef) =>
  (a.type === "known" && b.type === "known" && a.id === b.id) ||
  (a.type === "custom" && b.type === "custom" && sameApp(a.app, b.app));
