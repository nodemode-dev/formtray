#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod system_wayland;

fn main() {
    #[cfg(target_os = "linux")]
    system_wayland::use_system_wayland();
    formtray_shell::run();
}
