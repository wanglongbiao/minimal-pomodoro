use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::i18n;
use crate::timer::{Snapshot, Status};

struct TrayMenu {
    toggle: MenuItem<tauri::Wry>,
    skip: MenuItem<tauri::Wry>,
    settings: MenuItem<tauri::Wry>,
    show_hide: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let lang = i18n::current();
    let toggle = MenuItem::with_id(
        app,
        "toggle",
        lang.button_label(Status::Idle),
        true,
        None::<&str>,
    )?;
    let skip = MenuItem::with_id(app, "skip", lang.menu_skip(), false, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", lang.menu_settings(), true, None::<&str>)?;
    let show_hide = MenuItem::with_id(
        app,
        "show_hide",
        lang.menu_show_hide(),
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", lang.menu_quit(), true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::new(app)?;
    menu.append(&toggle)?;
    menu.append(&skip)?;
    menu.append(&settings)?;
    menu.append(&show_hide)?;
    menu.append(&separator)?;
    menu.append(&quit)?;

    let icon = app
        .default_window_icon()
        .cloned()
        .expect("bundle icon is required for the tray");

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip(lang.app_name())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => crate::toggle_from_menu(app),
            "skip" => crate::skip_from_menu(app),
            "settings" => crate::window::show_settings(app),
            "show_hide" => crate::window::toggle_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::window::toggle_main(tray.app_handle());
            }
        })
        .build(app)?;

    app.manage(TrayMenu {
        toggle,
        skip,
        settings,
        show_hide,
        quit,
    });
    Ok(())
}

pub fn apply_language(app: &AppHandle) {
    let lang = i18n::current();
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.skip.set_text(lang.menu_skip());
        let _ = menu.settings.set_text(lang.menu_settings());
        let _ = menu.show_hide.set_text(lang.menu_show_hide());
        let _ = menu.quit.set_text(lang.menu_quit());
    }
}

pub fn update(app: &AppHandle, snapshot: &Snapshot) {
    let lang = i18n::current();
    if let Some(tray) = app.tray_by_id("main") {
        let tooltip = lang.tooltip(snapshot.phase, snapshot.remaining_secs, snapshot.status);
        let _ = tray.set_tooltip(Some(&tooltip));
    }

    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.toggle.set_text(lang.button_label(snapshot.status));
        let _ = menu.skip.set_enabled(snapshot.status != Status::Idle);
    }
}