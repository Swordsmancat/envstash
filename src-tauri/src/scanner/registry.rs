use crate::models::{Confidence, InstallType, SoftwareItem, SoftwareKind};
use crate::paths::{normalize_path, slugify};
use crate::scanner::portable::ZoneHint;
use std::collections::HashSet;

#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

pub fn scan_installed_software(zone_index: &[ZoneHint]) -> Vec<SoftwareItem> {
    #[cfg(not(windows))]
    {
        let _ = zone_index;
        return Vec::new();
    }

    #[cfg(windows)]
    {
        let mut items = Vec::new();
        let mut seen_names = HashSet::new();

        let targets = [
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                HKEY_CURRENT_USER,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
        ];

        for (root, subkey) in targets {
            let hkey = RegKey::predef(root);
            let Ok(uninstall_key) = hkey.open_subkey(subkey) else {
                continue;
            };

            for name in uninstall_key.enum_keys().filter_map(|k| k.ok()) {
                let Ok(app_key) = uninstall_key.open_subkey(&name) else {
                    continue;
                };

                let system_component: u32 = app_key.get_value("SystemComponent").unwrap_or(0);
                if system_component == 1 {
                    continue;
                }

                let release_type: String = app_key.get_value("ReleaseType").unwrap_or_default();
                if release_type.eq_ignore_ascii_case("Update")
                    || release_type.eq_ignore_ascii_case("Hotfix")
                    || release_type.eq_ignore_ascii_case("Security Update")
                {
                    continue;
                }

                let display_name: String = app_key.get_value("DisplayName").unwrap_or_default();
                let display_name = display_name.trim().to_string();
                if display_name.is_empty() || is_noise_entry(&display_name) {
                    continue;
                }

                let dedup_key = display_name.to_lowercase();
                if !seen_names.insert(dedup_key) {
                    continue;
                }

                let publisher: String = app_key.get_value("Publisher").unwrap_or_default();
                let version: String = app_key.get_value("DisplayVersion").unwrap_or_default();
                let install_loc: String = app_key.get_value("InstallLocation").unwrap_or_default();
                let display_icon: String = app_key.get_value("DisplayIcon").unwrap_or_default();
                let url_info: String = app_key.get_value("URLInfoAbout").unwrap_or_default();
                let help_link: String = app_key.get_value("HelpLink").unwrap_or_default();
                let update_info: String = app_key.get_value("URLUpdateInfo").unwrap_or_default();

                let clean_icon = crate::icons::clean_icon_path(&display_icon);
                let icon_path = if !clean_icon.is_empty() {
                    normalize_path(&clean_icon)
                } else {
                    find_fallback_exe_in_dir(install_loc.trim())
                        .map(|p| normalize_path(&p))
                        .unwrap_or_default()
                };

                let source_url = pick_best_url(&[&url_info, &update_info, &help_link]);
                let mut item = SoftwareItem {
                    id: format!("app-{}", slugify(&display_name)),
                    name: display_name.clone(),
                    kind: SoftwareKind::Installed,
                    publisher: publisher.trim().to_string(),
                    version: version.trim().to_string(),
                    install_location: normalize_path(install_loc.trim()),
                    icon_path,
                    source_url: source_url.clone(),
                    install_type: InstallType::Manual,
                    confidence: Confidence::Unresolved,
                    selected: false,
                    ..Default::default()
                };

                // Match Downloads Zone.Identifier hint if an installer matching this app exists
                if let Some(hint) = match_zone_hint(&display_name, zone_index) {
                    item.zone_host_url = hint.host_url.clone();
                    item.zone_referrer_url = hint.referrer_url.clone();
                    if !hint.host_url.is_empty() && is_direct_download_url(&hint.host_url) {
                        item.download_url = hint.host_url.clone();
                        item.install_type = if hint.host_url.contains("github.com") {
                            InstallType::Github
                        } else {
                            InstallType::DirectUrl
                        };
                        item.confidence = Confidence::ZoneUrl;
                    }
                    if item.source_url.is_empty() && !hint.referrer_url.is_empty() {
                        item.source_url = hint.referrer_url.clone();
                    }
                }

                // Extract github repo if source_url or download_url references github.com
                if let Some(repo) = extract_github_repo(&item.download_url)
                    .or_else(|| extract_github_repo(&item.source_url))
                    .or_else(|| extract_github_repo(&item.zone_referrer_url))
                {
                    item.github_repo = repo;
                    if item.install_type == InstallType::Manual {
                        item.install_type = InstallType::Github;
                    }
                    if item.confidence == Confidence::Unresolved {
                        item.confidence = Confidence::ZoneUrl;
                    }
                }

                items.push(item);
            }
        }

        items
    }
}

fn is_noise_entry(name: &str) -> bool {
    let lower = name.to_lowercase();
    let skip_prefixes = [
        "kb",
        "microsoft visual c++",
        "microsoft .net",
        "windows sdk",
        "windows software development kit",
        "security update",
        "update for",
        "hotfix for",
    ];
    for p in skip_prefixes {
        if lower.starts_with(p) {
            return true;
        }
    }
    lower.contains("redistributable")
        || lower.contains("targeting pack")
        || lower.contains("reference assemblies")
        || lower.contains("runtime - ")
        || lower.contains("language pack")
}

fn pick_best_url(urls: &[&str]) -> String {
    for raw in urls {
        let u = raw.trim();
        if u.starts_with("http://") || u.starts_with("https://") {
            return u.to_string();
        }
    }
    String::new()
}

pub fn match_zone_hint<'a>(app_name: &str, hints: &'a [ZoneHint]) -> Option<&'a ZoneHint> {
    let tokens: Vec<String> = app_name
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 3)
        .filter(|t| !["setup", "installer", "app", "for", "windows", "x64", "x86", "edition"].contains(t))
        .map(|s| s.to_string())
        .collect();
    if tokens.is_empty() {
        return None;
    }

    let first = &tokens[0];
    let mut best: Option<(&ZoneHint, usize)> = None;
    for hint in hints {
        let fname = hint.file_name.to_lowercase();
        if !fname.contains(first.as_str()) {
            continue;
        }
        let score = tokens.iter().filter(|t| fname.contains(t.as_str())).count();
        if best.map(|(_, s)| score > s).unwrap_or(true) {
            best = Some((hint, score));
        }
    }
    best.map(|(h, _)| h)
}

pub fn is_direct_download_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    let base = lower.split('?').next().unwrap_or(&lower);
    base.ends_with(".exe")
        || base.ends_with(".msi")
        || base.ends_with(".zip")
        || base.ends_with(".7z")
        || lower.contains("/releases/download/")
}

pub fn extract_github_repo(url: &str) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    let lower = url.to_lowercase();
    let marker = "github.com/";
    let idx = lower.find(marker)?;
    let rest = &url[idx + marker.len()..];
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let owner = parts.next()?;
    let repo = parts.next()?.trim_end_matches(".git");
    if ["features", "explore", "topics", "orgs", "settings", "login", "about"].contains(&owner.to_lowercase().as_str()) {
        return None;
    }
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some(format!("{}/{}", owner, repo))
}

fn find_fallback_exe_in_dir(dir: &str) -> Option<String> {
    if dir.is_empty() {
        return None;
    }
    let path = std::path::Path::new(dir);
    if !path.is_dir() {
        return None;
    }
    let entries = std::fs::read_dir(path).ok()?;
    for entry in entries.filter_map(|e| e.ok()) {
        let p = entry.path();
        if p.is_file() {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
            if ext == "exe" && !name.contains("unins") && !name.contains("updater") && !name.contains("crash") {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    None
}
