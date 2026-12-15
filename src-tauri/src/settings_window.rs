use tauri::{AppHandle, LogicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "prefs";
const SIZE: (f64, f64) = (640.0, 600.0);
const SMALLEST: (f64, f64) = (520.0, 420.0);

pub fn desktop_titlebar(saved: bool) -> bool {
    cfg!(target_os = "linux") && saved
}

pub fn build(app: &AppHandle, saved_desktop_titlebar: bool) -> tauri::Result<WebviewWindow> {
    let desktop = desktop_titlebar(saved_desktop_titlebar);
    let own = !cfg!(target_os = "macos") && !desktop;
    let os = formtray_core::Engine::platform();
    let script = format!("window.__FORMTRAY_CHROME__ = {{ os: {os:?}, own: {own}, desktop: {desktop} }};");
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html?view=prefs".into()))
        .title("FormTray Settings")
        .inner_size(SIZE.0, SIZE.1)
        .visible(false)
        .decorations(desktop)
        .transparent(!desktop)
        .always_on_top(false)
        .skip_taskbar(false)
        .resizable(!cfg!(target_os = "macos"))
        .shadow(true)
        .focused(true)
        .center()
        .initialization_script(&script);
    let window = builder.build()?;
    if !desktop {
        crate::glass::apply(&window);
    }
    Ok(window)
}

pub fn fit(window: &WebviewWindow, scale: f64) {
    let size = LogicalSize::new(SIZE.0 * scale, SIZE.1 * scale);
    if cfg!(target_os = "macos") {
        let _ = window.set_resizable(true);
        let _ = window.set_min_size(None::<LogicalSize<f64>>);
        let _ = window.set_max_size(None::<LogicalSize<f64>>);
        let _ = window.set_size(size);
        let _ = window.set_min_size(Some(size));
        let _ = window.set_max_size(Some(size));
        return;
    }
    let _ = window.set_resizable(true);
    let _ = window.set_max_size(None::<LogicalSize<f64>>);
    let _ = window.set_min_size(Some(LogicalSize::new(SMALLEST.0 * scale, SMALLEST.1 * scale)));
    if !window.is_maximized().unwrap_or(false) {
        let _ = window.set_size(size);
    }
}
