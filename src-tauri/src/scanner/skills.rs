use crate::models::{SkillItem, SkillSourceType};
use crate::paths::{dir_stats, normalize_path, slugify};
use std::fs;
use std::path::Path;

pub fn scan_skill_dirs(skill_dirs: &[String]) -> Vec<SkillItem> {
    let mut items = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for dir_str in skill_dirs {
        let trimmed = dir_str.trim();
        if trimmed.is_empty() {
            continue;
        }
        let root = Path::new(trimmed);
        if !root.exists() {
            continue;
        }
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let parent_tag = root
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("skills")
                .trim_start_matches('.');
            let id = format!("skill-{}-{}", slugify(parent_tag), slugify(&name));
            if !seen.insert(id.clone()) {
                continue;
            }
            let (file_count, size_bytes) = dir_stats(&path);
            let (git_url, git_ref) = read_git_remote(&path);
            let source_type = if !git_url.is_empty() {
                SkillSourceType::Git
            } else {
                SkillSourceType::Bundle
            };
            let bundle_path = if source_type == SkillSourceType::Bundle {
                format!("bundle/skills/{}/{}", slugify(parent_tag), name)
            } else {
                String::new()
            };

            items.push(SkillItem {
                id,
                name: format!("{} ({})", name, parent_tag),
                path: normalize_path(&path.to_string_lossy()),
                source_type,
                git_url,
                git_ref,
                bundle_path,
                file_count,
                size_bytes,
                selected: true,
            });
        }
    }

    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}

fn read_git_remote(dir: &Path) -> (String, String) {
    let git_dir = dir.join(".git");
    if !git_dir.exists() {
        return (String::new(), String::new());
    }
    let config_path = git_dir.join("config");
    let mut remote_url = String::new();
    if let Ok(content) = fs::read_to_string(&config_path) {
        let mut in_origin = false;
        for line in content.lines() {
            let t = line.trim();
            if t.starts_with('[') {
                in_origin = t == r#"[remote "origin"]"#;
                continue;
            }
            if in_origin {
                if let Some(u) = t.strip_prefix("url = ") {
                    remote_url = u.trim().to_string();
                    break;
                }
            }
        }
    }
    let head_path = git_dir.join("HEAD");
    let mut git_ref = "main".to_string();
    if let Ok(head) = fs::read_to_string(&head_path) {
        let h = head.trim();
        if let Some(r) = h.strip_prefix("ref: refs/heads/") {
            git_ref = r.trim().to_string();
        } else if h.len() >= 7 {
            git_ref = h[..7].to_string();
        }
    }
    (remote_url, git_ref)
}
