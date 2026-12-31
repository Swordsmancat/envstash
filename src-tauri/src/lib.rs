mod commands;
mod git_sync;
mod i18n;
mod icons;
mod installer;
mod manifest;
mod models;
mod paths;
mod resolver;
mod scanner;
mod secrets;
mod settings;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::load_draft,
            commands::save_draft,
            commands::clear_draft,
            commands::detect_tools,
            commands::auto_discover_dirs,
            commands::scan_environment,
            commands::get_app_icons,
            commands::resolve_software_item,
            commands::verify_url,
            commands::scan_secrets,
            commands::preview_manifest,
            commands::export_to_repo,
            commands::load_repo_manifest,
            commands::git_status,
            commands::git_init_or_clone,
            commands::git_test_remote,
            commands::git_pull,
            commands::git_commit_push,
            commands::get_restore_plan,
            commands::run_restore,
            commands::fetch_ai_models,
            commands::open_url,
            commands::open_downloads_dir,
            commands::reveal_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Confidence, InstallType, SoftwareItem, SoftwareKind};
    use crate::scanner::portable::ZoneHint;
    use crate::scanner::registry::{extract_github_repo, is_direct_download_url, match_zone_hint};

    #[test]
    fn test_extract_github_repo() {
        assert_eq!(
            extract_github_repo("https://github.com/tauri-apps/tauri/releases/download/v2.0/app.exe"),
            Some("tauri-apps/tauri".to_string())
        );
        assert_eq!(
            extract_github_repo("https://github.com/owner/repo.git"),
            Some("owner/repo".to_string())
        );
        assert_eq!(extract_github_repo("https://github.com/features/actions"), None);
    }

    #[test]
    fn test_direct_download_and_zone_match() {
        assert!(is_direct_download_url("https://example.com/MyTool-Setup-x64.exe?v=1"));
        assert!(!is_direct_download_url("https://example.com/download"));

        let hints = vec![ZoneHint {
            file_name: "Clash.Verge_1.7.7_x64-setup.exe".to_string(),
            host_url: "https://github.com/clash-verge-rev/clash-verge-rev/releases/download/v1.7.7/Clash.Verge_1.7.7_x64-setup.exe".to_string(),
            referrer_url: "https://github.com/clash-verge-rev/clash-verge-rev/releases".to_string(),
        }];
        let matched = match_zone_hint("Clash Verge", &hints);
        assert!(matched.is_some());
    }

    #[test]
    fn test_normalize_and_expand_userprofile() {
        if let Ok(up) = std::env::var("USERPROFILE") {
            let sample = format!("{}\\.agents\\skills\\demo", up.trim_end_matches('\\'));
            let norm = paths::normalize_path(&sample);
            assert_eq!(norm, "%USERPROFILE%\\.agents\\skills\\demo");
            let expanded = paths::expand_path(&norm);
            assert_eq!(expanded.to_string_lossy().to_lowercase(), sample.to_lowercase());
        }
    }

    #[test]
    fn test_merge_software_preserves_curated_fields() {
        let existing = vec![SoftwareItem {
            id: "app-demo".to_string(),
            name: "DemoTool".to_string(),
            kind: SoftwareKind::Installed,
            install_type: InstallType::Github,
            github_repo: "org/demo".to_string(),
            download_url: "https://github.com/org/demo/releases/download/v1/demo.exe".to_string(),
            confidence: Confidence::GithubApi,
            selected: true,
            notes: "work essential".to_string(),
            ..Default::default()
        }];
        let scanned = vec![SoftwareItem {
            id: "app-demo".to_string(),
            name: "DemoTool".to_string(),
            version: "2.0.0".to_string(),
            install_type: InstallType::Manual,
            confidence: Confidence::Unresolved,
            selected: false,
            ..Default::default()
        }];
        let merged = manifest::merge_software(scanned, &existing);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].version, "2.0.0");
        assert_eq!(merged[0].github_repo, "org/demo");
        assert_eq!(merged[0].confidence, Confidence::GithubApi);
        assert!(merged[0].selected);
        assert_eq!(merged[0].notes, "work essential");
    }

    #[test]
    fn test_clean_icon_path() {
        assert_eq!(
            icons::clean_icon_path(r#""C:\Program Files\7-Zip\7zFM.exe",0"#),
            r"C:\Program Files\7-Zip\7zFM.exe"
        );
        assert_eq!(
            icons::clean_icon_path(r"C:\App\tool.ico,-101"),
            r"C:\App\tool.ico"
        );
        assert_eq!(
            icons::clean_icon_path(r"C:\App\tool.exe"),
            r"C:\App\tool.exe"
        );
    }

    #[test]
    fn test_parse_app_update_yml() {
        let yml = "owner: clash-verge-rev\nrepo: clash-verge-rev\nprovider: github\n";
        let hint = resolver::updater::parse_app_update_yml(yml, "test.yml").unwrap();
        assert_eq!(hint.github_repo, "clash-verge-rev/clash-verge-rev");
    }

    #[test]
    fn test_scoop_slug_candidates() {
        let slugs = resolver::scoop::build_slug_candidates("7-Zip 26.00 (x64)", "");
        assert!(slugs.contains(&"7zip".to_string()));
        assert!(slugs.contains(&"7-zip".to_string()));

        let slugs2 = resolver::scoop::build_slug_candidates("LocalSend", "localsend_app.exe");
        assert!(slugs2.contains(&"localsend".to_string()));

        assert_eq!(
            resolver::scoop::clean_app_name("AI Novel Writing Assistant v2 0.3.15"),
            "AI Novel Writing Assistant"
        );
        assert_eq!(
            resolver::github::normalize_repo_key("AI-Novel-Writing-Assistant"),
            resolver::github::normalize_repo_key("AI Novel Writing Assistant")
        );
    }

    #[test]
    fn test_secret_scanner_detects_key() {
        let tmp = std::env::temp_dir().join("envstash_secret_test");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let env_file = tmp.join(".env");
        let fake_key = format!("sk-{}", "a".repeat(28));
        std::fs::write(&env_file, format!("OPENAI_API_KEY={}\n", fake_key)).unwrap();

        let configs = vec![models::ConfigItem {
            id: "cfg-test".to_string(),
            label: "test cfg".to_string(),
            source_path: env_file.to_string_lossy().to_string(),
            selected: true,
            ..Default::default()
        }];
        let findings = secrets::scan_for_secrets(&[], &configs);
        assert!(findings.iter().any(|f| f.rule == "高危敏感文件名"));
        assert!(findings.iter().any(|f| f.rule == "OpenAI / LLM API Key"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_real_env_scan_runs_cleanly() {
        let cfg = models::LocalSettings::default();
        let res = scanner::run_full_scan(&cfg, None);
        let with_icons: Vec<String> = res
            .software
            .iter()
            .filter(|s| !s.icon_path.is_empty())
            .take(5)
            .map(|s| s.icon_path.clone())
            .collect();
        let extracted = icons::extract_icons_batch(with_icons.clone());
        println!(
            "Scan OK: {} software ({} sample icons extracted/{} queried), {} skills, {} configs, {} vscode exts\nDiscovered portable dirs: {:?}\nDiscovered skill dirs: {:?}",
            res.software.len(),
            extracted.len(),
            with_icons.len(),
            res.skills.len(),
            res.configs.len(),
            res.vscode_extensions.len(),
            res.discovered_portable_dirs,
            res.discovered_skill_dirs
        );
        assert!(!res.software.is_empty());
    }
}
