use std::str::FromStr;
use std::sync::Mutex;

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutPair {
    pub primary: Shortcut,
    pub skip: Shortcut,
}

fn has_modifier(accelerator: &str) -> bool {
    accelerator
        .split('+')
        .map(|part| part.trim().to_ascii_lowercase())
        .any(|part| {
            matches!(
                part.as_str(),
                "ctrl"
                    | "control"
                    | "alt"
                    | "option"
                    | "shift"
                    | "super"
                    | "meta"
                    | "cmd"
                    | "command"
                    | "commandorcontrol"
                    | "cmdorctrl"
            )
        })
}

impl ShortcutPair {
    pub fn parse(primary: &str, skip: &str, lang: Lang) -> Result<Self, String> {
        if !has_modifier(primary) {
            return Err(lang.err_modifier(true).to_string());
        }
        if !has_modifier(skip) {
            return Err(lang.err_modifier(false).to_string());
        }

        let primary = Shortcut::from_str(primary.trim())
            .map_err(|_| lang.err_unrecognized(true, primary))?;
        let skip = Shortcut::from_str(skip.trim())
            .map_err(|_| lang.err_unrecognized(false, skip))?;

        if primary == skip {
            return Err(lang.err_shortcuts_same().to_string());
        }

        Ok(Self { primary, skip })
    }
}

fn restore(app: &AppHandle, pair: ShortcutPair) {
    let gs = app.global_shortcut();
    let _ = gs.register(pair.primary);
    let _ = gs.register(pair.skip);
}

pub fn register_startup(app: &AppHandle, pair: &ShortcutPair, lang: Lang) -> Result<(), String> {
    let gs = app.global_shortcut();
    gs.register(pair.primary)
        .map_err(|e| lang.err_register(true, &e.to_string()))?;
    gs.register(pair.skip)
        .map_err(|e| lang.err_register(false, &e.to_string()))?;
    Ok(())
}

pub fn apply_pair(
    app: &AppHandle,
    state: &Mutex<ShortcutPair>,
    new_pair: ShortcutPair,
    lang: Lang,
) -> Result<(), String> {
    let mut current = state
        .lock()
        .map_err(|_| lang.err_shortcut_state().to_string())?;
    if *current == new_pair {
        return Ok(());
    }

    let old_pair = *current;
    let gs = app.global_shortcut();
    let _ = gs.unregister(old_pair.primary);
    let _ = gs.unregister(old_pair.skip);

    if let Err(err) = gs.register(new_pair.primary) {
        restore(app, old_pair);
        return Err(lang.err_register(true, &err.to_string()));
    }
    if let Err(err) = gs.register(new_pair.skip) {
        let _ = gs.unregister(new_pair.primary);
        restore(app, old_pair);
        return Err(lang.err_register(false, &err.to_string()));
    }

    *current = new_pair;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_shortcuts() {
        let pair = ShortcutPair::parse("Ctrl+Alt+P", "Ctrl+Alt+Shift+P", Lang::Zh);
        assert!(pair.is_ok());
    }

    #[test]
    fn rejects_missing_modifier() {
        assert!(ShortcutPair::parse("P", "Ctrl+Alt+Shift+P", Lang::Zh).is_err());
        assert!(ShortcutPair::parse("Ctrl+Alt+P", "F5", Lang::Zh).is_err());
    }

    #[test]
    fn rejects_identical_shortcuts() {
        assert!(ShortcutPair::parse("Ctrl+Alt+P", "Ctrl+Alt+P", Lang::Zh).is_err());
    }

    #[test]
    fn rejects_unparseable_shortcut() {
        assert!(ShortcutPair::parse("Ctrl+Alt+NotAKey", "Ctrl+Alt+Shift+P", Lang::Zh).is_err());
    }
}
