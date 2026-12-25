use tauri::{AppHandle, LogicalSize, Manager, Monitor, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "prefs";
const SIZE: (f64, f64) = (900.0, 640.0);
const SMALLEST: (f64, f64) = (560.0, 420.0);
const TITLEBAR: f64 = 48.0;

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

fn settle(window: &WebviewWindow, monitor: Option<&Monitor>, size: LogicalSize<f64>, frame: f64) {
    let Some(monitor) = monitor else {
        let _ = window.center();
        return;
    };
    let area = monitor.work_area();
    let size = LogicalSize::new(size.width, size.height + frame).to_physical::<i32>(monitor.scale_factor());
    let (left, top) = (area.position.x, area.position.y);
    let (spare_x, spare_y) = ((area.size.width as i32 - size.width).max(0), (area.size.height as i32 - size.height).max(0));
    if !window.is_visible().unwrap_or(false) {
        let _ = window.set_position(PhysicalPosition::new(left + spare_x / 2, top + spare_y / 2));
        return;
    }
    let Ok(at) = window.outer_position() else { return };
    let inside = PhysicalPosition::new(at.x.clamp(left, left + spare_x), at.y.clamp(top, top + spare_y));
    if inside != at {
        let _ = window.set_position(inside);
    }
}

pub fn fit(window: &WebviewWindow, scale: f64) {
    let monitor = window.current_monitor().ok().flatten().or_else(|| crate::cursor_monitor(window.app_handle()));
    let frame = if window.is_decorated().unwrap_or(false) { TITLEBAR } else { 0.0 };
    let fitting = |wanted: (f64, f64)| {
        let wanted = (wanted.0 * scale, wanted.1 * scale + frame);
        let (width, height) = monitor.as_ref().map_or(wanted, |m| crate::within(m, wanted));
        LogicalSize::new(width, height - frame)
    };
    let size = fitting(SIZE);
    if cfg!(target_os = "macos") {
        let _ = window.set_resizable(true);
        let _ = window.set_min_size(None::<LogicalSize<f64>>);
        let _ = window.set_max_size(None::<LogicalSize<f64>>);
        let _ = window.set_size(size);
        let _ = window.set_min_size(Some(size));
        let _ = window.set_max_size(Some(size));
        settle(window, monitor.as_ref(), size, frame);
        return;
    }
    let _ = window.set_resizable(true);
    let _ = window.set_max_size(None::<LogicalSize<f64>>);
    let _ = window.set_min_size(Some(fitting(SMALLEST)));
    if !window.is_maximized().unwrap_or(false) {
        let _ = window.set_size(size);
        settle(window, monitor.as_ref(), size, frame);
    }
}
