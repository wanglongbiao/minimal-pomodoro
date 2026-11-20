export type Lang = "zh" | "en";

export interface Messages {
  appName: string;
  settingsTitle: string;
  minimizeTitle: string;
  phaseWork: string;
  phaseShort: string;
  phaseLong: string;
  round: (current: number, total: number) => string;
  shortBreakMeta: string;
  longBreakMeta: string;
  pausedSuffix: string;
  start: string;
  pause: string;
  resume: string;
  skip: string;
  reset: string;
  workMinutes: string;
  shortBreakMinutes: string;
  longBreakMinutes: string;
  longBreakInterval: string;
  language: string;
  followSystem: string;
  autoSwitch: string;
  primaryShortcut: string;
  skipShortcut: string;
  autostart: string;
  save: string;
  restoreDefaults: string;
  back: string;
  shortcutPlaceholder: string;
  pressShortcut: string;
  hotkeyRequirement: string;
  saved: string;
  defaultsFilled: string;
  autostartEnabled: string;
  autostartDisabled: string;
}

const zh: Messages = {
  appName: "极简番茄钟",
  settingsTitle: "设置",
  minimizeTitle: "最小化到任务栏",
  phaseWork: "工作",
  phaseShort: "短休",
  phaseLong: "长休",
  round: (current, total) => `第 ${current} / ${total} 轮`,
  shortBreakMeta: "短暂休息",
  longBreakMeta: "长休息",
  pausedSuffix: "已暂停",
  start: "开始",
  pause: "暂停",
  resume: "继续",
  skip: "跳过",
  reset: "重置",
  workMinutes: "工作（分钟）",
  shortBreakMinutes: "短休（分钟）",
  longBreakMinutes: "长休（分钟）",
  longBreakInterval: "长休间隔（轮）",
  language: "语言",
  followSystem: "跟随系统",
  autoSwitch: "工作结束后自动开始休息",
  primaryShortcut: "开始/暂停快捷键",
  skipShortcut: "跳过快捷键",
  autostart: "开机自动启动",
  save: "保存",
  restoreDefaults: "恢复默认",
  back: "返回",
  shortcutPlaceholder: "点击后按组合键",
  pressShortcut: "请按组合键…",
  hotkeyRequirement: "需要 Ctrl/Alt/Shift/Win + 字母、数字或 F1–F12",
  saved: "已保存",
  defaultsFilled: "已填入默认值，点击保存生效",
  autostartEnabled: "已开启开机自启",
  autostartDisabled: "已关闭开机自启",
};

const en: Messages = {
  appName: "Minimal Pomodoro",
  settingsTitle: "Settings",
  minimizeTitle: "Minimize to taskbar",
  phaseWork: "Work",
  phaseShort: "Short break",
  phaseLong: "Long break",
  round: (current, total) => `Round ${current} / ${total}`,
  shortBreakMeta: "Short break",
  longBreakMeta: "Long break",
  pausedSuffix: "Paused",
  start: "Start",
  pause: "Pause",
  resume: "Resume",
  skip: "Skip",
  reset: "Reset",
  workMinutes: "Work (minutes)",
  shortBreakMinutes: "Short break (minutes)",
  longBreakMinutes: "Long break (minutes)",
  longBreakInterval: "Long break interval (rounds)",
  language: "Language",
  followSystem: "Follow system",
  autoSwitch: "Auto-start break after work",
  primaryShortcut: "Start/pause shortcut",
  skipShortcut: "Skip shortcut",
  autostart: "Launch at login",
  save: "Save",
  restoreDefaults: "Restore defaults",
  back: "Back",
  shortcutPlaceholder: "Click, then press a shortcut",
  pressShortcut: "Press a shortcut…",
  hotkeyRequirement: "Requires Ctrl/Alt/Shift/Win plus a letter, digit, or F1–F12",
  saved: "Saved",
  defaultsFilled: "Defaults filled in; click Save to apply",
  autostartEnabled: "Autostart enabled",
  autostartDisabled: "Autostart disabled",
};

const messages: Record<Lang, Messages> = { zh, en };

let lang: Lang = "zh";

export function setLang(next: Lang): void {
  lang = next;
  document.documentElement.lang = next === "zh" ? "zh-CN" : "en";
  document.title = messages[next].appName;
}

export function t(): Messages {
  return messages[lang];
}

export function applyStaticTranslations(): void {
  const text = (key: string): string | undefined => {
    const value = t()[key as keyof Messages];
    return typeof value === "string" ? value : undefined;
  };

  document.querySelectorAll<HTMLElement>("[data-i18n]").forEach((el) => {
    const value = text(el.dataset.i18n ?? "");
    if (value !== undefined) el.textContent = value;
  });

  document.querySelectorAll<HTMLElement>("[data-i18n-title]").forEach((el) => {
    const value = text(el.dataset.i18nTitle ?? "");
    if (value !== undefined) el.title = value;
  });

  document.querySelectorAll<HTMLElement>("[data-i18n-aria]").forEach((el) => {
    const value = text(el.dataset.i18nAria ?? "");
    if (value !== undefined) el.setAttribute("aria-label", value);
  });

  document.querySelectorAll<HTMLInputElement>("[data-i18n-placeholder]").forEach((el) => {
    const value = text(el.dataset.i18nPlaceholder ?? "");
    if (value !== undefined) el.placeholder = value;
  });
}