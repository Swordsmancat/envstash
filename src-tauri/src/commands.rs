use crate::models::{
    ConfigItem, ExportSummary, GitStatus, LocalSettings, Manifest, ResolveItemResponse,
    RestorePlanItem, ScanResult, SecretFinding, SkillItem, SkillSourceType, SoftwareItem,
    ToolsAvailable, UrlCheckResult,
};
use crate::paths::{computer_name, copy_path_filtered, expand_path};
use crate::{git_sync, icons, installer, manifest, resolver, scanner, secrets, settings};
use std::collections::HashMap;
use std::path::Path;
use tauri::AppHandle;

#[tauri::command]
pub async fn get_app_icons(paths: Vec<String>) -> Result<HashMap<String, String>, String> {
    tauri::async_runtime::spawn_blocking(move || icons::extract_icons_batch(paths))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings() -> LocalSettings {
    settings::load_settings()
}

#[tauri::command]
pub fn save_settings(new_settings: LocalSettings) -> Result<(), String> {
    settings::save_settings(&new_settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_draft() -> Option<ScanResult> {
    settings::load_draft()
}

#[tauri::command]
pub fn save_draft(draft: ScanResult) -> Result<(), String> {
    settings::save_draft(&draft).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_draft() -> Result<(), String> {
    settings::clear_draft().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn detect_tools() -> ToolsAvailable {
    scanner::detect_tools()
}

#[tauri::command]
pub async fn auto_discover_dirs() -> Result<scanner::discover::DiscoveredDirs, String> {
    let cfg = settings::load_settings();
    tauri::async_runtime::spawn_blocking(move || {
        scanner::discover::auto_discover_all(&cfg.portable_dirs, &cfg.skill_dirs)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn scan_environment() -> Result<ScanResult, String> {
    let cfg = settings::load_settings();
    let existing = manifest::load_manifest(&cfg.repo_path).ok();
    let result = tauri::async_runtime::spawn_blocking(move || {
        scanner::run_full_scan(&cfg, existing.as_ref())
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub async fn resolve_software_item(
    item: SoftwareItem,
    allow_ai: bool,
) -> Result<ResolveItemResponse, String> {
    let cfg = settings::load_settings();
    let tools = scanner::detect_tools();
    let resp = resolver::resolve_single_item(item, &cfg, tools.winget, allow_ai).await;
    Ok(resp)
}

#[tauri::command]
pub async fn verify_url(url: String) -> Result<UrlCheckResult, String> {
    let cfg = settings::load_settings();
    let client = resolver::build_http_client(&cfg);
    Ok(resolver::check_url_reachable(&client, &url).await)
}

#[tauri::command]
pub fn scan_secrets(
    skills: Vec<SkillItem>,
    configs: Vec<ConfigItem>,
) -> Vec<SecretFinding> {
    secrets::scan_for_secrets(&skills, &configs)
}

#[tauri::command]
pub fn preview_manifest(
    software: Vec<SoftwareItem>,
    skills: Vec<SkillItem>,
    vscode_extensions: Vec<String>,
    configs: Vec<ConfigItem>,
) -> Result<String, String> {
    let m = build_manifest(software, skills, vscode_extensions, configs);
    manifest::render_manifest_toml(&m).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_to_repo(
    software: Vec<SoftwareItem>,
    skills: Vec<SkillItem>,
    vscode_extensions: Vec<String>,
    configs: Vec<ConfigItem>,
    skip_secret_files: Vec<String>,
) -> Result<ExportSummary, String> {
    let cfg = settings::load_settings();
    if cfg.repo_path.trim().is_empty() {
        return Err("请先在设置中配置同步仓库本地路径".to_string());
    }
    let repo = Path::new(&cfg.repo_path);
    std::fs::create_dir_all(repo).map_err(|e| e.to_string())?;

    let mut skipped_count = 0usize;

    // Copy selected bundle skills
    for sk in skills.iter().filter(|s| s.selected && s.source_type == SkillSourceType::Bundle) {
        let src = expand_path(&sk.path);
        let dst = repo.join(&sk.bundle_path);
        if src.exists() {
            skipped_count += copy_path_filtered(&src, &dst, &skip_secret_files)
                .map_err(|e| e.to_string())?;
        }
    }

    // Copy selected configs
    for c in configs.iter().filter(|c| c.selected) {
        let src = expand_path(&c.source_path);
        let dst = repo.join(&c.bundle_path);
        if src.exists() {
            skipped_count += copy_path_filtered(&src, &dst, &skip_secret_files)
                .map_err(|e| e.to_string())?;
        }
    }

    let m = build_manifest(
        software.into_iter().filter(|s| s.selected).collect(),
        skills.into_iter().filter(|s| s.selected).collect(),
        vscode_extensions,
        configs.into_iter().filter(|c| c.selected).collect(),
    );

    let manifest_path = manifest::save_manifest(&cfg.repo_path, &m).map_err(|e| e.to_string())?;
    let _ = git_sync::ensure_gitignore(repo);

    Ok(ExportSummary {
        manifest_path: manifest_path.to_string_lossy().to_string(),
        software_count: m.software.len(),
        skill_count: m.skills.len(),
        extension_count: m.vscode_extensions.len(),
        config_count: m.configs.len(),
        skipped_secret_files: skipped_count,
    })
}

fn build_manifest(
    software: Vec<SoftwareItem>,
    skills: Vec<SkillItem>,
    vscode_extensions: Vec<String>,
    configs: Vec<ConfigItem>,
) -> Manifest {
    Manifest {
        schema_version: 1,
        updated_at: chrono::Local::now().to_rfc3339(),
        source_machine: computer_name(),
        software,
        skills,
        vscode_extensions,
        configs,
    }
}

#[tauri::command]
pub fn load_repo_manifest() -> Result<Manifest, String> {
    let cfg = settings::load_settings();
    manifest::load_manifest(&cfg.repo_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn git_status() -> GitStatus {
    let cfg = settings::load_settings();
    git_sync::get_status(&cfg.repo_path, &cfg.language)
}

#[tauri::command]
pub fn git_init_or_clone() -> Result<String, String> {
    let cfg = settings::load_settings();
    git_sync::init_or_clone(&cfg.repo_path, &cfg.repo_url, &cfg.git_branch)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_test_remote(remote_url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || git_sync::test_remote(&remote_url))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn git_pull() -> Result<String, String> {
    let cfg = settings::load_settings();
    git_sync::pull(&cfg.repo_path, &cfg.git_branch).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn git_commit_push(message: String, push: bool) -> Result<String, String> {
    let cfg = settings::load_settings();
    git_sync::commit_and_push(&cfg.repo_path, &message, &cfg.git_branch, push)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_restore_plan() -> Result<Vec<RestorePlanItem>, String> {
    let cfg = settings::load_settings();
    let lang = cfg.language.clone();
    let m = manifest::load_manifest(&cfg.repo_path).map_err(|e| e.to_string())?;
    let plan = tauri::async_runtime::spawn_blocking(move || installer::build_restore_plan(&m, &lang))
        .await
        .map_err(|e| e.to_string())?;
    Ok(plan)
}

#[tauri::command]
pub async fn run_restore(app: AppHandle, selected_ids: Vec<String>) -> Result<String, String> {
    let cfg = settings::load_settings();
    let m = manifest::load_manifest(&cfg.repo_path).map_err(|e| e.to_string())?;
    installer::execute_restore(&app, &cfg, &m, selected_ids)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_ai_models(base_url: String, api_key: String) -> Result<Vec<String>, String> {
    let cfg = settings::load_settings();
    let client = resolver::build_http_client(&cfg);
    resolver::ai::fetch_models(&client, &base_url, &api_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    installer::open_in_browser(&url).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_downloads_dir() -> Result<String, String> {
    installer::open_downloads_folder().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reveal_file(path: String) -> Result<(), String> {
    installer::reveal_file_in_explorer(&path).map_err(|e| e.to_string())
}
