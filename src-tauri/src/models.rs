use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AiConfig {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalSettings {
    pub language: String,
    pub repo_path: String,
    pub repo_url: String,
    pub git_branch: String,
    pub portable_dirs: Vec<String>,
    pub downloads_dir: String,
    pub skill_dirs: Vec<String>,
    pub github_token: String,
    pub github_mirror: String,
    pub http_proxy: String,
    pub ai: AiConfig,
}

impl Default for LocalSettings {
    fn default() -> Self {
        let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
        let downloads_dir = if !user_profile.is_empty() {
            format!("{}\\Downloads", user_profile)
        } else {
            String::new()
        };
        let default_skill_dir = if !user_profile.is_empty() {
            format!("{}\\.agents\\skills", user_profile)
        } else {
            String::new()
        };
        Self {
            language: "zh".to_string(),
            repo_path: if !user_profile.is_empty() {
                format!("{}\\envstash-sync", user_profile)
            } else {
                String::new()
            },
            repo_url: String::new(),
            git_branch: "main".to_string(),
            portable_dirs: Vec::new(),
            downloads_dir,
            skill_dirs: if default_skill_dir.is_empty() {
                Vec::new()
            } else {
                vec![default_skill_dir]
            },
            github_token: String::new(),
            github_mirror: String::new(),
            http_proxy: String::new(),
            ai: AiConfig {
                enabled: false,
                base_url: "https://api.openai.com/v1".to_string(),
                api_key: String::new(),
                model: "gpt-4o-mini".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SoftwareKind {
    Installed,
    Portable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InstallType {
    Winget,
    Scoop,
    Github,
    DirectUrl,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    VerifiedPkg,
    ZoneUrl,
    GithubApi,
    AiSuggested,
    Unresolved,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SoftwareItem {
    pub id: String,
    pub name: String,
    pub kind: SoftwareKind,
    pub publisher: String,
    pub version: String,
    pub exe_name: String,
    pub install_location: String,
    pub icon_path: String,
    pub target_dir: String,
    pub install_type: InstallType,
    pub winget_id: String,
    pub scoop_id: String,
    pub github_repo: String,
    pub asset_pattern: String,
    pub source_url: String,
    pub download_url: String,
    pub zone_host_url: String,
    pub zone_referrer_url: String,
    pub confidence: Confidence,
    pub ai_reason: String,
    pub url_verified: Option<bool>,
    pub url_status: Option<u16>,
    pub selected: bool,
    pub notes: String,
}

impl Default for SoftwareItem {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: SoftwareKind::Installed,
            publisher: String::new(),
            version: String::new(),
            exe_name: String::new(),
            install_location: String::new(),
            icon_path: String::new(),
            target_dir: String::new(),
            install_type: InstallType::Manual,
            winget_id: String::new(),
            scoop_id: String::new(),
            github_repo: String::new(),
            asset_pattern: String::new(),
            source_url: String::new(),
            download_url: String::new(),
            zone_host_url: String::new(),
            zone_referrer_url: String::new(),
            confidence: Confidence::Unresolved,
            ai_reason: String::new(),
            url_verified: None,
            url_status: None,
            selected: false,
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SkillSourceType {
    Git,
    Bundle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub source_type: SkillSourceType,
    pub git_url: String,
    pub git_ref: String,
    pub bundle_path: String,
    pub file_count: usize,
    pub size_bytes: u64,
    pub selected: bool,
}

impl Default for SkillItem {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            path: String::new(),
            source_type: SkillSourceType::Bundle,
            git_url: String::new(),
            git_ref: String::new(),
            bundle_path: String::new(),
            file_count: 0,
            size_bytes: 0,
            selected: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConfigCategory {
    Vscode,
    Terminal,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigItem {
    pub id: String,
    pub category: ConfigCategory,
    pub label: String,
    pub source_path: String,
    pub target_path: String,
    pub bundle_path: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub selected: bool,
}

impl Default for ConfigItem {
    fn default() -> Self {
        Self {
            id: String::new(),
            category: ConfigCategory::Other,
            label: String::new(),
            source_path: String::new(),
            target_path: String::new(),
            bundle_path: String::new(),
            is_dir: false,
            size_bytes: 0,
            selected: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema_version: u32,
    pub updated_at: String,
    pub source_machine: String,
    #[serde(default)]
    pub software: Vec<SoftwareItem>,
    #[serde(default)]
    pub skills: Vec<SkillItem>,
    #[serde(default)]
    pub vscode_extensions: Vec<String>,
    #[serde(default)]
    pub configs: Vec<ConfigItem>,
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            schema_version: 1,
            updated_at: String::new(),
            source_machine: String::new(),
            software: Vec::new(),
            skills: Vec::new(),
            vscode_extensions: Vec::new(),
            configs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ToolsAvailable {
    pub git: bool,
    pub winget: bool,
    pub scoop: bool,
    pub code: bool,
    pub winget_version: String,
    pub git_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub software: Vec<SoftwareItem>,
    pub skills: Vec<SkillItem>,
    pub vscode_extensions: Vec<String>,
    pub configs: Vec<ConfigItem>,
    pub tools_available: ToolsAvailable,
    pub discovered_portable_dirs: Vec<String>,
    pub discovered_skill_dirs: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretFinding {
    pub id: String,
    pub item_label: String,
    pub file_path: String,
    pub line: usize,
    pub rule: String,
    pub snippet: String,
    pub severity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitStatus {
    pub repo_exists: bool,
    pub is_git_repo: bool,
    pub repo_path: String,
    pub remote_url: String,
    pub branch: String,
    pub dirty_files: Vec<String>,
    pub last_commit: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestorePlanItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub action: String,
    pub detail: String,
    #[serde(default)]
    pub url: String,
    pub current_state: String,
    #[serde(default)]
    pub warning: Option<String>,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreProgressEvent {
    pub id: String,
    pub name: String,
    pub stage: String,
    pub percent: u8,
    pub message: String,
    #[serde(default)]
    pub file_path: Option<String>,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSummary {
    pub manifest_path: String,
    pub software_count: usize,
    pub skill_count: usize,
    pub extension_count: usize,
    pub config_count: usize,
    pub skipped_secret_files: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UrlCheckResult {
    pub reachable: bool,
    pub status: Option<u16>,
    pub final_url: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveItemResponse {
    pub item: SoftwareItem,
    pub logs: Vec<String>,
}
