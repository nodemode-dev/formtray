use serde::Deserialize;
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Wry};

pub const PREFIX: &str = "cmd:";
const SKIP_IN_FILE: [&str; 2] = ["file.settings", "file.quit"];

#[derive(Debug, Deserialize)]
pub struct MenuSpec {
    pub name: String,
    pub items: Vec<ItemSpec>,
}

#[derive(Debug, Deserialize)]
pub struct ItemSpec {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub shortcut: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub separator: bool,
}

fn accelerator(shortcut: &str) -> String {
    shortcut
        .split('+')
        .map(|part| match part {
            "Mod" => "CmdOrCtrl",
            "=" => "Equal",
            "-" => "Minus",
            "," => "Comma",
            other => other,
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn predefined(app: &AppHandle, id: &str) -> tauri::Result<Option<PredefinedMenuItem<Wry>>> {
    Ok(Some(match id {
        "edit.undo" => PredefinedMenuItem::undo(app, None)?,
        "edit.redo" => PredefinedMenuItem::redo(app, None)?,
        "edit.cut" => PredefinedMenuItem::cut(app, None)?,
        "edit.copy" => PredefinedMenuItem::copy(app, None)?,
        "edit.paste" => PredefinedMenuItem::paste(app, None)?,
        "edit.select-all" => PredefinedMenuItem::select_all(app, None)?,
        "window.minimise" => PredefinedMenuItem::minimize(app, None)?,
        "window.maximise" => PredefinedMenuItem::maximize(app, Some("Zoom"))?,
        _ => return Ok(None),
    }))
}

enum Entry {
    Own(MenuItem<Wry>),
    Given(PredefinedMenuItem<Wry>),
}

impl Entry {
    fn item(&self) -> &dyn IsMenuItem<Wry> {
        match self {
            Entry::Own(i) => i,
            Entry::Given(i) => i,
        }
    }
}

fn own(app: &AppHandle, item: &ItemSpec) -> tauri::Result<MenuItem<Wry>> {
    let enabled = item.enabled || item.id == "file.settings";
    MenuItem::with_id(app, format!("{PREFIX}{}", item.id), &item.label, enabled, item.shortcut.as_deref().map(accelerator))
}

/// The macOS global menu bar, built from the window's command list: the app menu with About, Settings and Quit,
/// then File, Edit, View, Apps, Go, Window and Help in the list's order. Edit and the window items use the system's
/// own items, so text fields and the window behave as macOS expects.
pub fn build(app: &AppHandle, menus: &[MenuSpec]) -> tauri::Result<Menu<Wry>> {
    let find = |id: &str| menus.iter().flat_map(|m| m.items.iter()).find(|i| i.id == id);
    let mut head: Vec<Entry> = vec![Entry::Given(PredefinedMenuItem::about(app, Some("About FormTray"), None)?), Entry::Given(PredefinedMenuItem::separator(app)?)];
    if let Some(settings) = find("file.settings") {
        head.push(Entry::Own(own(app, settings)?));
        head.push(Entry::Given(PredefinedMenuItem::separator(app)?));
    }
    head.push(Entry::Given(PredefinedMenuItem::hide(app, None)?));
    head.push(Entry::Given(PredefinedMenuItem::hide_others(app, None)?));
    head.push(Entry::Given(PredefinedMenuItem::show_all(app, None)?));
    head.push(Entry::Given(PredefinedMenuItem::separator(app)?));
    let quit = MenuItem::with_id(app, format!("{PREFIX}file.quit"), "Quit FormTray", true, Some("CmdOrCtrl+Q"))?;
    head.push(Entry::Own(quit));
    let head_refs: Vec<&dyn IsMenuItem<Wry>> = head.iter().map(Entry::item).collect();
    let mut submenus = vec![Submenu::with_items(app, "FormTray", true, &head_refs)?];
    for spec in menus {
        let mut entries: Vec<Entry> = Vec::new();
        for item in spec.items.iter().filter(|i| !(spec.name == "File" && SKIP_IN_FILE.contains(&i.id.as_str()))) {
            if item.separator && !entries.is_empty() {
                entries.push(Entry::Given(PredefinedMenuItem::separator(app)?));
            }
            entries.push(match predefined(app, &item.id)? {
                Some(given) => Entry::Given(given),
                None => Entry::Own(own(app, item)?),
            });
        }
        if entries.is_empty() {
            continue;
        }
        let refs: Vec<&dyn IsMenuItem<Wry>> = entries.iter().map(Entry::item).collect();
        submenus.push(Submenu::with_items(app, &spec.name, true, &refs)?);
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = submenus.iter().map(|s| s as &dyn IsMenuItem<Wry>).collect();
    Menu::with_items(app, &refs)
}

#[tauri::command]
pub fn app_menu(app: AppHandle, menus: Vec<MenuSpec>) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Ok(());
    }
    let menu = build(&app, &menus).map_err(|e| e.to_string())?;
    app.set_menu(menu).map(|_| ()).map_err(|e| e.to_string())
}

/// A command chosen in the global menu bar. Settings and Quit act here; every other command runs in the Settings
/// window, which holds the command list.
pub fn on_menu(app: &AppHandle, id: &str) {
    let Some(command) = id.strip_prefix(PREFIX) else { return };
    match command {
        "file.settings" => crate::open_prefs(app),
        "file.quit" => app.exit(0),
        other => {
            let _ = app.emit_to(crate::settings_window::LABEL, "menu:command", other);
        }
    }
}
