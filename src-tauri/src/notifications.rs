use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::i18n;
use crate::timer::{Completion, Phase};

pub fn register_click_handler(app: &AppHandle) {
    let handle = app.clone();
    if let Err(err) = app.notification().on_action(move |_| {
        crate::window::show_main(&handle);
    }) {
        eprintln!("Failed to register notification click handler: {err}");
    }
}

pub fn notify_start(app: &AppHandle, phase: Phase, total_secs: u64) {
    let lang = i18n::current();
    show(app, lang.notification_start(phase, total_secs));
}

pub fn notify_completion(app: &AppHandle, completion: &Completion, next_total_secs: u64) {
    let lang = i18n::current();
    show(app, lang.notification_completion(completion, next_total_secs));
}

fn show(app: &AppHandle, body: String) {
    let mut builder = app
        .notification()
        .builder()
        .title(i18n::current().app_name())
        .body(body);

    // Windows toasts are silent unless a sound is specified.
    #[cfg(target_os = "windows")]
    {
        builder = builder.sound("Default");
    }

    if let Err(err) = builder.show() {
        eprintln!("Failed to send notification: {err}");
    }
}