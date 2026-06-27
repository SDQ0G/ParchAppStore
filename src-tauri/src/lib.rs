use std::process::Command;
use std::fs;

#[tauri::command]
fn get_installed_packages() -> Vec<String> {
    let output = Command::new("pacman")
        .arg("-Q")
        .output()
        .expect("failed to run pacman");
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.lines().map(|line| line.to_string()).collect()
}

#[tauri::command]
fn get_updates() -> Vec<String> {
    let output = Command::new("checkupdates").output();
    match output {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout);
            stdout.lines().map(|line| line.to_string()).collect()
        }
        Err(_) => vec![]
    }
}

#[tauri::command]
fn install_package(name: String) -> Result<String, String> {
    let output = Command::new("pkexec")
        .args(["pacman", "-S", "--noconfirm", &name])
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(format!("{} installed", name))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn remove_package(name: String) -> Result<String, String> {
    let output = Command::new("pkexec")
        .args(["pacman", "-R", "--noconfirm", &name])
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(format!("{} removed", name))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn search_packages(query: String) -> Vec<String> {
    let output = Command::new("pacman")
        .args(["-Ss", &query])
        .output()
        .expect("failed to run pacman");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut results = vec![];
    for line in stdout.lines() {
        if !line.starts_with(' ') && !line.is_empty() {
            results.push(line.to_string());
        }
    }
    results
}

#[tauri::command]
fn update_all() -> Result<String, String> {
    let output = Command::new("pkexec")
        .args(["pacman", "-Syu", "--noconfirm"])
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok("System updated successfully".to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn get_app_icon(name: String) -> Option<String> {
    let paths = vec![
        format!("/usr/share/icons/hicolor/48x48/apps/{}.png", name),
        format!("/usr/share/icons/hicolor/48x48/apps/{}.png", name.to_lowercase()),
        format!("/usr/share/pixmaps/{}.png", name),
        format!("/usr/share/pixmaps/{}.png", name.to_lowercase()),
        format!("/usr/share/icons/Papirus/48x48/apps/{}.png", name),
        format!("/usr/share/icons/hicolor/32x32/apps/{}.png", name),
    ];

    for path in paths {
        if std::path::Path::new(&path).exists() {
            if let Ok(data) = fs::read(&path) {
                let b64 = base64_encode(&data);
                return Some(format!("data:image/png;base64,{}", b64));
            }
        }
    }
    None
}

fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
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
            get_app_icon
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}