use crate::models::{
    Confidence, InstallType, LocalSettings, Manifest, RestorePlanItem, RestoreProgressEvent,
    SkillSourceType,
};
use crate::paths::{copy_path_filtered, expand_path, sha256_file};
use crate::resolver::{build_http_client, github};
use crate::scanner::{detect_tools, registry, vscode};
use crate::settings::backup_root_dir;
use anyhow::{bail, Result};
use futures_util::StreamExt;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub fn build_restore_plan(manifest: &Manifest, lang: &str) -> Vec<RestorePlanItem> {
    let mut plan = Vec::new();
    let tools = detect_tools();
    let is_en = crate::i18n::is_en(lang);

    let installed_apps = registry::scan_installed_software(&[]);
    let installed_names: HashSet<String> = installed_apps
        .iter()
        .map(|a| a.name.to_lowercase())
        .collect();

    for sw in &manifest.software {
        if !sw.selected {
            continue;
        }
        let exists_installed = installed_names.contains(&sw.name.to_lowercase());
        let exists_portable = !sw.target_dir.is_empty()
            && !sw.exe_name.is_empty()
            && expand_path(&sw.target_dir).join(&sw.exe_name).exists();

        if exists_installed || exists_portable {
            plan.push(RestorePlanItem {
                id: sw.id.clone(),
                name: sw.name.clone(),
                category: "software".to_string(),
                action: "skip".to_string(),
                detail: if is_en { "Already detected locally" } else { "本机已检测到" }.to_string(),
                url: if !sw.download_url.is_empty() { sw.download_url.clone() } else { sw.source_url.clone() },
                current_state: if is_en { "Exists" } else { "已存在" }.to_string(),
                warning: None,
                selected: false,
            });
            continue;
        }

        let item_url = if !sw.download_url.is_empty() {
            sw.download_url.clone()
        } else if !sw.github_repo.is_empty() {
            format!("https://github.com/{}/releases/latest", sw.github_repo)
        } else {
            sw.source_url.clone()
        };

        let (action, detail) = match sw.install_type {
            InstallType::Winget if !sw.winget_id.is_empty() && tools.winget => {
                ("install".to_string(), format!("winget install {}", sw.winget_id))
            }
            InstallType::Scoop if !sw.scoop_id.is_empty() && tools.scoop => {
                ("install".to_string(), format!("scoop install {}", sw.scoop_id))
            }
            InstallType::Github if !sw.github_repo.is_empty() || !sw.download_url.is_empty() => (
                "download".to_string(),
                if !sw.download_url.is_empty() {
                    sw.download_url.clone()
                } else {
                    format!("GitHub Latest: {}", sw.github_repo)
                },
            ),
            InstallType::DirectUrl if !sw.download_url.is_empty() => {
                ("download".to_string(), sw.download_url.clone())
            }
            _ => (
                "manual".to_string(),
                if !sw.source_url.is_empty() {
                    format!("{}{}", if is_en { "Open manually: " } else { "手动打开: " }, sw.source_url)
                } else {
                    if is_en { "Manual download required" } else { "需手动下载安装" }.to_string()
                },
            ),
        };

        let warning = if action == "download" && sw.confidence == Confidence::AiSuggested {
            Some(
                if is_en {
                    "URL suggested by AI — verify the domain before running the installer."
                } else {
                    "此下载链接由 AI 推荐，运行安装包前请先核对域名可信度。"
                }
                .to_string(),
            )
        } else if action == "download" && sw.url_verified == Some(false) {
            Some(
                if is_en {
                    "Last reachability check failed — download may fail."
                } else {
                    "上次链接可达性校验失败，下载可能出错。"
                }
                .to_string(),
            )
        } else {
            None
        };

        let selected = action != "manual" && sw.confidence != Confidence::AiSuggested;
        plan.push(RestorePlanItem {
            id: sw.id.clone(),
            name: sw.name.clone(),
            category: "software".to_string(),
            action,
            detail,
            url: item_url,
            current_state: if is_en { "Not installed" } else { "未安装" }.to_string(),
            warning,
            selected,
        });
    }

    // Skills
    for sk in &manifest.skills {
        if !sk.selected {
            continue;
        }
        let target = expand_path(&sk.path);
        let exists = target.exists();
        let (action, detail) = match sk.source_type {
            SkillSourceType::Git => (
                if exists { "skip" } else { "clone_skill" }.to_string(),
                format!("git clone {}", sk.git_url),
            ),
            SkillSourceType::Bundle => (
                "restore_config".to_string(),
                format!("{}{}", if is_en { "Restore from bundle to " } else { "从同步包还原到 " }, sk.path),
            ),
        };
        plan.push(RestorePlanItem {
            id: sk.id.clone(),
            name: format!("Skill: {}", sk.name),
            category: "skill".to_string(),
            action,
            detail,
            url: sk.git_url.clone(),
            current_state: if exists {
                if is_en { "Exists" } else { "已存在" }
            } else if is_en {
                "Missing"
            } else {
                "缺失"
            }
            .to_string(),
            warning: None,
            selected: !exists,
        });
    }

    // VS Code extensions
    let local_exts: HashSet<String> = if tools.code {
        vscode::list_vscode_extensions()
            .into_iter()
            .map(|e| e.to_lowercase())
            .collect()
    } else {
        HashSet::new()
    };

    for ext in &manifest.vscode_extensions {
        let installed = local_exts.contains(&ext.to_lowercase());
        plan.push(RestorePlanItem {
            id: format!("ext-{}", ext),
            name: format!("VS Code: {}", ext),
            category: "vscode_ext".to_string(),
            action: if installed {
                "skip".to_string()
            } else if tools.code {
                "install".to_string()
            } else {
                "manual".to_string()
            },
            detail: if tools.code {
                format!("code --install-extension {}", ext)
            } else {
                if is_en { "code CLI not found" } else { "未检测到 code CLI" }.to_string()
            },
            url: format!("https://marketplace.visualstudio.com/items?itemName={}", ext),
            current_state: if installed {
                if is_en { "Installed" } else { "已安装" }
            } else if is_en {
                "Not installed"
            } else {
                "未安装"
            }
            .to_string(),
            warning: None,
            selected: !installed && tools.code,
        });
    }

    // Configs
    for cfg in &manifest.configs {
        if !cfg.selected {
            continue;
        }
        let target = expand_path(&cfg.target_path);
        let exists = target.exists();
        plan.push(RestorePlanItem {
            id: cfg.id.clone(),
            name: cfg.label.clone(),
            category: "config".to_string(),
            action: "restore_config".to_string(),
            detail: if exists {
                format!("{}{}", if is_en { "Backup & overwrite " } else { "先备份再覆盖 " }, cfg.target_path)
            } else {
                format!("{}{}", if is_en { "Restore to " } else { "还原到 " }, cfg.target_path)
            },
            url: String::new(),
            current_state: if exists {
                if is_en { "Exists (backup)" } else { "已存在(将备份)" }
            } else if is_en {
                "Missing"
            } else {
                "缺失"
            }
            .to_string(),
            warning: None,
            selected: true,
        });
    }

    plan
}

fn apply_github_mirror(url: &str, mirror: &str) -> String {
    let m = mirror.trim();
    if m.is_empty() || !url.starts_with("https://github.com/") {
        return url.to_string();
    }
    let prefix = if m.ends_with('/') {
        m.to_string()
    } else {
        format!("{}/", m)
    };
    format!("{}{}", prefix, url)
}

fn emit_progress(app: &AppHandle, evt: RestoreProgressEvent) {
    let _ = app.emit("restore-progress", evt);
}

pub async fn execute_restore(
    app: &AppHandle,
    settings: &LocalSettings,
    manifest: &Manifest,
    selected_ids: Vec<String>,
) -> Result<String> {
    let selected_set: HashSet<String> = selected_ids.into_iter().collect();
    let client = build_http_client(settings);
    let repo_root = Path::new(&settings.repo_path);
    let download_dir = backup_root_dir().join("downloads");
    fs::create_dir_all(&download_dir)?;
    let backup_dir = backup_root_dir().join(chrono::Local::now().format("%Y%m%d_%H%M%S").to_string());
    let tools = detect_tools();

    let mut success_count = 0usize;
    let mut fail_count = 0usize;

    // 1. Software
    for sw in &manifest.software {
        if !selected_set.contains(&sw.id) {
            continue;
        }
        emit_progress(
            app,
            RestoreProgressEvent {
                id: sw.id.clone(),
                name: sw.name.clone(),
                stage: "starting".to_string(),
                percent: 5,
                message: "开始处理...".to_string(),
                file_path: None,
                done: false,
                error: None,
            },
        );

        let mut downloaded_file_path: Option<String> = None;
        let result = match sw.install_type {
            InstallType::Winget if !sw.winget_id.is_empty() && tools.winget => {
                run_shell_install("winget", &["install", "--id", &sw.winget_id, "-e", "--accept-package-agreements", "--accept-source-agreements"])
            }
            InstallType::Scoop if !sw.scoop_id.is_empty() && tools.scoop => {
                run_shell_install("scoop", &["install", &sw.scoop_id])
            }
            InstallType::Github | InstallType::DirectUrl => {
                let mut url = sw.download_url.clone();
                if url.is_empty() && !sw.github_repo.is_empty() {
                    if let Ok(Some(asset)) = github::fetch_latest_windows_asset(&client, &sw.github_repo, &settings.github_token).await {
                        url = asset.download_url;
                    }
                }
                if url.is_empty() {
                    Err(anyhow::anyhow!("缺少可用下载链接"))
                } else {
                    let final_url = apply_github_mirror(&url, &settings.github_mirror);
                    match download_file_with_progress(app, &client, &sw.id, &sw.name, &final_url, &download_dir).await {
                        Ok(file_path) => {
                            downloaded_file_path = Some(file_path.to_string_lossy().to_string());
                            let ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                            if ext == "zip" && !sw.target_dir.is_empty() {
                                let target = expand_path(&sw.target_dir);
                                extract_zip(&file_path, &target)?;
                                Ok(format!("已解压到 {}", target.display()))
                            } else if ext == "exe" || ext == "msi" {
                                launch_installer(&file_path)?;
                                Ok(format!("已启动安装程序: {}", file_path.display()))
                            } else {
                                Ok(format!("已下载到 {}", file_path.display()))
                            }
                        }
                        Err(e) => Err(e),
                    }
                }
            }
            _ => {
                if !sw.source_url.is_empty() {
                    let _ = open_in_browser(&sw.source_url);
                    Ok(format!("已打开官网: {}", sw.source_url))
                } else {
                    Err(anyhow::anyhow!("未配置安装源"))
                }
            }
        };

        match result {
            Ok(msg) => {
                success_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: sw.id.clone(),
                        name: sw.name.clone(),
                        stage: "done".to_string(),
                        percent: 100,
                        message: msg,
                        file_path: downloaded_file_path,
                        done: true,
                        error: None,
                    },
                );
            }
            Err(e) => {
                fail_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: sw.id.clone(),
                        name: sw.name.clone(),
                        stage: "error".to_string(),
                        percent: 100,
                        message: e.to_string(),
                        file_path: downloaded_file_path,
                        done: true,
                        error: Some(e.to_string()),
                    },
                );
            }
        }
    }

    // 2. Skills
    for sk in &manifest.skills {
        if !selected_set.contains(&sk.id) {
            continue;
        }
        let target = expand_path(&sk.path);
        let res = match sk.source_type {
            SkillSourceType::Git => {
                if target.exists() {
                    Ok("目录已存在，已跳过".to_string())
                } else {
                    if let Some(parent) = target.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    run_shell_install("git", &["clone", &sk.git_url, &target.to_string_lossy()])
                }
            }
            SkillSourceType::Bundle => {
                let src = repo_root.join(&sk.bundle_path);
                if !src.exists() {
                    Err(anyhow::anyhow!("同步包中找不到 {}", sk.bundle_path))
                } else {
                    if target.exists() {
                        let bk = backup_dir.join("skills").join(&sk.name);
                        let _ = copy_path_filtered(&target, &bk, &[]);
                    }
                    copy_path_filtered(&src, &target, &[])?;
                    Ok(format!("已还原到 {}", target.display()))
                }
            }
        };
        match res {
            Ok(msg) => {
                success_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: sk.id.clone(),
                        name: sk.name.clone(),
                        stage: "done".to_string(),
                        percent: 100,
                        message: msg,
                        file_path: None,
                        done: true,
                        error: None,
                    },
                );
            }
            Err(e) => {
                fail_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: sk.id.clone(),
                        name: sk.name.clone(),
                        stage: "error".to_string(),
                        percent: 100,
                        message: e.to_string(),
                        file_path: None,
                        done: true,
                        error: Some(e.to_string()),
                    },
                );
            }
        }
    }

    // 3. VS Code extensions
    for ext in &manifest.vscode_extensions {
        let id = format!("ext-{}", ext);
        if !selected_set.contains(&id) {
            continue;
        }
        let res = run_shell_install("code", &["--install-extension", ext]);
        match res {
            Ok(msg) => {
                success_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id,
                        name: ext.clone(),
                        stage: "done".to_string(),
                        percent: 100,
                        message: msg,
                        file_path: None,
                        done: true,
                        error: None,
                    },
                );
            }
            Err(e) => {
                fail_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id,
                        name: ext.clone(),
                        stage: "error".to_string(),
                        percent: 100,
                        message: e.to_string(),
                        file_path: None,
                        done: true,
                        error: Some(e.to_string()),
                    },
                );
            }
        }
    }

    // 4. Configs
    for cfg in &manifest.configs {
        if !selected_set.contains(&cfg.id) {
            continue;
        }
        let src = repo_root.join(&cfg.bundle_path);
        let target = expand_path(&cfg.target_path);
        let res = (|| -> Result<String> {
            if !src.exists() {
                bail!("同步包中找不到 {}", cfg.bundle_path);
            }
            if target.exists() && target.is_file() && src.is_file() {
                if sha256_file(&target) == sha256_file(&src) {
                    return Ok("内容完全一致，无需覆盖".to_string());
                }
            }
            if target.exists() {
                let bk = backup_dir.join("configs").join(&cfg.id);
                copy_path_filtered(&target, &bk, &[])?;
            }
            copy_path_filtered(&src, &target, &[])?;
            Ok(format!("已还原到 {}（旧文件已备份）", target.display()))
        })();

        match res {
            Ok(msg) => {
                success_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: cfg.id.clone(),
                        name: cfg.label.clone(),
                        stage: "done".to_string(),
                        percent: 100,
                        message: msg,
                        file_path: None,
                        done: true,
                        error: None,
                    },
                );
            }
            Err(e) => {
                fail_count += 1;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: cfg.id.clone(),
                        name: cfg.label.clone(),
                        stage: "error".to_string(),
                        percent: 100,
                        message: e.to_string(),
                        file_path: None,
                        done: true,
                        error: Some(e.to_string()),
                    },
                );
            }
        }
    }

    Ok(format!("执行完成：成功 {} 项，失败 {} 项", success_count, fail_count))
}

async fn download_file_with_progress(
    app: &AppHandle,
    client: &reqwest::Client,
    id: &str,
    name: &str,
    url: &str,
    download_dir: &Path,
) -> Result<PathBuf> {
    let resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        bail!("下载失败 HTTP {}", resp.status());
    }
    let total = resp.content_length().unwrap_or(0);
    let file_name = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty() && n.len() < 120)
        .unwrap_or("installer.bin")
        .to_string();
    let dest = download_dir.join(file_name);
    let mut file = File::create(&dest)?;
    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 0;

    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        file.write_all(&bytes)?;
        downloaded += bytes.len() as u64;
        if total > 0 {
            let pct = ((downloaded as f64 / total as f64) * 90.0).min(90.0) as u8;
            if pct >= last_pct + 5 || pct == 90 {
                last_pct = pct;
                emit_progress(
                    app,
                    RestoreProgressEvent {
                        id: id.to_string(),
                        name: name.to_string(),
                        stage: "downloading".to_string(),
                        percent: pct,
                        message: format!("下载中 {}%", pct),
                        file_path: Some(dest.to_string_lossy().to_string()),
                        done: false,
                        error: None,
                    },
                );
            }
        }
    }
    Ok(dest)
}

fn extract_zip(zip_path: &Path, target_dir: &Path) -> Result<()> {
    fs::create_dir_all(target_dir)?;
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = target_dir.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out)?;
        }
    }
    Ok(())
}

fn run_shell_install(program: &str, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(crate::scanner::CREATE_NO_WINDOW);
    let output = cmd.output()?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        bail!(
            "{} 退出异常: {}",
            program,
            if !err.trim().is_empty() {
                err.trim()
            } else {
                out.trim()
            }
        );
    }
    Ok(format!("{} 执行成功", program))
}

fn launch_installer(path: &Path) -> Result<()> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "msi" {
        Command::new("msiexec").arg("/i").arg(path).spawn()?;
    } else {
        Command::new(path).spawn()?;
    }
    Ok(())
}

pub fn open_in_browser(url: &str) -> Result<()> {
    #[cfg(windows)]
    {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()?;
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
    Ok(())
}

pub fn open_downloads_folder() -> Result<String> {
    let dir = backup_root_dir().join("downloads");
    fs::create_dir_all(&dir)?;
    #[cfg(windows)]
    {
        Command::new("explorer").arg(&dir).spawn()?;
    }
    Ok(dir.to_string_lossy().to_string())
}

pub fn reveal_file_in_explorer(path: &str) -> Result<()> {
    #[cfg(windows)]
    {
        let p = Path::new(path);
        if p.exists() {
            Command::new("explorer")
                .args(["/select,", &p.to_string_lossy()])
                .spawn()?;
        }
    }
    Ok(())
}
