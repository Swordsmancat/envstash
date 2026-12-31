use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Normalize an absolute Windows path using environment variables
/// so manifests stay portable across machines with different usernames.
pub fn normalize_path(raw: &str) -> String {
    let cleaned = raw.trim().replace('/', "\\");
    let vars = [
        "LOCALAPPDATA",
        "APPDATA",
        "USERPROFILE",
        "PROGRAMFILES(X86)",
        "PROGRAMFILES",
        "PROGRAMDATA",
    ];
    let lower_cleaned = cleaned.to_lowercase();
    for var in vars {
        if let Ok(val) = std::env::var(var) {
            let val_clean = val.trim_end_matches('\\');
            if !val_clean.is_empty() {
                let lower_val = val_clean.to_lowercase();
                if lower_cleaned == lower_val {
                    return format!("%{}%", var);
                }
                if lower_cleaned.starts_with(&format!("{}\\", lower_val)) {
                    let rest = &cleaned[val_clean.len()..];
                    return format!("%{}%{}", var, rest);
                }
            }
        }
    }
    cleaned
}

/// Expand `%VAR%` placeholders back to absolute paths on the current machine.
pub fn expand_path(normalized: &str) -> PathBuf {
    let mut out = normalized.to_string();
    let vars = [
        "LOCALAPPDATA",
        "APPDATA",
        "USERPROFILE",
        "PROGRAMFILES(X86)",
        "PROGRAMFILES",
        "PROGRAMDATA",
    ];
    for var in vars {
        let token = format!("%{}%", var);
        if let Ok(val) = std::env::var(var) {
            let lower_out = out.to_lowercase();
            let lower_tok = token.to_lowercase();
            if let Some(pos) = lower_out.find(&lower_tok) {
                let end = pos + token.len();
                out = format!("{}{}{}", &out[..pos], val.trim_end_matches('\\'), &out[end..]);
            }
        }
    }
    PathBuf::from(out)
}

pub fn slugify(input: &str) -> String {
    let mut s = String::with_capacity(input.len());
    let mut last_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            s.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !s.is_empty() {
            s.push('-');
            last_dash = true;
        }
    }
    let trimmed = s.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "item".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

pub fn dir_stats(path: &Path) -> (usize, u64) {
    if !path.exists() {
        return (0, 0);
    }
    if path.is_file() {
        let size = path.metadata().map(|m| m.len()).unwrap_or(0);
        return (1, size);
    }
    let mut count = 0usize;
    let mut total = 0u64;
    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy();
        if entry.file_type().is_dir() && (name == ".git" || name == "node_modules") {
            continue;
        }
        if entry.file_type().is_file() {
            let path_str = entry.path().to_string_lossy();
            if path_str.contains("\\.git\\") || path_str.contains("\\node_modules\\") {
                continue;
            }
            count += 1;
            total += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    (count, total)
}

pub fn copy_path_filtered(
    src: &Path,
    dst: &Path,
    skip_files: &[String],
) -> anyhow::Result<usize> {
    let mut skipped = 0usize;
    if src.is_file() {
        let src_str = src.to_string_lossy().to_lowercase();
        if skip_files.iter().any(|s| s.to_lowercase() == src_str) {
            return Ok(1);
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
        return Ok(0);
    }

    fs::create_dir_all(dst)?;
    for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let rel = match entry.path().strip_prefix(src) {
            Ok(r) => r,
            Err(_) => continue,
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        let rel_str = rel.to_string_lossy();
        if rel_str == ".git"
            || rel_str.starts_with(".git\\")
            || rel_str == "node_modules"
            || rel_str.starts_with("node_modules\\")
            || rel_str == "target"
            || rel_str.starts_with("target\\")
        {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            let entry_str = entry.path().to_string_lossy().to_lowercase();
            if skip_files.iter().any(|s| s.to_lowercase() == entry_str) {
                skipped += 1;
                continue;
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(skipped)
}

pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "UNKNOWN-PC".to_string())
}

pub fn sha256_file(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    let bytes = fs::read(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Some(hex::encode(hasher.finalize()))
}
