mod i18n;
mod notifications;
mod settings;
mod shortcuts;
mod taskbar;
mod timer;
mod tray;
mod window;

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_global_shortcut::ShortcutState;

use crate::settings::Settings;
use crate::shortcuts::ShortcutPair;
use crate::timer::{Snapshot, Timer};

struct Core {
    timer: Timer,
    settings: Settings,
}

struct AppState(Mutex<Core>);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    settings: Settings,
    autostart: bool,
}

fn push_state(app: &AppHandle, snapshot: &Snapshot) {
    let _ = app.emit("timer-state", snapshot);
    tray::update(app, snapshot);
    taskbar::update(app, snapshot);
}

fn toggle_timer_impl(app: &AppHandle) -> Snapshot {
    let (snapshot, started) = {
        let state = app.state::<AppState>();
        let mut core = state.0.lock().unwrap();
        let started = core.timer.toggle();
        (core.timer.snapshot(), started)
    };

    if started {
        notifications::notify_start(app, snapshot.phase, snapshot.total_secs);
    }
    push_state(app, &snapshot);
    snapshot
}

fn skip_phase_impl(app: &AppHandle) -> Snapshot {
    let snapshot = {
        let state = app.state::<AppState>();
        let mut core = state.0.lock().unwrap();
        core.timer.skip();
        core.timer.snapshot()
    };
    push_state(app, &snapshot);
    snapshot
}

fn reset_cycle_impl(app: &AppHandle) -> Snapshot {
    let snapshot = {
        let state = app.state::<AppState>();
        let mut core = state.0.lock().unwrap();
        core.timer.reset();
        core.timer.snapshot()
    };
    push_state(app, &snapshot);
    snapshot
}

fn tick_impl(app: &AppHandle) {
    let today = chrono::Local::now().date_naive();
    let (snapshot, completion) = {
        let state = app.state::<AppState>();
        let mut core = state.0.lock().unwrap();
        core.timer.roll_day(today);
        let completion = core.timer.tick();
        (core.timer.snapshot(), completion)
    };

    if let Some(completion) = completion {
        notifications::notify_completion(app, &completion, snapshot.total_secs);
    }
    push_state(app, &snapshot);
}

pub(crate) fn toggle_from_menu(app: &AppHandle) {
    toggle_timer_impl(app);
}

pub(crate) fn skip_from_menu(app: &AppHandle) {
    skip_phase_impl(app);
}

#[tauri::command]
fn get_snapshot(state: State<AppState>) -> Snapshot {
    state.0.lock().unwrap().timer.snapshot()
}

#[tauri::command]
fn get_language() -> String {
    i18n::current().code().to_string()
}

#[tauri::command]
fn toggle_timer(app: AppHandle) -> Snapshot {
    toggle_timer_impl(&app)
}

#[tauri::command]
fn skip_phase(app: AppHandle) -> Snapshot {
    skip_phase_impl(&app)
}

#[tauri::command]
fn reset_cycle(app: AppHandle) -> Snapshot {
    reset_cycle_impl(&app)
}

#[tauri::command]
fn get_settings(app: AppHandle, state: State<AppState>) -> SettingsView {
    let settings = state.0.lock().unwrap().settings.clone();
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);
    SettingsView { settings, autostart }
}

#[tauri::command]
fn default_settings() -> Settings {
    Settings::default()
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<AppState>,
    settings: Settings,
) -> Result<SettingsView, String> {
    let old_lang = i18n::current();
    settings.validate(old_lang)?;

    let new_pair =
        ShortcutPair::parse(&settings.primary_shortcut, &settings.skip_shortcut, old_lang)?;
    let pair_state = app.state::<Mutex<ShortcutPair>>();
    let old_pair = *pair_state
        .lock()
        .map_err(|_| old_lang.err_shortcut_state().to_string())?;
    let pair_changed = old_pair != new_pair;

    if pair_changed {
        shortcuts::apply_pair(&app, pair_state.inner(), new_pair, old_lang)?;
    }

    if let Err(err) = settings::save(&app, &settings, old_lang) {
        if pair_changed {
            let _ = shortcuts::apply_pair(&app, pair_state.inner(), old_pair, old_lang);
        }
        return Err(err);
    }

    let snapshot = {
        let mut core = state
            .0
            .lock()
            .map_err(|_| old_lang.err_timer_state().to_string())?;
        core.settings = settings.clone();
        core.timer.apply_settings(settings.clone());
        core.timer.snapshot()
    };

    let new_lang = settings.language.resolve();
    if new_lang != old_lang {
        i18n::set_current(new_lang);
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.set_title(new_lang.app_name());
        }
        tray::apply_language(&app);
    }
    push_state(&app, &snapshot);

    Ok(get_settings(app, state))
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let lang = i18n::current();
    let manager = app.autolaunch();
    if enabled {
        manager
            .enable()
            .map_err(|e| lang.err_autostart(true, &e.to_string()))?;
    } else {
        manager
            .disable()
            .map_err(|e| lang.err_autostart(false, &e.to_string()))?;
    }
    Ok(manager.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
fn set_view(app: AppHandle, view: String) {
    window::set_view(&app, &view);
}

#[tauri::command]
fn minimize_window(app: AppHandle) {
    window::minimize_main(&app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }));
    }

    builder
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(tauri_plugin_window_state::StateFlags::POSITION)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let Some(pair_state) = app.try_state::<Mutex<ShortcutPair>>() else {
                        return;
                    };
                    let Ok(pair) = pair_state.lock().map(|pair| *pair) else {
                        return;
                    };
                    if shortcut == &pair.primary {
                        toggle_timer_impl(app);
                    } else if shortcut == &pair.skip {
                        skip_phase_impl(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();
            let settings = settings::load(&handle);
            let lang = settings.language.resolve();
            i18n::set_current(lang);

            app.manage(AppState(Mutex::new(Core {
                timer: Timer::new(&settings),
                settings: settings.clone(),
            })));

            let pair = ShortcutPair::parse(
                &settings.primary_shortcut,
                &settings.skip_shortcut,
                lang,
            )
            .unwrap_or_else(|_| {
                ShortcutPair::parse("Ctrl+Alt+P", "Ctrl+Alt+Shift+P", lang)
                    .expect("default shortcuts must be valid")
            });
            app.manage(Mutex::new(pair));
            if let Err(err) = shortcuts::register_startup(&handle, &pair, lang) {
                eprintln!("{err}");
            }

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title(lang.app_name());
            }

            tray::create(&handle)?;
            notifications::register_click_handler(&handle);

            if std::env::args().any(|arg| arg == "--autostart") {
                window::hide_main(&handle);
            } else {
                window::show_main(&handle);
            }

            let snapshot = app.state::<AppState>().0.lock().unwrap().timer.snapshot();
            push_state(&handle, &snapshot);

            let tick_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(1));
                interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    interval.tick().await;
                    tick_impl(&tick_handle);
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.minimize();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_language,
            toggle_timer,
            skip_phase,
            reset_cycle,
            get_settings,
            default_settings,
            save_settings,
            set_autostart,
            set_view,
            minimize_window
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
