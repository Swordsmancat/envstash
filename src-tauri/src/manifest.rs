use crate::models::{Confidence, InstallType, Manifest, SoftwareItem};
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn manifest_path(repo_path: &str) -> PathBuf {
    Path::new(repo_path).join("manifest.toml")
}

pub fn load_manifest(repo_path: &str) -> Result<Manifest> {
    let path = manifest_path(repo_path);
    if !path.exists() {
        return Ok(Manifest::default());
    }
    let content = fs::read_to_string(&path)?;
    let manifest: Manifest = toml::from_str(&content)?;
    Ok(manifest)
}

pub fn save_manifest(repo_path: &str, manifest: &Manifest) -> Result<PathBuf> {
    let repo = Path::new(repo_path);
    fs::create_dir_all(repo)?;
    let path = manifest_path(repo_path);
    let content = toml::to_string_pretty(manifest)?;
    fs::write(&path, content)?;
    Ok(path)
}

pub fn render_manifest_toml(manifest: &Manifest) -> Result<String> {
    Ok(toml::to_string_pretty(manifest)?)
}

/// Merge newly scanned software items with existing manifest entries so user-curated
/// download URLs, winget IDs, GitHub repos, and notes are preserved across rescans.
pub fn merge_software(scanned: Vec<SoftwareItem>, existing: &[SoftwareItem]) -> Vec<SoftwareItem> {
    let mut by_id: HashMap<String, &SoftwareItem> = HashMap::new();
    let mut by_name: HashMap<String, &SoftwareItem> = HashMap::new();
    for item in existing {
        by_id.insert(item.id.clone(), item);
        by_name.insert(item.name.to_lowercase(), item);
    }

    scanned
        .into_iter()
        .map(|mut s| {
            let prev = by_id
                .get(&s.id)
                .or_else(|| by_name.get(&s.name.to_lowercase()))
                .copied();
            if let Some(p) = prev {
                if !p.winget_id.is_empty() && s.winget_id.is_empty() {
                    s.winget_id = p.winget_id.clone();
                }
                if !p.scoop_id.is_empty() && s.scoop_id.is_empty() {
                    s.scoop_id = p.scoop_id.clone();
                }
                if !p.github_repo.is_empty() && s.github_repo.is_empty() {
                    s.github_repo = p.github_repo.clone();
                }
                if !p.asset_pattern.is_empty() && s.asset_pattern.is_empty() {
                    s.asset_pattern = p.asset_pattern.clone();
                }
                if !p.download_url.is_empty() && s.download_url.is_empty() {
                    s.download_url = p.download_url.clone();
                }
                if !p.source_url.is_empty() && s.source_url.is_empty() {
                    s.source_url = p.source_url.clone();
                }
                if p.install_type != InstallType::Manual && s.install_type == InstallType::Manual {
                    s.install_type = p.install_type.clone();
                }
                if p.confidence != Confidence::Unresolved && s.confidence == Confidence::Unresolved
                {
                    s.confidence = p.confidence.clone();
                }
                if !p.ai_reason.is_empty() && s.ai_reason.is_empty() {
                    s.ai_reason = p.ai_reason.clone();
                }
                if p.url_verified.is_some() && s.url_verified.is_none() {
                    s.url_verified = p.url_verified;
                    s.url_status = p.url_status;
                }
                if !p.notes.is_empty() {
                    s.notes = p.notes.clone();
                }
                s.selected = p.selected;
            }
            s
        })
        .collect()
}
