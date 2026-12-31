export interface AiConfig {
  enabled: boolean;
  base_url: string;
  api_key: string;
  model: string;
}

export type Language = "zh" | "en";

export interface LocalSettings {
  language: Language;
  repo_path: string;
  repo_url: string;
  git_branch: string;
  portable_dirs: string[];
  downloads_dir: string;
  skill_dirs: string[];
  github_token: string;
  github_mirror: string;
  http_proxy: string;
  ai: AiConfig;
}

export type SoftwareKind = "installed" | "portable";
export type InstallType = "winget" | "scoop" | "github" | "direct_url" | "manual";
export type Confidence =
  | "verified_pkg"
  | "zone_url"
  | "github_api"
  | "ai_suggested"
  | "unresolved"
  | "manual";

export interface SoftwareItem {
  id: string;
  name: string;
  kind: SoftwareKind;
  publisher: string;
  version: string;
  exe_name: string;
  install_location: string;
  icon_path: string;
  target_dir: string;
  install_type: InstallType;
  winget_id: string;
  scoop_id: string;
  github_repo: string;
  asset_pattern: string;
  source_url: string;
  download_url: string;
  zone_host_url: string;
  zone_referrer_url: string;
  confidence: Confidence;
  ai_reason: string;
  url_verified: boolean | null;
  url_status: number | null;
  selected: boolean;
  notes: string;
}

export type SkillSourceType = "git" | "bundle";

export interface SkillItem {
  id: string;
  name: string;
  path: string;
  source_type: SkillSourceType;
  git_url: string;
  git_ref: string;
  bundle_path: string;
  file_count: number;
  size_bytes: number;
  selected: boolean;
}

export type ConfigCategory = "vscode" | "terminal" | "other";

export interface ConfigItem {
  id: string;
  category: ConfigCategory;
  label: string;
  source_path: string;
  target_path: string;
  bundle_path: string;
  is_dir: boolean;
  size_bytes: number;
  selected: boolean;
}

export interface Manifest {
  schema_version: number;
  updated_at: string;
  source_machine: string;
  software: SoftwareItem[];
  skills: SkillItem[];
  vscode_extensions: string[];
  configs: ConfigItem[];
}

export interface ToolsAvailable {
  git: boolean;
  winget: boolean;
  scoop: boolean;
  code: boolean;
  winget_version: string;
  git_version: string;
}

export interface DiscoveredDirs {
  portable_dirs: string[];
  skill_dirs: string[];
  downloads_dir: string;
}

export interface ScanResult {
  software: SoftwareItem[];
  skills: SkillItem[];
  vscode_extensions: string[];
  configs: ConfigItem[];
  tools_available: ToolsAvailable;
  discovered_portable_dirs: string[];
  discovered_skill_dirs: string[];
  warnings: string[];
}

export interface SecretFinding {
  id: string;
  item_label: string;
  file_path: string;
  line: number;
  rule: string;
  snippet: string;
  severity: string;
}

export interface GitStatus {
  repo_exists: boolean;
  is_git_repo: boolean;
  repo_path: string;
  remote_url: string;
  branch: string;
  dirty_files: string[];
  last_commit: string;
  message: string;
}

export interface RestorePlanItem {
  id: string;
  name: string;
  category: string;
  action: string;
  detail: string;
  url?: string;
  current_state: string;
  warning?: string | null;
  selected: boolean;
}

export interface RestoreProgressEvent {
  id: string;
  name: string;
  stage: string;
  percent: number;
  message: string;
  file_path?: string | null;
  done: boolean;
  error: string | null;
}

export interface ExportSummary {
  manifest_path: string;
  software_count: number;
  skill_count: number;
  extension_count: number;
  config_count: number;
  skipped_secret_files: number;
}

export interface UrlCheckResult {
  reachable: boolean;
  status: number | null;
  final_url: string;
  message: string;
}

export interface ResolveItemResponse {
  item: SoftwareItem;
  logs: string[];
}
