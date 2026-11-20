use tauri::{AppHandle, Emitter, LogicalSize, Manager};

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn hide_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

pub fn toggle_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let minimized = window.is_minimized().unwrap_or(false);
        if window.is_visible().unwrap_or(false) && !minimized {
            let _ = window.hide();
        } else {
            show_main(app);
        }
    }
}

pub fn minimize_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.minimize();
    }
}

pub fn show_settings(app: &AppHandle) {
    show_main(app);
    set_view(app, "settings");
    let _ = app.emit("show-view", "settings");
}

pub fn set_view(app: &AppHandle, view: &str) {
    let height = if view == "settings" { 380.0 } else { 180.0 };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_size(LogicalSize::new(320.0, height));
    }
}
