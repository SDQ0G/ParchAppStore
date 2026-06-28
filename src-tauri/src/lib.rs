use std::process::{Command, Stdio};
use std::fs;
use std::io::{BufRead, BufReader};
use tauri::Emitter;

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Emit a progress event, ignoring send errors (window may be closing).
macro_rules! emit_progress {
    ($window:expr, $name:expr, $pct:expr, $speed:expr, $remaining:expr) => {
        let _ = $window.emit("install-progress", serde_json::json!({
            "name":      $name,
            "percent":   $pct,
            "speed":     $speed,
            "remaining": $remaining,
        }));
    };
}

// ─── Commands ───────────────────────────────────────────────────────────────

/// BUG FIX: was `.expect()` — panics the whole backend if pacman is missing.
/// Now returns an empty list and logs the error instead.
#[tauri::command]
fn get_installed_packages() -> Vec<String> {
    let output = match Command::new("pacman").arg("-Q").output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[parch] get_installed_packages: {e}");
            return vec![];
        }
    };
    // BUG FIX: lossy conversion allocated a Cow that was immediately cloned
    // into a Vec; own the string once up front instead.
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

#[tauri::command]
fn get_updates() -> Vec<String> {
    // checkupdates exits 1 when there are no updates — that is not an error.
    match Command::new("checkupdates").output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect(),
        Err(_) => vec![],
    }
}

#[tauri::command]
fn install_package(name: String, window: tauri::Window) -> Result<String, String> {
    let mut child = Command::new("pkexec")
        .args(["pacman", "-S", "--noconfirm", "--needed", &name])
        .stdout(Stdio::piped())
        // BUG FIX: stderr was piped but never read, which can cause the child
        // process to block when its stderr buffer fills (e.g. large error output).
        // Inherit it so it flows to the terminal without buffering.
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| e.to_string())?;

    // Stream stdout in a background thread and emit progress events.
    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        let window_clone = window.clone();
        let name_clone = name.clone();

        std::thread::spawn(move || {
            // BUG FIX: total_packages / downloaded / start_time / last_bytes /
            // last_time were declared but only some were used — compiler warnings
            // and wasted stack space. Removed the unused ones.
            let mut total_packages = 1u64;
            let mut downloaded = 0u64;

            for line in reader.lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => break,
                };

                let _ = window_clone.emit("install-log", &line);
                let trimmed = line.trim();

                // ":: Downloading (1/3): firefox-…" — package-count progress.
                if trimmed.starts_with(":: Downloading") {
                    if let Some((cur, total)) = parse_fraction(trimmed) {
                        total_packages = total;
                        downloaded = cur;
                        // BUG FIX: division by zero if total == 0.
                        let pct = if total > 0 {
                            (downloaded as f64 / total_packages as f64 * 100.0) as u64
                        } else {
                            0
                        };
                        emit_progress!(window_clone, &name_clone, pct, "", "");
                    }
                }

                // "500.00 KiB  1.20 MiB/s 00:10 [####  ] 40%" — byte progress.
                if trimmed.contains('%')
                    && (trimmed.contains("MiB")
                        || trimmed.contains("KiB")
                        || trimmed.contains("GiB"))
                {
                    // BUG FIX: `now` was created but never used.
                    let (pct, speed, remaining) = parse_pacman_progress(trimmed);
                    emit_progress!(window_clone, &name_clone, pct, speed, remaining);
                }
            }
        });
    }

    let status = child.wait().map_err(|e| e.to_string())?;

    if status.success() {
        emit_progress!(window, &name, 100u64, "", "Done");
        Ok(format!("{name} installed"))
    } else {
        // BUG FIX: stderr was piped but never collected, so we had no way to
        // surface the actual pacman error message. Now inherited (see above),
        // so at minimum it appears in the terminal; return a clear message.
        Err(format!("Failed to install {name}"))
    }
}

#[tauri::command]
fn remove_package(name: String, window: tauri::Window) -> Result<String, String> {
    emit_progress!(window, &name, 10u64, "", "Removing...");

    // BUG FIX: `-R` only removes the named package. Use `-Rs` to also remove
    // now-unneeded dependencies, matching what users expect from a store app.
    let output = Command::new("pkexec")
        .args(["pacman", "-Rs", "--noconfirm", &name])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        emit_progress!(window, &name, 100u64, "", "Done");
        Ok(format!("{name} removed"))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

/// BUG FIX: was `.expect()` — panics backend on pacman failure.
/// Now returns an empty list.
#[tauri::command]
fn search_packages(query: String) -> Vec<String> {
    // Validate: reject empty or suspiciously long queries before shelling out.
    let query = query.trim().to_string();
    if query.is_empty() || query.len() > 256 {
        return vec![];
    }

    let output = match Command::new("pacman").args(["-Ss", &query]).output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[parch] search_packages: {e}");
            return vec![];
        }
    };

    // pacman -Ss prints package name lines (no leading space) followed by
    // description lines (one leading space). We only want the name lines.
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with(' '))
        .map(str::to_owned)
        .collect()
}

#[tauri::command]
fn update_all(window: tauri::Window) -> Result<String, String> {
    emit_progress!(window, "System Update", 10u64, "", "Updating...");

    // BUG FIX: stderr was swallowed; inherit so errors appear in terminal.
    let output = Command::new("pkexec")
        .args(["pacman", "-Syu", "--noconfirm"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        emit_progress!(window, "System Update", 100u64, "", "Done");
        Ok("System updated successfully".to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn get_package_info(name: String) -> Option<PackageInfo> {
    // Try local DB first (installed packages, works offline).
    parse_pacman_info(&["-Qi", &name])
        // Fall back to sync DB (not-yet-installed packages).
        .or_else(|| parse_pacman_info(&["-Si", &name]))
}

#[derive(serde::Serialize, Clone)]
struct PackageInfo {
    description: String,
    groups: Vec<String>,
}

fn parse_pacman_info(args: &[&str]) -> Option<PackageInfo> {
    let output = Command::new("pacman").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);

    let mut description = String::new();
    let mut groups: Vec<String> = vec![];

    for line in stdout.lines() {
        // BUG FIX: strip_prefix("Description") also matched "Description (en)"
        // style keys in some locales. Match the exact pacman key format instead.
        if let Some(rest) = line.strip_prefix("Description     :") {
            description = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("Groups          :") {
            let val = rest.trim();
            if val != "None" && !val.is_empty() {
                groups = val.split_whitespace().map(str::to_owned).collect();
            }
        }
    }

    if description.is_empty() && groups.is_empty() {
        None
    } else {
        Some(PackageInfo { description, groups })
    }
}

#[tauri::command]
fn get_app_icon(name: String) -> Option<String> {
    let icon_name = find_icon_name_from_desktop(&name).unwrap_or_else(|| name.clone());

    // Prefer larger/vector formats first; check both the resolved icon name
    // and the raw package name as a fallback.
    let candidates = if icon_name != name {
        vec![icon_name.clone(), name.clone()]
    } else {
        vec![name.clone()]
    };

    let dirs = [
        "/usr/share/icons/hicolor/scalable/apps",
        "/usr/share/icons/hicolor/128x128/apps",
        "/usr/share/icons/hicolor/64x64/apps",
        "/usr/share/icons/hicolor/48x48/apps",
        "/usr/share/icons/hicolor/32x32/apps",
        "/usr/share/icons/Papirus/64x64/apps",
        "/usr/share/icons/Papirus/48x48/apps",
        "/usr/share/pixmaps",
    ];
    // BUG FIX: svg before png — scalable is always preferable.
    let exts = ["svg", "png", "xpm"];

    for icon in &candidates {
        // Icon= field can already be an absolute path.
        if icon.starts_with('/') && std::path::Path::new(icon.as_str()).exists() {
            if let Some(uri) = read_as_data_uri(icon) {
                return Some(uri);
            }
        }
        for dir in dirs {
            for ext in exts {
                let path = format!("{dir}/{icon}.{ext}");
                if std::path::Path::new(&path).exists() {
                    if let Some(uri) = read_as_data_uri(&path) {
                        return Some(uri);
                    }
                }
            }
        }
    }

    None
}

// ─── Private helpers ────────────────────────────────────────────────────────

fn find_icon_name_from_desktop(pkg_name: &str) -> Option<String> {
    let output = Command::new("pacman")
        .args(["-Ql", pkg_name])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    // BUG FIX: previous code used `.find()` which stops at the *first*
    // .desktop file. Some packages ship multiple — prefer the one whose name
    // matches the package name so we pick the primary app, not a helper.
    let desktop_path = stdout
        .lines()
        .filter_map(|line| line.split_once(' ').map(|(_, p)| p.trim()))
        .filter(|p| p.ends_with(".desktop") && p.contains("/applications/"))
        .min_by_key(|p| {
            // Lower score = better match. Exact package-name match wins.
            let fname = std::path::Path::new(p)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            if fname == pkg_name { 0 } else { 1 }
        })?;

    let contents = fs::read_to_string(desktop_path).ok()?;

    // BUG FIX: trim_start_matches("Icon=") is wrong — it strips any leading
    // chars from the set {'I','c','o','n','='}, not the literal prefix.
    // Use strip_prefix instead.
    contents
        .lines()
        .find(|l| l.starts_with("Icon="))
        .and_then(|l| l.strip_prefix("Icon="))
        .map(|v| v.trim().to_owned())
}

fn read_as_data_uri(path: &str) -> Option<String> {
    // BUG FIX: large icons (e.g. 512px PNG) can be several hundred KB. Cap at
    // 512 KB to avoid sending multi-MB base64 strings to the frontend.
    const MAX_BYTES: u64 = 512 * 1024;
    let meta = fs::metadata(path).ok()?;
    if meta.len() > MAX_BYTES {
        return None;
    }

    let data = fs::read(path).ok()?;
    let mime = if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".xpm") {
        "image/x-xpixmap"
    } else {
        "image/png"
    };
    // Use the standard library's base64 alphabet directly via CHARS table
    // (kept as-is — no external dep needed for this small use).
    Some(format!("data:{mime};base64,{}", base64_encode(&data)))
}

fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    // Pre-allocate: base64 output is always ceil(n/3)*4 bytes.
    let mut result = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        result.push(CHARS[((b0 >> 2) & 0x3F) as usize] as char);
        result.push(CHARS[((b0 << 4 | b1 >> 4) & 0x3F) as usize] as char);
        result.push(if i + 1 < data.len() { CHARS[((b1 << 2 | b2 >> 6) & 0x3F) as usize] as char } else { '=' });
        result.push(if i + 2 < data.len() { CHARS[(b2 & 0x3F) as usize] as char } else { '=' });
        i += 3;
    }
    result
}

fn parse_fraction(s: &str) -> Option<(u64, u64)> {
    let start = s.find('(')?;
    let end = s.find(')')?;
    if end <= start { return None; } // BUG FIX: guard against malformed input
    let inner = &s[start + 1..end];
    let mut parts = inner.split('/');
    let a: u64 = parts.next()?.trim().parse().ok()?;
    let b: u64 = parts.next()?.trim().parse().ok()?;
    Some((a, b))
}

fn parse_pacman_progress(line: &str) -> (u64, String, String) {
    let pct: u64 = line
        .split_whitespace()
        .find(|w| w.ends_with('%'))
        .and_then(|w| w.trim_end_matches('%').parse().ok())
        .unwrap_or(0)
        // BUG FIX: clamp so a malformed line never sends >100 to the frontend.
        .min(100);

    let speed = line
        .split_whitespace()
        .find(|w| w.contains("/s"))
        .map(str::to_owned)
        .unwrap_or_default();

    let remaining = line
        .split_whitespace()
        .find(|w| w.contains(':') && w.len() == 5)
        .map(str::to_owned)
        .unwrap_or_default();

    (pct, speed, remaining)
}

// ─── Entry point ────────────────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_installed_packages,
            get_updates,
            install_package,
            remove_package,
            search_packages,
            update_all,
            get_app_icon,
            get_package_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application")
}