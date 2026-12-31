use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiscoveredDirs {
    pub portable_dirs: Vec<String>,
    pub skill_dirs: Vec<String>,
    pub downloads_dir: String,
}

const KNOWN_PORTABLE_NAMES: &[&str] = &[
    "tools",
    "portable",
    "portableapps",
    "green",
    "soft",
    "software",
    "apps",
    "app",
    "utils",
    "utilities",
    "bin",
    "devtools",
    "dev-tools",
    "cli",
    "tool",
    "mytools",
    "绿色软件",
    "工具",
    "常用工具",
    "软件",
    "便携软件",
    "小工具",
];

const IGNORE_ROOT_DIRS: &[&str] = &[
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "users",
    "recovery",
    "perflogs",
    "$recycle.bin",
    "system volume information",
    "steamlibrary",
    "steam",
    "epic games",
    "xboxgames",
    "wegameapps",
    "games",
    "game",
    "movies",
    "movie",
    "videos",
    "video",
    "music",
    "photos",
    "photo",
    "pictures",
    "backup",
    "backups",
    "temp",
    "tmp",
    "cache",
    "onedrive",
    "node_modules",
    ".git",
    "msocache",
    "windowsapps",
    "deliveryoptimization",
    "config.msi",
];

const KNOWN_SKILL_SUBPATHS: &[&str] = &[
    r".agents\skills",
    r".claude\skills",
    r".codex\skills",
    r".cursor\skills",
    r".windsurf\skills",
    r".codeium\windsurf\skills",
    r".gemini\skills",
    r".gemini\antigravity\skills",
    r".opencode\skills",
    r".config\agents\skills",
    r".config\opencode\skills",
];

pub fn auto_discover_all(existing_portable: &[String], existing_skills: &[String]) -> DiscoveredDirs {
    let downloads_dir = detect_downloads_dir();
    let portable_dirs = discover_portable_dirs(existing_portable);
    let skill_dirs = discover_skill_dirs(existing_skills);
    DiscoveredDirs {
        portable_dirs,
        skill_dirs,
        downloads_dir,
    }
}

pub fn detect_downloads_dir() -> String {
    if let Some(d) = dirs::download_dir() {
        if d.exists() {
            return d.to_string_lossy().to_string();
        }
    }
    if let Ok(up) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(up).join("Downloads");
        if p.exists() {
            return p.to_string_lossy().to_string();
        }
    }
    String::new()
}

pub fn discover_skill_dirs(existing: &[String]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for d in existing {
        let trimmed = d.trim();
        if !trimmed.is_empty() {
            let key = trimmed.trim_end_matches('\\').to_lowercase();
            if seen.insert(key) {
                found.push(trimmed.to_string());
            }
        }
    }

    if let Ok(up) = std::env::var("USERPROFILE") {
        let base = PathBuf::from(up);
        for rel in KNOWN_SKILL_SUBPATHS {
            let candidate = base.join(rel);
            if candidate.is_dir() && has_at_least_one_subdir(&candidate) {
                let s = candidate.to_string_lossy().to_string();
                let key = s.trim_end_matches('\\').to_lowercase();
                if seen.insert(key) {
                    found.push(s);
                }
            }
        }
    }

    found
}

pub fn discover_portable_dirs(existing: &[String]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut push_unique = |p: &Path| {
        if !p.is_dir() {
            return;
        }
        let s = p.to_string_lossy().to_string();
        let key = s.trim_end_matches('\\').to_lowercase();
        if seen.insert(key) {
            found.push(s);
        }
    };

    for d in existing {
        let trimmed = d.trim();
        if !trimmed.is_empty() {
            let p = Path::new(trimmed);
            push_unique(p);
        }
    }

    // 1. Check well-known user profile portable folders
    if let Ok(up) = std::env::var("USERPROFILE") {
        let base = PathBuf::from(up);
        for rel in ["Tools", "Portable", "PortableApps", "bin", r".local\bin", r"scoop\apps", "Apps"] {
            let p = base.join(rel);
            if p.is_dir() && dir_has_exe(&p, 2) {
                push_unique(&p);
            }
        }
    }

    // 2. Scan fixed drives C:\ .. Z:\ for known portable/tool directory names only
    //    (keeps noise like game installs, launchers, or source projects out of the list).
    for letter in b'C'..=b'Z' {
        let drive_str = format!("{}:\\", letter as char);
        let root = Path::new(&drive_str);
        if !root.exists() {
            continue;
        }

        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };

        let mut inspected = 0usize;
        for entry in entries.filter_map(|e| e.ok()) {
            if inspected > 200 {
                break;
            }
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name_lower = entry.file_name().to_string_lossy().to_lowercase();
            if name_lower.starts_with('$')
                || name_lower.starts_with('.')
                || IGNORE_ROOT_DIRS.contains(&name_lower.as_str())
            {
                continue;
            }
            inspected += 1;

            let matches_known_name = KNOWN_PORTABLE_NAMES
                .iter()
                .any(|k| name_lower == *k || name_lower.contains(k));

            if matches_known_name && dir_has_exe(&path, 2) {
                push_unique(&path);
            }
        }
    }

    found
}

fn has_at_least_one_subdir(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(|e| e.ok()).any(|e| {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        p.is_dir() && !name.starts_with('.')
    })
}

fn dir_has_exe(dir: &Path, max_depth: usize) -> bool {
    for entry in WalkDir::new(dir)
        .max_depth(max_depth)
        .into_iter()
        .filter_map(|e| e.ok())
        .take(250)
    {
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
        if !fname.contains("unins") && !fname.contains("crash") && !fname.contains("updater") {
            return true;
        }
    }
    false
}
