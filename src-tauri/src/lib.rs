#[cfg(target_os = "linux")]
mod desktop_entry;
mod app_menu;
mod browser_menu;
mod extensions;
mod glass;
mod keys;
mod menu_icons;
mod notices;
mod reveal;
mod settings_window;
mod theme;
mod ui_scale;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use formtray_core::{Engine, Prefs, Snapshot, VIEWS};
use serde::Serialize;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, IconMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, RunEvent, WebviewWindow, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const PANEL: &str = "panel";
const BACKGROUND_FLAG: &str = "--background";
const DEMO_WINDOW: &str = "demo-";
const DEMOS: &[(&str, &str)] = &[("overview", "Overview"), ("switcher", "Switcher and hotkeys"), ("widgets", "Widgets and layout")];
#[cfg(target_os = "linux")]
const DESKTOP: desktop_entry::Spec = desktop_entry::Spec {
    id: "ai.nodemode.formtray",
    name: "FormTray",
    comment: "One dock icon for every Form app",
    categories: "Utility;",
};

#[derive(Clone, Serialize)]
struct HotkeyIssue {
    action: String,
    chord: String,
    reason: String,
}

#[derive(Default)]
struct Shell {
    engine: Mutex<Option<Engine>>,
    shown: Mutex<Option<String>>,
    chords: Mutex<HashMap<u32, String>>,
    issues: Mutex<Vec<HotkeyIssue>>,
    glass: Mutex<String>,
    watching: AtomicBool,
    shown_at: Mutex<Option<std::time::Instant>>,
    size: Mutex<(f64, f64)>,
    pending: Mutex<Option<String>>,
}

fn with_engine<T>(app: &AppHandle, f: impl FnOnce(&mut Engine) -> T) -> T {
    let shell = app.state::<Shell>();
    let mut guard = shell.engine.lock().unwrap();
    let engine = guard.get_or_insert_with(Engine::new);
    f(engine)
}

fn broadcast(app: &AppHandle) {
    let snapshot = with_engine(app, |e| e.snapshot());
    let _ = app.emit("state", snapshot);
}

fn panel(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    app.get_webview_window(label)
}

fn hide_panels(app: &AppHandle) {
    if let Some(w) = panel(app, PANEL) {
        let _ = w.hide();
    }
    *app.state::<Shell>().shown.lock().unwrap() = None;
}

fn place(app: &AppHandle, window: &WebviewWindow, view: &str, logical: (f64, f64)) {
    let cursor = app.cursor_position().ok();
    let monitor = cursor
        .and_then(|c| app.monitor_from_point(c.x, c.y).ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        let _ = window.center();
        return;
    };
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let (w, h) = ((logical.0 * scale) as i32, (logical.1 * scale) as i32);
    let (ax, ay, aw, ah) = (area.position.x, area.position.y, area.size.width as i32, area.size.height as i32);
    let gap = (10.0 * scale) as i32;
    let (x, y) = if view == "stack" {
        let cx = cursor.map(|c| c.x as i32).unwrap_or(ax + aw / 2);
        ((cx - w / 2).clamp(ax + gap, ax + aw - w - gap), ay + ah - h - gap)
    } else {
        ((ax + (aw - w) / 2).max(ax), (ay + (ah - h) / 2 - ah / 12).max(ay))
    };
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn within_screen(app: &AppHandle, wanted: (f64, f64)) -> (f64, f64) {
    const EDGE: f64 = 20.0;
    const SMALLEST: (f64, f64) = (320.0, 180.0);
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|c| app.monitor_from_point(c.x, c.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else { return wanted };
    let room = monitor.work_area().size.to_logical::<f64>(monitor.scale_factor());
    (wanted.0.min((room.width - EDGE).max(SMALLEST.0)), wanted.1.min((room.height - EDGE).max(SMALLEST.1)))
}

fn panel_size(app: &AppHandle, view: &str) -> (f64, f64) {
    let scale = ui_scale::saved(app);
    let (w, h) = match view {
        "switcher" => {
            let count = with_engine(app, |e| {
                let s = e.snapshot();
                let installed = s.apps.iter().filter(|a| a.installed && !a.hidden).count();
                if installed == 0 { s.apps.iter().filter(|a| !a.hidden).count() } else { installed }
            });
            (count.clamp(1, 9) as f64 * 112.0 + 48.0, 196.0)
        }
        "stack" => (420.0, 452.0),
        _ => (920.0, 660.0),
    };
    within_screen(app, (w * scale, h * scale))
}

fn fix_size(window: &WebviewWindow, logical: (f64, f64)) {
    let size = LogicalSize::new(logical.0, logical.1);
    let _ = window.set_resizable(true);
    let _ = window.set_min_size(None::<LogicalSize<f64>>);
    let _ = window.set_max_size(None::<LogicalSize<f64>>);
    let _ = window.set_size(size);
    let _ = window.set_min_size(Some(size));
    let _ = window.set_max_size(Some(size));
}

#[cfg(target_os = "linux")]
fn raise(window: &WebviewWindow) {
    fn present(target: &WebviewWindow) {
        let target = target.clone();
        let _ = target.clone().run_on_main_thread(move || {
            use gtk::prelude::*;
            if let Ok(gw) = target.gtk_window() {
                gw.realize();
                let time = gw.window().and_then(|g| g.downcast::<gdkx11::X11Window>().ok()).map(|x| gdkx11::functions::x11_get_server_time(&x)).unwrap_or(0);
                if !gw.is_active() {
                    gw.present_with_time(time);
                }
            }
        });
    }
    present(window);
    let later = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        present(&later);
    });
}

#[cfg(not(target_os = "linux"))]
fn raise(window: &WebviewWindow) {
    let _ = window.set_focus();
}

fn show_view(app: &AppHandle, view: &str, reason: &str) {
    if !VIEWS.contains(&view) {
        return;
    }
    let Some(window) = panel(app, PANEL) else { return };
    let shell = app.state::<Shell>();
    let visible = window.is_visible().unwrap_or(false);
    if visible && shell.shown.lock().unwrap().as_deref() == Some(view) && reason != "switcher" && reason != "switch" {
        hide_panels(app);
        return;
    }
    with_engine(app, |e| {
        e.refresh_running();
        e.note_view(view);
    });
    broadcast(app);
    let logical = panel_size(app, view);
    let moving = !visible || *shell.size.lock().unwrap() != logical;
    *shell.shown.lock().unwrap() = Some(view.to_string());
    *shell.shown_at.lock().unwrap() = Some(std::time::Instant::now());
    let _ = app.emit_to(PANEL, "view:show", serde_json::json!({ "view": view, "reason": reason, "moving": moving }));
    if !moving {
        raise(&window);
        return;
    }
    *shell.pending.lock().unwrap() = Some(view.to_string());
    let fallback = app.clone();
    let wanted = view.to_string();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        let inner = fallback.clone();
        let _ = fallback.run_on_main_thread(move || settle_view(&inner, &wanted));
    });
}

fn settle_view(app: &AppHandle, view: &str) {
    let shell = app.state::<Shell>();
    if shell.pending.lock().unwrap().as_deref() != Some(view) {
        return;
    }
    *shell.pending.lock().unwrap() = None;
    let Some(window) = panel(app, PANEL) else { return };
    let logical = panel_size(app, view);
    if *shell.size.lock().unwrap() != logical {
        fix_size(&window, logical);
        *shell.size.lock().unwrap() = logical;
    }
    place(app, &window, view, logical);
    if !window.is_visible().unwrap_or(false) {
        let _ = window.show();
    }
    raise(&window);
    *shell.shown_at.lock().unwrap() = Some(std::time::Instant::now());
    let _ = app.emit_to(PANEL, "view:placed", view);
    if view == "switcher" {
        watch_switcher(app);
    }
}

fn watch_switcher(app: &AppHandle) {
    let chord = with_engine(app, |e| e.snapshot().hotkeys.get("switcher").cloned().unwrap_or_default());
    let mods = keys::modifiers(&chord);
    if keys::held(&mods) != Some(true) {
        return;
    }
    let shell = app.state::<Shell>();
    if shell.watching.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(25));
            let visible = panel(&app, PANEL).and_then(|w| w.is_visible().ok()).unwrap_or(false);
            let on_switcher = app.state::<Shell>().shown.lock().unwrap().as_deref() == Some("switcher");
            if !visible || !on_switcher {
                break;
            }
            if keys::held(&mods) == Some(false) {
                let _ = app.emit_to(PANEL, "switcher:commit", ());
                break;
            }
        }
        app.state::<Shell>().watching.store(false, Ordering::SeqCst);
    });
}

fn register_hotkeys(app: &AppHandle) {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let wanted = with_engine(app, |e| e.snapshot().hotkeys);
    let mut chords = HashMap::new();
    let mut issues = Vec::new();
    let mut pairs: Vec<(String, String)> = wanted.into_iter().collect();
    if let Some(chord) = pairs.iter().find(|(a, _)| a == "switcher").map(|(_, c)| c.clone()) {
        if !chord.to_ascii_lowercase().contains("shift") {
            pairs.push(("switcher-back".into(), format!("Shift+{chord}")));
        }
    }
    for (action, chord) in pairs {
        match chord.parse::<Shortcut>() {
            Ok(shortcut) => match shortcuts.register(shortcut) {
                Ok(()) => {
                    chords.insert(shortcut.id(), action);
                }
                Err(e) => issues.push(HotkeyIssue { action, chord, reason: e.to_string() }),
            },
            Err(e) => issues.push(HotkeyIssue { action, chord, reason: e.to_string() }),
        }
    }
    let shell = app.state::<Shell>();
    *shell.chords.lock().unwrap() = chords;
    *shell.issues.lock().unwrap() = issues;
}

fn on_hotkey(app: &AppHandle, shortcut: &Shortcut) {
    let action = app.state::<Shell>().chords.lock().unwrap().get(&shortcut.id()).cloned();
    let Some(action) = action else { return };
    let shown = app.state::<Shell>().shown.lock().unwrap().clone();
    match action.as_str() {
        "switcher" | "switcher-back" => {
            let step: i32 = if action == "switcher" { 1 } else { -1 };
            if shown.as_deref() == Some("switcher") {
                let _ = app.emit_to(PANEL, "switcher:step", step);
            } else {
                show_view(app, "switcher", "switcher");
            }
        }
        "summon" => {
            if shown.is_some() {
                hide_panels(app);
            } else {
                let view = with_engine(app, |e| e.last_view());
                show_view(app, &view, "hotkey");
            }
        }
        other => {
            if let Some(view) = other.strip_prefix("view-") {
                show_view(app, view, "hotkey");
            }
        }
    }
}

fn open_prefs(app: &AppHandle) {
    hide_panels(app);
    if let Some(w) = panel(app, "prefs") {
        if read_login(app) {
            refresh_tray(app);
        }
        broadcast(app);
        let _ = app.emit_to("prefs", "view:shown", "menu");
        let showing = w.is_visible().unwrap_or(false);
        settings_window::fit(&w, ui_scale::saved(app));
        if !showing {
            let _ = w.center();
        }
        let _ = w.unminimize();
        let _ = w.show();
        raise(&w);
    }
}

fn rebuild_prefs(app: &AppHandle) {
    if let Some(old) = panel(app, "prefs") {
        let _ = old.destroy();
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(100));
            if panel(&handle, "prefs").is_none() {
                break;
            }
        }
        let inner = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            let desktop = with_engine(&inner, |e| e.prefs.desktop_titlebar);
            match settings_window::build(&inner, desktop) {
                Ok(_) => open_prefs(&inner),
                Err(e) => {
                    let _ = inner.emit("notice", format!("Settings could not be opened again: {e}"));
                }
            }
        });
    });
}

fn refit(app: &AppHandle) {
    if let Some(w) = panel(app, "prefs").filter(|w| w.is_visible().unwrap_or(false)) {
        settings_window::fit(&w, ui_scale::saved(app));
        let _ = app.emit_to("prefs", "view:shown", "menu");
    }
    let shown = app.state::<Shell>().shown.lock().unwrap().clone();
    if let Some(view) = shown {
        show_view(app, &view, "switch");
    }
}

fn open_demo_window(app: &AppHandle, id: &str) -> Result<(), String> {
    let Some((id, title)) = DEMOS.iter().find(|(d, _)| *d == id) else {
        return Err(format!("There is no demo called {id}."));
    };
    hide_panels(app);
    let label = format!("{DEMO_WINDOW}{id}");
    if let Some(w) = panel(app, &label) {
        let _ = w.show();
        raise(&w);
        return Ok(());
    }
    let window = tauri::WebviewWindowBuilder::new(app, &label, tauri::WebviewUrl::App(format!("demos/{id}.html").into()))
        .title(format!("FormTray demo: {title}"))
        .inner_size(1280.0, 800.0)
        .min_inner_size(960.0, 640.0)
        .center()
        .build()
        .map_err(|e| e.to_string())?;
    raise(&window);
    Ok(())
}

fn check_updates(app: &AppHandle) -> Result<(), String> {
    hide_panels(app);
    with_engine(app, |e| e.open("formportal")).map(|_| ()).map_err(|e| format!("{e}. Install FormPortal to check for updates."))
}

fn set_login(app: &AppHandle, on: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    if launcher.is_enabled().unwrap_or(false) == on {
        return Ok(());
    }
    if on {
        launcher.enable().map_err(|e| format!("Open at Login could not be turned on: {e}"))
    } else {
        launcher.disable().map_err(|e| format!("Open at Login could not be turned off: {e}"))
    }
}

fn login_program(app: &AppHandle) -> Option<PathBuf> {
    let home = app.path().home_dir().ok()?;
    let name = &app.package_info().name;
    let program = if cfg!(target_os = "macos") {
        let entry = std::fs::read_to_string(home.join(format!("Library/LaunchAgents/{name}.plist"))).ok()?;
        let arguments = entry.split_once("<key>ProgramArguments</key>")?.1;
        PathBuf::from(arguments.split_once("<string>")?.1.split_once("</string>")?.0)
    } else if cfg!(target_os = "linux") {
        let entry = std::fs::read_to_string(home.join(format!(".config/autostart/{name}.desktop"))).ok()?;
        let command = entry.lines().find_map(|l| l.strip_prefix("Exec="))?;
        PathBuf::from(command.trim_end().strip_suffix(BACKGROUND_FLAG)?.trim_end())
    } else {
        return None;
    };
    program.is_absolute().then_some(program)
}

fn read_login(app: &AppHandle) -> bool {
    let launcher = app.autolaunch();
    let Ok(mut on) = launcher.is_enabled() else { return false };
    if on && login_program(app).is_some_and(|p| !p.exists()) {
        on = launcher.enable().is_ok();
    }
    with_engine(app, |e| {
        if e.prefs.open_at_login == on {
            return false;
        }
        let mut prefs = e.prefs.clone();
        prefs.open_at_login = on;
        e.set_prefs(prefs).is_ok()
    })
}

fn save_prefs(app: &AppHandle, mut prefs: Prefs) -> Result<(), String> {
    let before = with_engine(app, |e| e.prefs.open_at_login);
    let asked = prefs.open_at_login != before;
    let login = if asked { set_login(app, prefs.open_at_login) } else { Ok(()) };
    if login.is_err() {
        prefs.open_at_login = before;
    }
    if let Err(e) = with_engine(app, |e| e.set_prefs(prefs)) {
        if asked {
            let _ = set_login(app, before);
        }
        return Err(e.to_string());
    }
    login
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let light = panel(app, PANEL).and_then(|w| w.theme().ok()) == Some(tauri::Theme::Light);
    let (login_on, running, pinned) = with_engine(app, |e| {
        let snap = e.snapshot();
        let mut running: Vec<&formtray_core::AppState> = snap.apps.iter().filter(|a| a.running && !a.hidden).collect();
        running.sort_by_key(|a| a.since);
        let entry = |a: &formtray_core::AppState| (a.id.clone(), a.name.clone(), e.menu_icon(&a.id));
        let open: Vec<(String, String, Option<std::path::PathBuf>)> = running.iter().map(|a| entry(a)).collect();
        let pinned: Vec<(String, String, Option<std::path::PathBuf>)> = e
            .prefs
            .pinned
            .iter()
            .filter(|id| !running.iter().any(|a| &a.id == *id))
            .filter_map(|id| snap.apps.iter().find(|a| &a.id == id && a.installed && !a.hidden))
            .map(entry)
            .collect();
        (e.prefs.open_at_login, open, pinned)
    });
    let build = |list: &[(String, String, Option<std::path::PathBuf>)]| -> tauri::Result<Vec<IconMenuItem<tauri::Wry>>> {
        list.iter()
            .map(|(id, name, icon)| {
                let image = menu_icons::bytes(id, light)
                    .and_then(|b| Image::from_bytes(b).ok())
                    .or_else(|| icon.as_ref().and_then(|p| std::fs::read(p).ok()).and_then(|b| Image::from_bytes(&b).ok()));
                IconMenuItem::with_id(app, format!("open-{id}"), name, true, image, None::<&str>)
            })
            .collect()
    };
    let open_header = MenuItem::with_id(app, "section-open", "Open now", false, None::<&str>)?;
    let open_items = build(&running)?;
    let apps = build(&pinned)?;
    let sep_open = PredefinedMenuItem::separator(app)?;
    let items: Vec<MenuItem<tauri::Wry>> = [("view-switcher", "Switcher"), ("view-stack", "Stack"), ("view-apps", "Apps"), ("view-windows", "Windows"), ("view-widgets", "Widgets")]
        .iter()
        .map(|(id, label)| MenuItem::with_id(app, *id, *label, true, None::<&str>))
        .collect::<tauri::Result<_>>()?;
    let ext_menu = extensions::submenu(app)?;
    let demo_items: Vec<MenuItem<tauri::Wry>> = DEMOS
        .iter()
        .map(|(id, title)| MenuItem::with_id(app, format!("demo:{id}"), *title, true, None::<&str>))
        .collect::<tauri::Result<_>>()?;
    let demo_refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = demo_items.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>).collect();
    let demos = Submenu::with_id_and_items(app, "demo-menu", "Demos", true, &demo_refs)?;
    let zoom_in = MenuItem::with_id(app, "zoom-in", "Zoom In", true, None::<&str>)?;
    let zoom_out = MenuItem::with_id(app, "zoom-out", "Zoom Out", true, None::<&str>)?;
    let zoom_reset = MenuItem::with_id(app, "zoom-reset", "Actual Size", true, None::<&str>)?;
    let size = Submenu::with_id_and_items(app, "size-menu", "Interface Size", true, &[&zoom_in, &zoom_out, &zoom_reset])?;
    let updates = MenuItem::with_id(app, "updates", "Check for Updates...", true, None::<&str>)?;
    let prefs = MenuItem::with_id(app, "prefs", "Settings...", true, Some("CmdOrCtrl+,"))?;
    let login = CheckMenuItem::with_id(app, "login", "Open at Login", true, login_on, None::<&str>)?;
    let rescan = MenuItem::with_id(app, "rescan", "Find Apps Again", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit FormTray", true, Some("CmdOrCtrl+Q"))?;
    let sep0 = PredefinedMenuItem::separator(app)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let mut refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = Vec::new();
    if !open_items.is_empty() {
        refs.push(&open_header);
        refs.extend(open_items.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>));
        if !apps.is_empty() {
            refs.push(&sep_open);
        }
    }
    refs.extend(apps.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>));
    if !refs.is_empty() {
        refs.push(&sep0);
    }
    refs.extend(items.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>));
    refs.extend([&sep1 as &dyn tauri::menu::IsMenuItem<tauri::Wry>, &ext_menu, &demos, &size, &updates, &rescan, &prefs, &login, &sep2, &quit]);
    Menu::with_items(app, &refs)
}

#[cfg(target_os = "macos")]
fn show_menu_images(tray: &tauri::tray::TrayIcon) {
    let _ = tray.with_inner_tray_icon(|t| {
        use objc2::runtime::NSObjectProtocol;
        let Some(mtm) = objc2::MainThreadMarker::new() else { return };
        let Some(menu) = t.ns_status_item().and_then(|s| s.menu(mtm)) else { return };
        for item in menu.itemArray().iter() {
            if item.respondsToSelector(objc2::sel!(setPreferredImageVisibility:)) {
                unsafe { objc2::msg_send![&*item, setPreferredImageVisibility: 1isize] }
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
fn show_menu_images(_tray: &tauri::tray::TrayIcon) {}

fn refresh_tray(app: &AppHandle) {
    let Some(tray) = app.tray_by_id("formtray") else { return };
    if let Ok(menu) = tray_menu(app) {
        let _ = tray.set_menu(Some(menu));
        show_menu_images(&tray);
    }
    if !cfg!(target_os = "macos") {
        if let Ok(image) = Image::from_bytes(theme::tray_png().0) {
            let _ = tray.set_icon(Some(image));
        }
    }
}

fn icon_response(path: &str) -> tauri::http::Response<Vec<u8>> {
    let name = path.trim_start_matches('/');
    let safe = !name.is_empty() && !name.contains("..") && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    let found = safe.then(|| formtray_core::identity::cache_dir().join(name)).and_then(|p| std::fs::read(&p).ok().map(|b| (p, b)));
    let builder = tauri::http::Response::builder();
    match found {
        Some((p, bytes)) => {
            let mime = if p.extension().is_some_and(|e| e == "svg") { "image/svg+xml" } else { "image/png" };
            builder.header("Content-Type", mime).header("Cache-Control", "max-age=31536000, immutable").body(bytes)
        }
        None => builder.status(404).body(Vec::new()),
    }
    .unwrap_or_default()
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = tray_menu(app)?;
    let (tray_png, template) = theme::tray_png();
    let tray = TrayIconBuilder::with_id("formtray")
        .icon(Image::from_bytes(tray_png)?)
        .icon_as_template(template)
        .tooltip("FormTray")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "updates" => {
                if let Err(e) = check_updates(app) {
                    let _ = app.emit("notice", e);
                }
            }
            "prefs" => open_prefs(app),
            "rescan" => {
                with_engine(app, |e| e.rediscover());
                broadcast(app);
                refresh_tray(app);
            }
            "login" => {
                let mut prefs = with_engine(app, |e| e.prefs.clone());
                prefs.open_at_login = !prefs.open_at_login;
                if let Err(e) = save_prefs(app, prefs) {
                    let _ = app.emit("notice", e);
                }
                broadcast(app);
                refresh_tray(app);
            }
            "quit" => app.exit(0),
            "zoom-in" | "zoom-out" | "zoom-reset" => {
                let now = ui_scale::saved(app);
                let next = match event.id().as_ref() {
                    "zoom-in" => now + 0.1,
                    "zoom-out" => now - 0.1,
                    _ => 1.0,
                };
                match ui_scale::ui_scale_set(app.clone(), (next * 100.0).round() / 100.0) {
                    Ok(_) => refit(app),
                    Err(e) => {
                        let _ = app.emit("notice", e);
                    }
                }
            }
            other => {
                if extensions::on_menu(app, other) {
                    return;
                }
                if let Some(view) = other.strip_prefix("view-") {
                    show_view(app, view, "menu");
                } else if let Some(id) = other.strip_prefix("demo:") {
                    if let Err(e) = open_demo_window(app, id) {
                        let _ = app.emit("notice", e);
                    }
                } else if let Some(id) = other.strip_prefix("open-") {
                    if let Err(e) = with_engine(app, |e| e.open(id)) {
                        let _ = app.emit("notice", e.to_string());
                    }
                    broadcast(app);
                }
            }
        })
        .build(app)?;
    show_menu_images(&tray);
    Ok(())
}

fn unknown_view(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--view")?;
    let views = VIEWS.join(", ");
    match args.get(at + 1).filter(|v| !v.starts_with("--")) {
        Some(view) if VIEWS.contains(&view.as_str()) => None,
        Some(view) => Some(format!("There is no view called {view}. The views are {views}.")),
        None => Some(format!("--view needs the name of a view. The views are {views}.")),
    }
}

fn handle_args(app: &AppHandle, args: &[String], first: bool) {
    if let Some(problem) = unknown_view(args) {
        let _ = app.emit("notice", problem);
    } else if let Some(view) = args.iter().position(|a| a == "--view").and_then(|i| args.get(i + 1)) {
        show_view(app, view, "command");
        return;
    }
    if args.iter().any(|a| a == "--prefs") {
        open_prefs(app);
        return;
    }
    if first && args.iter().any(|a| a == BACKGROUND_FLAG) {
        return;
    }
    let view = if first { with_engine(app, |e| e.prefs.default_view.clone()) } else { with_engine(app, |e| e.last_view()) };
    show_view(app, &view, if first { "launch" } else { "dock" });
}

pub(crate) fn first_view(app: &AppHandle) {
    let args: Vec<String> = std::env::args().collect();
    handle_args(app, &args, true);
}

#[tauri::command]
fn snapshot(app: AppHandle) -> Snapshot {
    with_engine(&app, |e| e.snapshot())
}

#[tauri::command]
fn open_app(app: AppHandle, id: String) -> Result<(), String> {
    let result = with_engine(&app, |e| e.open(&id)).map(|_| ()).map_err(|e| e.to_string());
    if result.is_ok() {
        hide_panels(&app);
    }
    broadcast(&app);
    result
}

#[tauri::command]
async fn quit_app(app: AppHandle, id: String) -> Result<(), String> {
    let plan = with_engine(&app, |e| e.quit_plan(&id)).map_err(|e| e.to_string())?;
    let result = tauri::async_runtime::spawn_blocking(move || plan.run()).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string());
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        with_engine(&handle, |e| e.refresh_running());
        broadcast(&handle);
    });
    result
}

#[tauri::command]
fn set_prefs(app: AppHandle, prefs: Prefs) -> Result<Snapshot, String> {
    let saved = save_prefs(&app, prefs);
    register_hotkeys(&app);
    broadcast(&app);
    refresh_tray(&app);
    saved.map(|_| with_engine(&app, |e| e.snapshot()))
}

#[tauri::command]
fn show(app: AppHandle, view: String) {
    if view == "prefs" {
        open_prefs(&app);
    } else {
        show_view(&app, &view, "switch");
    }
}

#[tauri::command]
fn settle(app: AppHandle, view: String) {
    settle_view(&app, &view);
}

#[tauri::command]
fn current_view(app: AppHandle) -> Option<String> {
    app.state::<Shell>().shown.lock().unwrap().clone()
}

#[tauri::command]
fn dismiss(app: AppHandle, window: WebviewWindow) {
    if window.label() == "prefs" {
        let _ = window.hide();
    } else {
        hide_panels(&app);
    }
}

#[tauri::command]
fn shell_info(app: AppHandle) -> serde_json::Value {
    let shell = app.state::<Shell>();
    let glass = shell.glass.lock().unwrap().clone();
    let issues = shell.issues.lock().unwrap().clone();
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    serde_json::json!({ "glass": glass, "issues": issues, "wayland": wayland, "version": app.package_info().version.to_string() })
}

#[tauri::command]
fn updates(app: AppHandle) -> Result<(), String> {
    check_updates(&app)
}

#[tauri::command]
async fn engine(app: AppHandle, cmd: String, args: serde_json::Value) -> Result<serde_json::Value, String> {
    let plan = with_engine(&app, |e| formtray_core::ops::plan(e, &cmd, &args))?;
    let answer = tauri::async_runtime::spawn_blocking(move || formtray_core::ops::finish(plan)).await.map_err(|e| e.to_string())??;
    if cmd == "titlebar_set" && cfg!(target_os = "linux") {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || rebuild_prefs(&handle));
    }
    Ok(answer)
}

#[tauri::command]
fn quit_formtray(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
async fn open_demo(app: AppHandle, id: String) -> Result<(), String> {
    open_demo_window(&app, &id)
}

#[tauri::command]
fn set_hotkey(app: AppHandle, action: String, chord: String) -> Result<Snapshot, String> {
    let result = with_engine(&app, |e| e.set_hotkey(&action, &chord));
    register_hotkeys(&app);
    broadcast(&app);
    result.map(|_| with_engine(&app, |e| e.snapshot()))
}

#[tauri::command]
fn pause_hotkeys(app: AppHandle, paused: bool) {
    if paused {
        let _ = app.global_shortcut().unregister_all();
    } else {
        register_hotkeys(&app);
    }
}

#[tauri::command]
fn rescan(app: AppHandle) {
    with_engine(&app, |e| e.rediscover());
    broadcast(&app);
    refresh_tray(&app);
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_status(app: AppHandle, state: tauri::State<'_, desktop_entry::DesktopEntry>) -> desktop_entry::Status {
    desktop_entry::status(&app, &state, &DESKTOP)
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_entry_set(app: AppHandle, state: tauri::State<'_, desktop_entry::DesktopEntry>, on: bool) -> Result<desktop_entry::Status, String> {
    desktop_entry::set_enabled(&app, &DESKTOP, on)?;
    Ok(desktop_entry::status(&app, &state, &DESKTOP))
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_status() -> serde_json::Value {
    serde_json::json!({ "outcome": "none", "appimage": false, "enabled": false, "path": "" })
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_entry_set(on: bool) -> serde_json::Value {
    let _ = on;
    desktop_entry_status()
}

pub fn run() {
    reveal::mark_launch();
    if let Some(problem) = unknown_view(&std::env::args().collect::<Vec<String>>()) {
        eprintln!("FormTray: {problem}");
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            handle_args(app, &argv, false);
        }))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![BACKGROUND_FLAG])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        on_hotkey(app, shortcut);
                    }
                })
                .build(),
        )
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("browser-menu")
                .js_init_script_on_all_frames(browser_menu::FRAMES)
                .build(),
        )
        .manage(Shell::default())
        .manage(extensions::Exts::default())
        .register_uri_scheme_protocol("appicon", |_ctx, request| icon_response(request.uri().path()))
        .register_uri_scheme_protocol("formext", |ctx, request| extensions::respond(ctx.app_handle(), &request))
        .invoke_handler(tauri::generate_handler![
            snapshot,
            open_app,
            quit_app,
            set_prefs,
            show,
            settle,
            current_view,
            dismiss,
            shell_info,
            updates,
            engine,
            quit_formtray,
            rescan,
            set_hotkey,
            open_demo,
            pause_hotkeys,
            desktop_entry_status,
            desktop_entry_set,
            ui_scale::ui_scale_get,
            ui_scale::ui_scale_set,
            notices::notices,
            reveal::app_ready,
            extensions::extensions,
            extensions::extensions_stamp,
            extensions::extensions_reload,
            extensions::extension_answer,
            extensions::extensions_manage,
            app_menu::app_menu
        ])
        .on_menu_event(|app, event| app_menu::on_menu(app, event.id().as_ref()))
        .on_page_load(|webview, _payload| {
            if webview.label() != "splash" {
                ui_scale::apply(webview);
            }
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(false) if window.label() == PANEL => {
                let app = window.app_handle().clone();
                let lost = window.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(180));
                    let shell = app.state::<Shell>();
                    let shown = shell.shown.lock().unwrap().clone();
                    let settling = shell.shown_at.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(300));
                    let holding = shell.watching.load(Ordering::SeqCst);
                    if shown.is_some() && !settling && !holding && !lost.is_focused().unwrap_or(false) {
                        hide_panels(&app);
                    }
                });
            }
            WindowEvent::CloseRequested { api, .. } if !window.label().starts_with(DEMO_WINDOW) => {
                api.prevent_close();
                let _ = window.hide();
            }
            WindowEvent::ThemeChanged(_) if window.label() == PANEL => refresh_tray(window.app_handle()),
            _ => {}
        })
        .setup(|app| {
            let handle = app.handle().clone();
            #[cfg(target_os = "linux")]
            {
                app.manage(desktop_entry::DesktopEntry::default());
                desktop_entry::sync(&handle, &DESKTOP);
            }
            let mode = panel(&handle, PANEL).map(|w| glass::apply(&w)).unwrap_or("css");
            *handle.state::<Shell>().glass.lock().unwrap() = mode.to_string();
            if let Err(e) = formtray_core::ops::configure_secrets(None) {
                eprintln!("FormTray: {e}");
            }
            read_login(&handle);
            let desktop = with_engine(&handle, |e| e.prefs.desktop_titlebar);
            settings_window::build(&handle, desktop)?;
            register_hotkeys(&handle);
            build_tray(&handle)?;
            let poller = handle.clone();
            std::thread::spawn(move || {
                let open_ids = |app: &AppHandle| {
                    with_engine(app, |e| {
                        let snap = e.snapshot();
                        let mut open: Vec<&formtray_core::AppState> = snap.apps.iter().filter(|a| a.running && !a.hidden).collect();
                        open.sort_by_key(|a| a.since);
                        open.iter().map(|a| a.id.clone()).collect::<Vec<String>>()
                    })
                };
                let mut last = open_ids(&poller);
                loop {
                    let visible = poller.state::<Shell>().shown.lock().unwrap().is_some() || panel(&poller, "prefs").and_then(|w| w.is_visible().ok()).unwrap_or(false);
                    std::thread::sleep(Duration::from_millis(if visible { 1000 } else { 3000 }));
                    extensions::poll(&poller);
                    if with_engine(&poller, |e| e.reload_changed()) {
                        let inner = poller.clone();
                        let _ = poller.run_on_main_thread(move || {
                            register_hotkeys(&inner);
                            broadcast(&inner);
                            refresh_tray(&inner);
                        });
                    }
                    let changed = with_engine(&poller, |e| e.refresh_running());
                    if changed && visible {
                        broadcast(&poller);
                    }
                    let now = open_ids(&poller);
                    if now != last {
                        last = now;
                        let inner = poller.clone();
                        let _ = poller.run_on_main_thread(move || refresh_tray(&inner));
                    }
                }
            });
            if std::env::args().any(|a| a == BACKGROUND_FLAG) {
                reveal::skip(&handle);
                let starter = handle.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(350));
                    let inner = starter.clone();
                    let _ = starter.run_on_main_thread(move || first_view(&inner));
                });
            } else {
                reveal::round_splash(&handle);
                reveal::arm_fallback(&handle);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("FormTray failed to start");

    app.run(|_app, event| match event {
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            let view = with_engine(_app, |e| e.last_view());
            show_view(_app, &view, "dock");
        }
        _ => {}
    });
}
