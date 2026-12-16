use std::path::{Path, PathBuf};

use serde_json::Value;

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

pub fn portal_root() -> PathBuf {
    if let Some(root) = std::env::var_os("FORMPORTAL_ROOT") {
        return PathBuf::from(root);
    }
    if cfg!(target_os = "macos") {
        let support = home().join("Library/Application Support");
        let current = support.join("studio.formai.portal");
        let legacy = support.join("dev.formai.portal");
        if !current.exists() && legacy.exists() {
            legacy
        } else {
            current
        }
    } else if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData/Local")).join("FormPortal")
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")).join("formportal")
    }
}

fn read_json(path: &Path) -> Option<Value> {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok())
}

fn chosen(value: Option<&Value>) -> Option<PathBuf> {
    value.and_then(Value::as_str).filter(|f| !f.trim().is_empty()).map(PathBuf::from)
}

pub fn apps_folder_in(root: &Path, product: &str) -> PathBuf {
    let prefs = read_json(&root.join("preferences.json"));
    let own = prefs.as_ref().and_then(|p| p.get("app_folders")).and_then(|m| m.get(product));
    let shared = prefs.as_ref().and_then(|p| p.get("apps_folder"));
    chosen(own).or_else(|| chosen(shared)).unwrap_or_else(|| root.join("apps"))
}

pub fn apps_folder(product: &str) -> PathBuf {
    apps_folder_in(&portal_root(), product)
}

pub fn install_path_in(root: &Path, product: &str, channel: &str) -> Option<PathBuf> {
    let installed = read_json(&root.join("installed.json"))?;
    installed
        .get("installs")?
        .as_array()?
        .iter()
        .find(|i| i.get("product").and_then(Value::as_str) == Some(product) && i.get("channel").and_then(Value::as_str) == Some(channel))
        .and_then(|i| i.pointer("/current/path"))
        .and_then(Value::as_str)
        .map(PathBuf::from)
}

pub fn install_path(product: &str, channel: &str) -> Option<PathBuf> {
    install_path_in(&portal_root(), product, channel)
}

pub fn is_portal_install_in(root: &Path, product: &str, path: &Path) -> bool {
    let folder = apps_folder_in(root, product).join(product);
    match (path.canonicalize(), folder.canonicalize()) {
        (Ok(found), Ok(owned)) => found.starts_with(owned),
        _ => path.starts_with(&folder),
    }
}
