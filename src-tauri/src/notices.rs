//! The third-party notices file for Settings > About. The bundle carries it as a resource; a debug build run
//! from the repository reads the copy at the repository root instead.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

const NOTICES_FILE: &str = "THIRD-PARTY-NOTICES.txt";

fn candidates(app: &AppHandle) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = app.path().resource_dir().ok().map(|dir| dir.join(NOTICES_FILE)).into_iter().collect();
    #[cfg(debug_assertions)]
    paths.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(NOTICES_FILE));
    paths
}

#[tauri::command]
pub fn notices(app: AppHandle) -> Result<String, String> {
    candidates(&app)
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .ok_or_else(|| format!("{NOTICES_FILE} is missing from this copy of FormTray. It is published with the source code."))
}
