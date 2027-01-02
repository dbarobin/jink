import { invoke } from "@tauri-apps/api/core";
import type { AppRef, Condition, Config, DefaultStatus, Preview, Snapshot, SourceApps } from "./types";

export const api = {
  snapshot: () => invoke<Snapshot>("get_snapshot"),
  save: (config: Config) => invoke<void>("save_config", { config }),
  explain: (url: string, source: AppRef | null) => invoke<Preview | null>("explain", { url, source }),
  checkCondition: (condition: Condition) => invoke<string | null>("check_condition", { condition }),
  sourceApps: () => invoke<SourceApps>("source_apps"),
  defaultStatus: () => invoke<DefaultStatus>("default_status"),
  requestDefault: () => invoke<"prompted" | "settings_opened">("request_default"),
  setAutostart: (enabled: boolean) => invoke<boolean>("set_autostart", { enabled }),
  exportConfig: () => invoke<boolean>("export_config"),
  importConfig: () => invoke<Config | null>("import_config"),
  openDonation: (site: "github" | "kofi") => invoke<void>("open_donation", { site }),
};
