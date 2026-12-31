use crate::models::{ConfigCategory, ConfigItem};
use crate::paths::{dir_stats, normalize_path};
use std::fs;
use std::path::PathBuf;

pub fn scan_terminal_configs() -> Vec<ConfigItem> {
    let mut configs = Vec::new();
    let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
    let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_default();

    // 1. Windows Terminal settings.json (Stable & Preview)
    if !local_appdata.is_empty() {
        let packages_dir = PathBuf::from(&local_appdata).join("Packages");
        if let Ok(entries) = fs::read_dir(&packages_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("Microsoft.WindowsTerminal") {
                    let wt_settings = entry.path().join("LocalState").join("settings.json");
                    if wt_settings.exists() {
                        let (_, size_bytes) = dir_stats(&wt_settings);
                        let norm = normalize_path(&wt_settings.to_string_lossy());
                        let is_preview = name.contains("Preview");
                        configs.push(ConfigItem {
                            id: if is_preview {
                                "wt-preview-settings".to_string()
                            } else {
                                "wt-settings".to_string()
                            },
                            category: ConfigCategory::Terminal,
                            label: if is_preview {
                                "Windows Terminal Preview 配置".to_string()
                            } else {
                                "Windows Terminal 配置".to_string()
                            },
                            source_path: norm.clone(),
                            target_path: norm,
                            bundle_path: if is_preview {
                                "bundle/terminal/wt-preview-settings.json".to_string()
                            } else {
                                "bundle/terminal/wt-settings.json".to_string()
                            },
                            is_dir: false,
                            size_bytes,
                            selected: true,
                        });
                    }
                }
            }
        }
    }

    // 2. PowerShell profiles, editor/terminal configs, developer dotfiles
    if !user_profile.is_empty() {
        let up = PathBuf::from(&user_profile);
        let static_files = [
            (
                "pwsh7-profile",
                "PowerShell 7 $PROFILE",
                up.join("Documents")
                    .join("PowerShell")
                    .join("Microsoft.PowerShell_profile.ps1"),
                "bundle/terminal/pwsh7_profile.ps1",
                true,
            ),
            (
                "winps-profile",
                "Windows PowerShell $PROFILE",
                up.join("Documents")
                    .join("WindowsPowerShell")
                    .join("Microsoft.PowerShell_profile.ps1"),
                "bundle/terminal/winps_profile.ps1",
                true,
            ),
            (
                "starship-toml",
                "Starship (starship.toml)",
                up.join(".config").join("starship.toml"),
                "bundle/terminal/starship.toml",
                true,
            ),
            (
                "wezterm-lua",
                "WezTerm (.wezterm.lua)",
                up.join(".wezterm.lua"),
                "bundle/terminal/.wezterm.lua",
                true,
            ),
            (
                "alacritty-toml",
                "Alacritty (alacritty.toml)",
                up.join(".config").join("alacritty").join("alacritty.toml"),
                "bundle/terminal/alacritty.toml",
                true,
            ),
            (
                "gitconfig",
                "Git (.gitconfig)",
                up.join(".gitconfig"),
                "bundle/terminal/.gitconfig",
                true,
            ),
            (
                "wslconfig",
                "WSL (.wslconfig)",
                up.join(".wslconfig"),
                "bundle/terminal/.wslconfig",
                true,
            ),
            (
                "vimrc",
                "Vim (.vimrc)",
                up.join(".vimrc"),
                "bundle/terminal/.vimrc",
                true,
            ),
            (
                "cargo-config",
                "Cargo (.cargo/config.toml)",
                up.join(".cargo").join("config.toml"),
                "bundle/terminal/cargo-config.toml",
                true,
            ),
            (
                "ssh-config",
                "SSH Config (.ssh/config)",
                up.join(".ssh").join("config"),
                "bundle/terminal/ssh-config",
                false,
            ),
            (
                "condarc",
                "Conda (.condarc)",
                up.join(".condarc"),
                "bundle/terminal/.condarc",
                true,
            ),
            (
                "npmrc",
                "npm (.npmrc)",
                up.join(".npmrc"),
                "bundle/terminal/.npmrc",
                false,
            ),
        ];

        for (id, label, path, bundle_rel, default_sel) in static_files {
            if path.exists() {
                let (_, size_bytes) = dir_stats(&path);
                let norm = normalize_path(&path.to_string_lossy());
                configs.push(ConfigItem {
                    id: id.to_string(),
                    category: ConfigCategory::Terminal,
                    label: label.to_string(),
                    source_path: norm.clone(),
                    target_path: norm,
                    bundle_path: bundle_rel.to_string(),
                    is_dir: false,
                    size_bytes,
                    selected: default_sel,
                });
            }
        }
    }

    // 3. Cursor & Windsurf user settings (if installed)
    if let Ok(appdata) = std::env::var("APPDATA") {
        let ad = PathBuf::from(&appdata);
        let editors = [
            ("cursor", "Cursor", ad.join("Cursor").join("User")),
            ("windsurf", "Windsurf", ad.join("Windsurf").join("User")),
        ];
        for (prefix, label, user_dir) in editors {
            for (rel, is_dir) in [("settings.json", false), ("keybindings.json", false), ("snippets", true)] {
                let p = user_dir.join(rel);
                if p.exists() {
                    let (_, size_bytes) = dir_stats(&p);
                    let norm = normalize_path(&p.to_string_lossy());
                    configs.push(ConfigItem {
                        id: format!("{}-{}", prefix, rel.replace('.', "-")),
                        category: ConfigCategory::Vscode,
                        label: format!("{} {}", label, rel),
                        source_path: norm.clone(),
                        target_path: norm,
                        bundle_path: format!("bundle/{}/{}", prefix, rel),
                        is_dir,
                        size_bytes,
                        selected: true,
                    });
                }
            }
        }
    }

    configs
}
