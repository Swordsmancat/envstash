pub mod discover;
pub mod portable;
pub mod registry;
pub mod skills;
pub mod terminal;
pub mod vscode;

use crate::manifest::merge_software;
use crate::models::{LocalSettings, Manifest, ScanResult, ToolsAvailable};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn detect_tools() -> ToolsAvailable {
    let git_ver = run_version("git", &["--version"]);
    let winget_ver = run_version("winget", &["--version"]);
    let scoop_ver = run_version("scoop", &["--version"]);
    let code_ver = run_version("code", &["--version"]);
    ToolsAvailable {
        git: git_ver.is_some(),
        winget: winget_ver.is_some(),
        scoop: scoop_ver.is_some(),
        code: code_ver.is_some(),
        git_version: git_ver.unwrap_or_default(),
        winget_version: winget_ver.unwrap_or_default(),
    }
}

fn run_version(program: &str, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().next().map(|l| l.trim().to_string())
}

pub fn run_full_scan(settings: &LocalSettings, existing: Option<&Manifest>) -> ScanResult {
    let mut warnings = Vec::new();
    let tools = detect_tools();
    if !tools.winget {
        warnings.push(
            crate::i18n::tr(
                &settings.language,
                "未检测到 winget：软件解析将自动降级为本地线索、GitHub API 和 AI 兜底。",
                "winget was not detected: resolution will fall back to local traces, GitHub API, and AI.",
            )
            .to_string(),
        );
    }

    // Auto-discover portable & skill directories without requiring manual setup
    let discovered = discover::auto_discover_all(&settings.portable_dirs, &settings.skill_dirs);
    let downloads_dir = if !settings.downloads_dir.trim().is_empty() {
        settings.downloads_dir.clone()
    } else {
        discovered.downloads_dir.clone()
    };

    let zone_index = portable::build_downloads_zone_index(&downloads_dir);

    let mut software = registry::scan_installed_software(&zone_index);
    let installed_locs: std::collections::HashSet<String> = software
        .iter()
        .filter(|s| !s.install_location.is_empty())
        .map(|s| s.install_location.trim_end_matches('\\').to_lowercase())
        .collect();

    let mut portable_items = portable::scan_portable_dirs(&discovered.portable_dirs, &zone_index);
    // Avoid showing registry-installed apps again as portable
    portable_items.retain(|p| {
        let exe_norm = p.install_location.to_lowercase();
        !installed_locs
            .iter()
            .any(|loc| loc.len() > 6 && exe_norm.starts_with(loc))
    });
    software.extend(portable_items);

    // Deduplicate by id
    let mut seen = std::collections::HashSet::new();
    software.retain(|item| seen.insert(item.id.clone()));

    if let Some(prev) = existing {
        software = merge_software(software, &prev.software);
    }

    software.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let mut skill_items = skills::scan_skill_dirs(&discovered.skill_dirs);
    if let Some(prev) = existing {
        let prev_map: std::collections::HashMap<_, _> =
            prev.skills.iter().map(|s| (s.id.as_str(), s)).collect();
        for s in &mut skill_items {
            if let Some(p) = prev_map.get(s.id.as_str()) {
                s.selected = p.selected;
            }
        }
    }

    let (vscode_extensions, mut configs) = vscode::scan_vscode(tools.code);
    configs.extend(terminal::scan_terminal_configs());

    if let Some(prev) = existing {
        let prev_cfg: std::collections::HashMap<_, _> =
            prev.configs.iter().map(|c| (c.id.as_str(), c)).collect();
        for c in &mut configs {
            if let Some(p) = prev_cfg.get(c.id.as_str()) {
                c.selected = p.selected;
            }
        }
    }

    ScanResult {
        software,
        skills: skill_items,
        vscode_extensions,
        configs,
        tools_available: tools,
        discovered_portable_dirs: discovered.portable_dirs,
        discovered_skill_dirs: discovered.skill_dirs,
        warnings,
    }
}
