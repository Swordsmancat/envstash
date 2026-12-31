use crate::models::{Confidence, InstallType, SoftwareItem, SoftwareKind};
use crate::paths::{normalize_path, slugify};
use crate::scanner::registry::{extract_github_repo, is_direct_download_url, match_zone_hint};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use walkdir::WalkDir;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Debug, Clone)]
pub struct ZoneHint {
    pub file_name: String,
    pub host_url: String,
    pub referrer_url: String,
}

/// Read Windows NTFS alternate data stream `:Zone.Identifier` for a file.
pub fn read_zone_identifier(path: &Path) -> (String, String) {
    let ads_path = format!("{}:Zone.Identifier", path.to_string_lossy());
    let Ok(content) = fs::read_to_string(&ads_path) else {
        return (String::new(), String::new());
    };
    let mut host_url = String::new();
    let mut referrer_url = String::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("HostUrl=") {
            host_url = val.trim().to_string();
        } else if let Some(val) = trimmed.strip_prefix("ReferrerUrl=") {
            referrer_url = val.trim().to_string();
        }
    }
    (host_url, referrer_url)
}

/// Index installer archives/executables in Downloads folder with their Zone.Identifier URLs.
pub fn build_downloads_zone_index(downloads_dir: &str) -> Vec<ZoneHint> {
    if downloads_dir.trim().is_empty() {
        return Vec::new();
    }
    let root = Path::new(downloads_dir);
    if !root.exists() {
        return Vec::new();
    }
    let mut hints = Vec::new();
    for entry in WalkDir::new(root).max_depth(2).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !["exe", "msi", "zip", "7z"].contains(&ext.as_str()) {
            continue;
        }
        let (host_url, referrer_url) = read_zone_identifier(path);
        if host_url.is_empty() && referrer_url.is_empty() {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        hints.push(ZoneHint {
            file_name,
            host_url,
            referrer_url,
        });
    }
    hints
}

#[derive(Debug, Deserialize)]
struct PeMeta {
    #[serde(rename = "Path")]
    path: String,
    #[serde(rename = "ProductName")]
    product_name: Option<String>,
    #[serde(rename = "CompanyName")]
    company_name: Option<String>,
    #[serde(rename = "FileDescription")]
    file_description: Option<String>,
    #[serde(rename = "FileVersion")]
    file_version: Option<String>,
}

fn batch_read_pe_metadata(paths: &[String]) -> HashMap<String, PeMeta> {
    let mut map = HashMap::new();
    if paths.is_empty() {
        return map;
    }
    #[cfg(not(windows))]
    {
        return map;
    }
    #[cfg(windows)]
    {
        let Ok(payload) = serde_json::to_vec(paths) else {
            return map;
        };
        let script = r#"[Console]::InputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
$raw = [Console]::In.ReadToEnd()
if ([string]::IsNullOrWhiteSpace($raw)) { '[]'; exit 0 }
$paths = $raw | ConvertFrom-Json
if ($paths -is [string]) { $paths = @($paths) }
$res = foreach ($p in $paths) {
  if (Test-Path -LiteralPath $p) {
    $v = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($p)
    [PSCustomObject]@{
      Path = $p
      ProductName = $v.ProductName
      CompanyName = $v.CompanyName
      FileDescription = $v.FileDescription
      FileVersion = $v.FileVersion
    }
  }
}
$res | ConvertTo-Json -Compress"#;
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", script])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        cmd.creation_flags(crate::scanner::CREATE_NO_WINDOW);
        let Ok(mut child) = cmd.spawn() else {
            return map;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(&payload);
        }
        let Ok(output) = child.wait_with_output() else {
            return map;
        };
        if !output.status.success() {
            return map;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let trimmed = stdout.trim();
        if trimmed.is_empty() {
            return map;
        }
        if trimmed.starts_with('[') {
            if let Ok(list) = serde_json::from_str::<Vec<PeMeta>>(trimmed) {
                for m in list {
                    map.insert(m.path.to_lowercase(), m);
                }
            }
        } else if let Ok(single) = serde_json::from_str::<PeMeta>(trimmed) {
            map.insert(single.path.to_lowercase(), single);
        }
        map
    }
}

pub fn scan_portable_dirs(dirs: &[String], zone_index: &[ZoneHint]) -> Vec<SoftwareItem> {
    let mut exe_paths = Vec::new();
    for dir in dirs {
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            continue;
        }
        let root = Path::new(trimmed);
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).max_depth(3).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if ext != "exe" {
                continue;
            }
            let fname = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase();
            if is_helper_exe(&fname) {
                continue;
            }
            exe_paths.push(path.to_string_lossy().to_string());
            if exe_paths.len() >= 150 {
                break;
            }
        }
    }

    let meta_map = batch_read_pe_metadata(&exe_paths);
    let mut items = Vec::new();

    for exe_path_str in exe_paths {
        let path = Path::new(&exe_path_str);
        let exe_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let stem = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("tool")
            .to_string();
        let parent_dir = path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let meta = meta_map.get(&exe_path_str.to_lowercase());
        let display_name = meta
            .and_then(|m| {
                m.product_name
                    .as_deref()
                    .and_then(clean_pe_string)
                    .or_else(|| m.file_description.as_deref().and_then(clean_pe_string))
            })
            .unwrap_or(&stem)
            .trim()
            .to_string();
        let publisher = meta
            .and_then(|m| m.company_name.as_deref())
            .and_then(clean_pe_string)
            .unwrap_or("")
            .trim()
            .to_string();
        let version = meta
            .and_then(|m| m.file_version.as_deref())
            .and_then(clean_pe_string)
            .unwrap_or("")
            .trim()
            .to_string();

        let (mut host_url, mut referrer_url) = read_zone_identifier(path);
        if host_url.is_empty() && referrer_url.is_empty() {
            if let Some(hint) = match_zone_hint(&stem, zone_index)
                .or_else(|| match_zone_hint(&display_name, zone_index))
            {
                host_url = hint.host_url.clone();
                referrer_url = hint.referrer_url.clone();
            }
        }

        let mut item = SoftwareItem {
            id: format!("port-{}", slugify(&format!("{}-{}", display_name, stem))),
            name: display_name,
            kind: SoftwareKind::Portable,
            publisher,
            version,
            exe_name,
            install_location: normalize_path(&exe_path_str),
            icon_path: normalize_path(&exe_path_str),
            target_dir: normalize_path(&parent_dir),
            zone_host_url: host_url.clone(),
            zone_referrer_url: referrer_url.clone(),
            source_url: referrer_url.clone(),
            install_type: InstallType::Manual,
            confidence: Confidence::Unresolved,
            selected: false,
            ..Default::default()
        };

        if !host_url.is_empty() && is_direct_download_url(&host_url) {
            item.download_url = host_url.clone();
            item.install_type = if host_url.contains("github.com") {
                InstallType::Github
            } else {
                InstallType::DirectUrl
            };
            item.confidence = Confidence::ZoneUrl;
        }
        if let Some(repo) = extract_github_repo(&item.download_url)
            .or_else(|| extract_github_repo(&item.source_url))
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

    items
}

fn clean_pe_string(raw: &str) -> Option<&str> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    // Reject strings containing replacement chars or control chars from corrupt PE resources
    if s.chars().any(|c| c == '\u{FFFD}' || (c.is_control() && c != '\t')) {
        return None;
    }
    Some(s)
}

fn is_helper_exe(lower_name: &str) -> bool {
    let skip_contains = [
        "unins",
        "uninstall",
        "crashpad",
        "crashhandler",
        "updater",
        "elevate",
        "notification_helper",
        "chrome_proxy",
        "wow_helper",
        "createdump",
    ];
    skip_contains.iter().any(|k| lower_name.contains(k))
}
