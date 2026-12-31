use crate::models::{ConfigItem, SecretFinding, SkillItem, SkillSourceType};
use crate::paths::expand_path;
use regex::Regex;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

const MAX_SCAN_FILE_BYTES: u64 = 1_048_576; // 1 MB

pub fn scan_for_secrets(skills: &[SkillItem], configs: &[ConfigItem]) -> Vec<SecretFinding> {
    let mut findings = Vec::new();
    let rules = build_rules();

    for skill in skills.iter().filter(|s| s.selected && s.source_type == SkillSourceType::Bundle) {
        let root = expand_path(&skill.path);
        scan_path(&root, &format!("Skill: {}", skill.name), &rules, &mut findings);
    }

    for cfg in configs.iter().filter(|c| c.selected) {
        let root = expand_path(&cfg.source_path);
        scan_path(&root, &format!("配置: {}", cfg.label), &rules, &mut findings);
    }

    findings
}

fn build_rules() -> Vec<(&'static str, &'static str, Regex)> {
    vec![
        (
            "OpenAI / LLM API Key",
            "high",
            Regex::new(r"\bsk-[A-Za-z0-9_-]{20,}\b").unwrap(),
        ),
        (
            "GitHub Token",
            "high",
            Regex::new(r"\b(ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b").unwrap(),
        ),
        (
            "AWS Access Key",
            "high",
            Regex::new(r"\bAKIA[0-9A-Z]{16}\b").unwrap(),
        ),
        (
            "Private Key Block",
            "high",
            Regex::new(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----").unwrap(),
        ),
        (
            "Bearer Token",
            "medium",
            Regex::new(r"(?i)bearer\s+[A-Za-z0-9._\-]{20,}").unwrap(),
        ),
        (
            "Hardcoded Token/Password",
            "medium",
            Regex::new(r#"(?i)(api[_-]?key|access[_-]?token|secret|password)\s*[:=]\s*["'][A-Za-z0-9._\-/+]{12,}["']"#).unwrap(),
        ),
    ]
}

fn is_sensitive_filename(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == ".env"
        || lower.starts_with(".env.")
        || lower == "id_rsa"
        || lower == "id_ed25519"
        || lower.ends_with(".pem")
        || lower.ends_with(".pfx")
        || lower.ends_with(".p12")
        || lower == "credentials.json"
        || lower == ".npmrc"
        || lower == ".pypirc"
}

fn scan_path(
    root: &Path,
    item_label: &str,
    rules: &[(&str, &str, Regex)],
    findings: &mut Vec<SecretFinding>,
) {
    if !root.exists() {
        return;
    }

    if root.is_file() {
        scan_file(root, item_label, rules, findings);
        return;
    }

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path_str = entry.path().to_string_lossy();
        if path_str.contains("\\.git\\") || path_str.contains("\\node_modules\\") {
            continue;
        }
        scan_file(entry.path(), item_label, rules, findings);
    }
}

fn scan_file(
    path: &Path,
    item_label: &str,
    rules: &[(&str, &str, Regex)],
    findings: &mut Vec<SecretFinding>,
) {
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let path_str = path.to_string_lossy().to_string();

    if is_sensitive_filename(fname) {
        findings.push(SecretFinding {
            id: format!("fn-{}", findings.len()),
            item_label: item_label.to_string(),
            file_path: path_str.clone(),
            line: 0,
            rule: "高危敏感文件名".to_string(),
            snippet: fname.to_string(),
            severity: "high".to_string(),
        });
    }

    let size = path.metadata().map(|m| m.len()).unwrap_or(0);
    if size > MAX_SCAN_FILE_BYTES {
        return;
    }
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };

    for (idx, line) in content.lines().enumerate() {
        for (rule_name, severity, re) in rules {
            if let Some(m) = re.find(line) {
                let raw = m.as_str();
                let masked = if raw.len() > 12 {
                    format!("{}...{}", &raw[..6], &raw[raw.len() - 4..])
                } else {
                    "***".to_string()
                };
                findings.push(SecretFinding {
                    id: format!("rx-{}", findings.len()),
                    item_label: item_label.to_string(),
                    file_path: path_str.clone(),
                    line: idx + 1,
                    rule: rule_name.to_string(),
                    snippet: masked,
                    severity: severity.to_string(),
                });
                break;
            }
        }
    }
}
