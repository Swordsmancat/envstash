use crate::models::{ConfigCategory, ConfigItem};
use crate::paths::{dir_stats, normalize_path};
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub fn scan_vscode(has_code_cli: bool) -> (Vec<String>, Vec<ConfigItem>) {
    let extensions = if has_code_cli {
        list_vscode_extensions()
    } else {
        Vec::new()
    };

    let mut configs = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        let user_dir = PathBuf::from(&appdata).join("Code").join("User");
        let candidates = [
            ("vscode-settings", "VS Code settings.json", "settings.json", false),
            ("vscode-keybindings", "VS Code keybindings.json", "keybindings.json", false),
            ("vscode-snippets", "VS Code snippets 目录", "snippets", true),
        ];
        for (id, label, rel, is_dir) in candidates {
            let p = user_dir.join(rel);
            if p.exists() {
                let (_, size_bytes) = dir_stats(&p);
                let norm = normalize_path(&p.to_string_lossy());
                configs.push(ConfigItem {
                    id: id.to_string(),
                    category: ConfigCategory::Vscode,
                    label: label.to_string(),
                    source_path: norm.clone(),
                    target_path: norm,
                    bundle_path: format!("bundle/vscode/{}", rel),
                    is_dir,
                    size_bytes,
                    selected: true,
                });
            }
        }
    }

    (extensions, configs)
}

pub fn list_vscode_extensions() -> Vec<String> {
    let mut cmd = Command::new("code");
    cmd.arg("--list-extensions");
    #[cfg(windows)]
    cmd.creation_flags(crate::scanner::CREATE_NO_WINDOW);
    let Ok(output) = cmd.output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}
