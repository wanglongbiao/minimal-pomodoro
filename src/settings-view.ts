import { invoke } from "@tauri-apps/api/core";

import { applyStaticTranslations, setLang, t, type Lang } from "./i18n";

export interface Settings {
  workMinutes: number;
  shortBreakMinutes: number;
  longBreakMinutes: number;
  longBreakInterval: number;
  autoSwitch: boolean;
  primaryShortcut: string;
  skipShortcut: string;
  language: "system" | "zh" | "en";
}

export interface SettingsView {
  settings: Settings;
  autostart: boolean;
}

interface SettingsHooks {
  onBack: () => void;
}

const $ = <T extends HTMLElement>(selector: string): T =>
  document.querySelector<T>(selector) as T;

let bound = false;

function setMessage(text: string, error = false): void {
  const el = $<HTMLElement>("#settings-message");
  el.textContent = text;
  el.classList.toggle("error", error);
}

function fill(view: SettingsView): void {
  const s = view.settings;
  $<HTMLInputElement>("#work-minutes").value = String(s.workMinutes);
  $<HTMLInputElement>("#short-break-minutes").value = String(s.shortBreakMinutes);
  $<HTMLInputElement>("#long-break-minutes").value = String(s.longBreakMinutes);
  $<HTMLInputElement>("#long-break-interval").value = String(s.longBreakInterval);
  $<HTMLInputElement>("#auto-switch").checked = s.autoSwitch;
  $<HTMLInputElement>("#primary-shortcut").value = s.primaryShortcut;
  $<HTMLInputElement>("#skip-shortcut").value = s.skipShortcut;
  $<HTMLSelectElement>("#language").value = s.language;
  $<HTMLInputElement>("#autostart").checked = view.autostart;
}

function readForm(): Settings {
  return {
    workMinutes: Number($<HTMLInputElement>("#work-minutes").value),
    shortBreakMinutes: Number($<HTMLInputElement>("#short-break-minutes").value),
    longBreakMinutes: Number($<HTMLInputElement>("#long-break-minutes").value),
    longBreakInterval: Number($<HTMLInputElement>("#long-break-interval").value),
    autoSwitch: $<HTMLInputElement>("#auto-switch").checked,
    primaryShortcut: $<HTMLInputElement>("#primary-shortcut").value.trim(),
    skipShortcut: $<HTMLInputElement>("#skip-shortcut").value.trim(),
    language: $<HTMLSelectElement>("#language").value as Settings["language"],
  };
}

function keyFromCode(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-2])$/.test(code)) return code;
  if (code === "Space") return "Space";
  return null;
}

function toAccelerator(event: KeyboardEvent): string | null {
  const mods: string[] = [];
  if (event.ctrlKey) mods.push("Ctrl");
  if (event.altKey) mods.push("Alt");
  if (event.shiftKey) mods.push("Shift");
  if (event.metaKey) mods.push("Super");
  if (mods.length === 0) return null;

  const key = keyFromCode(event.code);
  if (!key) return null;
  return [...mods, key].join("+");
}

function bindHotkeyInput(selector: string): void {
  const input = $<HTMLInputElement>(selector);
  let capturing = false;
  let previous = "";

  input.addEventListener("focus", () => {
    previous = input.value;
    capturing = true;
    input.value = t().pressShortcut;
  });

  input.addEventListener("blur", () => {
    if (capturing) {
      capturing = false;
      input.value = previous;
    }
  });

  input.addEventListener("keydown", (event) => {
    if (!capturing) return;

    if (event.key === "Tab") {
      capturing = false;
      input.value = previous;
      return;
    }

    event.preventDefault();
    event.stopPropagation();

    if (event.key === "Escape") {
      capturing = false;
      input.value = previous;
      input.blur();
      return;
    }

    if (["Control", "Alt", "Shift", "Meta"].includes(event.key)) {
      input.value = t().pressShortcut;
      return;
    }

    const accelerator = toAccelerator(event);
    if (!accelerator) {
      input.value = t().hotkeyRequirement;
      return;
    }

    capturing = false;
    input.value = accelerator;
    input.blur();
  });
}

export function bindSettingsForm(hooks: SettingsHooks): void {
  if (bound) return;
  bound = true;

  bindHotkeyInput("#primary-shortcut");
  bindHotkeyInput("#skip-shortcut");

  const form = $<HTMLFormElement>("#settings-form");
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    try {
      const view = await invoke<SettingsView>("save_settings", {
        settings: readForm(),
      });
      const code = await invoke<Lang>("get_language");
      setLang(code);
      applyStaticTranslations();
      fill(view);
      setMessage(t().saved);
    } catch (err) {
      setMessage(String(err), true);
    }
  });

  $<HTMLButtonElement>("#defaults-btn").addEventListener("click", async () => {
    try {
      const defaults = await invoke<Settings>("default_settings");
      fill({
        settings: defaults,
        autostart: $<HTMLInputElement>("#autostart").checked,
      });
      setMessage(t().defaultsFilled);
    } catch (err) {
      setMessage(String(err), true);
    }
  });

  $<HTMLButtonElement>("#back-btn").addEventListener("click", () => {
    hooks.onBack();
  });

  const autostart = $<HTMLInputElement>("#autostart");
  autostart.addEventListener("change", async () => {
    const desired = autostart.checked;
    autostart.disabled = true;
    try {
      const enabled = await invoke<boolean>("set_autostart", {
        enabled: desired,
      });
      autostart.checked = enabled;
      setMessage(enabled ? t().autostartEnabled : t().autostartDisabled);
    } catch (err) {
      autostart.checked = !desired;
      setMessage(String(err), true);
    } finally {
      autostart.disabled = false;
    }
  });
}

export async function refreshSettings(): Promise<void> {
  try {
    const view = await invoke<SettingsView>("get_settings");
    fill(view);
    setMessage("");
  } catch (err) {
    setMessage(String(err), true);
  }
}
