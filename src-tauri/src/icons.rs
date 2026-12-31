use crate::paths::expand_path;
use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

static ICON_CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, String>> {
    ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Normalize Windows `DisplayIcon` values like `"C:\App\app.exe",0` or `C:\App\app.ico,-101`
pub fn clean_icon_path(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if s.is_empty() {
        return String::new();
    }
    if let Some(stripped) = s.strip_prefix('"') {
        if let Some(end) = stripped.find('"') {
            s = stripped[..end].to_string();
        } else {
            s = stripped.to_string();
        }
    } else if let Some(comma) = s.rfind(',') {
        let suffix = s[comma + 1..].trim();
        if suffix.chars().all(|c| c.is_ascii_digit() || c == '-') && !suffix.is_empty() {
            s = s[..comma].trim().to_string();
        }
    }
    s.trim().trim_matches('"').to_string()
}

/// Extract associated Windows icons for a batch of paths and return `{ raw_path: data_url }`.
/// Uses an in-memory cache so repeated queries are instant.
pub fn extract_icons_batch(paths: Vec<String>) -> HashMap<String, String> {
    let mut result = HashMap::new();
    let mut missing: Vec<(String, String)> = Vec::new(); // (original_key, expanded_abs_path)

    {
        let guard = cache().lock().unwrap_or_else(|e| e.into_inner());
        for raw in paths {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(cached) = guard.get(trimmed) {
                if !cached.is_empty() {
                    result.insert(trimmed.to_string(), cached.clone());
                }
                continue;
            }
            let cleaned = clean_icon_path(trimmed);
            let abs = expand_path(&cleaned);
            if abs.exists() {
                missing.push((trimmed.to_string(), abs.to_string_lossy().to_string()));
            }
        }
    }

    if missing.is_empty() {
        return result;
    }

    #[cfg(not(windows))]
    {
        return result;
    }

    #[cfg(windows)]
    {
        // Cap per-call batch size to keep UI responsive
        let batch: Vec<(String, String)> = missing.into_iter().take(60).collect();
        let abs_paths: Vec<&str> = batch.iter().map(|(_, abs)| abs.as_str()).collect();
        let Ok(payload) = serde_json::to_vec(&abs_paths) else {
            return result;
        };

        // Pass paths over UTF-8 stdin JSON to avoid command-line length and quoting hazards
        let script = r#"[Console]::InputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Drawing
$raw = [Console]::In.ReadToEnd()
if ([string]::IsNullOrWhiteSpace($raw)) { '{}' ; exit 0 }
$paths = $raw | ConvertFrom-Json
if ($paths -is [string]) { $paths = @($paths) }
$out = @{}
foreach ($p in $paths) {
  try {
    $ext = [System.IO.Path]::GetExtension($p).ToLower()
    $bmp = $null
    if ($ext -eq '.ico') {
      $ico = New-Object System.Drawing.Icon($p, 32, 32)
      $bmp = $ico.ToBitmap()
      $ico.Dispose()
    } elseif ($ext -eq '.png' -or $ext -eq '.jpg' -or $ext -eq '.jpeg') {
      $bmp = [System.Drawing.Bitmap]::FromFile($p)
    } else {
      $ico = [System.Drawing.Icon]::ExtractAssociatedIcon($p)
      if ($null -ne $ico) {
        $bmp = $ico.ToBitmap()
        $ico.Dispose()
      }
    }
    if ($null -ne $bmp) {
      $resized = New-Object System.Drawing.Bitmap($bmp, 32, 32)
      $ms = New-Object System.IO.MemoryStream
      $resized.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
      $b64 = [Convert]::ToBase64String($ms.ToArray())
      $out[$p] = "data:image/png;base64,$b64"
      $ms.Dispose(); $resized.Dispose(); $bmp.Dispose()
    }
  } catch {}
}
$out | ConvertTo-Json -Compress"#;

        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", script])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        cmd.creation_flags(crate::scanner::CREATE_NO_WINDOW);

        if let Ok(mut child) = cmd.spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(&payload);
            }
            if let Ok(output) = child.wait_with_output() {
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let trimmed = stdout.trim();
                    if trimmed.starts_with('{') {
                        if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(trimmed) {
                            let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
                            for (orig, abs) in &batch {
                                if let Some(data_url) = map.get(abs) {
                                    guard.insert(orig.clone(), data_url.clone());
                                    result.insert(orig.clone(), data_url.clone());
                                } else {
                                    guard.insert(orig.clone(), String::new());
                                }
                            }
                        }
                    }
                }
            }
        }
        result
    }
}
