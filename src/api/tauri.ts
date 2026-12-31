import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  ConfigItem,
  DiscoveredDirs,
  ExportSummary,
  GitStatus,
  LocalSettings,
  Manifest,
  ResolveItemResponse,
  RestorePlanItem,
  RestoreProgressEvent,
  ScanResult,
  SecretFinding,
  SkillItem,
  SoftwareItem,
  ToolsAvailable,
  UrlCheckResult,
} from "../types";

export const api = {
  getSettings: () => invoke<LocalSettings>("get_settings"),
  saveSettings: (newSettings: LocalSettings) =>
    invoke<void>("save_settings", { newSettings }),
  loadDraft: () => invoke<ScanResult | null>("load_draft"),
  saveDraft: (draft: ScanResult) => invoke<void>("save_draft", { draft }),
  clearDraft: () => invoke<void>("clear_draft"),
  detectTools: () => invoke<ToolsAvailable>("detect_tools"),
  autoDiscoverDirs: () => invoke<DiscoveredDirs>("auto_discover_dirs"),
  scanEnvironment: () => invoke<ScanResult>("scan_environment"),
  getAppIcons: (paths: string[]) =>
    invoke<Record<string, string>>("get_app_icons", { paths }),
  resolveSoftwareItem: (item: SoftwareItem, allowAi: boolean) =>
    invoke<ResolveItemResponse>("resolve_software_item", { item, allowAi }),
  verifyUrl: (url: string) => invoke<UrlCheckResult>("verify_url", { url }),
  scanSecrets: (skills: SkillItem[], configs: ConfigItem[]) =>
    invoke<SecretFinding[]>("scan_secrets", { skills, configs }),
  previewManifest: (
    software: SoftwareItem[],
    skills: SkillItem[],
    vscodeExtensions: string[],
    configs: ConfigItem[]
  ) =>
    invoke<string>("preview_manifest", {
      software,
      skills,
      vscodeExtensions,
      configs,
    }),
  exportToRepo: (
    software: SoftwareItem[],
    skills: SkillItem[],
    vscodeExtensions: string[],
    configs: ConfigItem[],
    skipSecretFiles: string[]
  ) =>
    invoke<ExportSummary>("export_to_repo", {
      software,
      skills,
      vscodeExtensions,
      configs,
      skipSecretFiles,
    }),
  loadRepoManifest: () => invoke<Manifest>("load_repo_manifest"),
  gitStatus: () => invoke<GitStatus>("git_status"),
  gitInitOrClone: () => invoke<string>("git_init_or_clone"),
  gitTestRemote: (remoteUrl: string) =>
    invoke<string>("git_test_remote", { remoteUrl }),
  gitPull: () => invoke<string>("git_pull"),
  gitCommitPush: (message: string, push: boolean) =>
    invoke<string>("git_commit_push", { message, push }),
  getRestorePlan: () => invoke<RestorePlanItem[]>("get_restore_plan"),
  runRestore: (selectedIds: string[]) =>
    invoke<string>("run_restore", { selectedIds }),
  fetchAiModels: (baseUrl: string, apiKey: string) =>
    invoke<string[]>("fetch_ai_models", { baseUrl, apiKey }),
  openUrl: (url: string) => invoke<void>("open_url", { url }),
  openDownloadsDir: () => invoke<string>("open_downloads_dir"),
  revealFile: (path: string) => invoke<void>("reveal_file", { path }),
  pickDirectory: async (title: string): Promise<string | null> => {
    const selected = await open({ directory: true, multiple: false, title });
    return typeof selected === "string" ? selected : null;
  },
  onRestoreProgress: (
    cb: (evt: RestoreProgressEvent) => void
  ): Promise<UnlistenFn> =>
    listen<RestoreProgressEvent>("restore-progress", (e) => cb(e.payload)),
};

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
