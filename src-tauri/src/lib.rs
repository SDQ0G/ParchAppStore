use std::process::Command;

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_installed_packages,
            install_package,
            remove_package
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}