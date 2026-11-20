# Minimal Pomodoro

A tiny, distraction-free Pomodoro timer that lives in the system tray. Built with **Tauri v2** (Rust backend + vanilla TypeScript frontend). Windows-first, with the code kept portable to macOS and Linux.

**English** | [简体中文](README.zh-CN.md)

<p align="center">
  <img src="docs/screenshots/timer.png" width="300" alt="Timer view">
  <img src="docs/screenshots/running.png" width="300" alt="Timer running">
</p>

## Features

- **Tray-first mini window** — 320×180, borderless and transparent. Left-click the tray icon to show/hide; closing the window minimizes it to the taskbar so the countdown keeps running.
- **Standard Pomodoro cycle** — 30 min work / 5 min short break, with a 15 min long break every 4 completed work rounds.
- **Sensible transitions** — when work ends, the break starts automatically (optional). When a break ends, work waits for you to start it manually. Skipped work does not count toward the long-break cycle.
- **Per-day rounds** — crossing local midnight resets the round counter, so the next completed work phase is round 1 again.
- **Pause / resume / skip / reset** at any time.
- **Global shortcuts** — `Ctrl+Alt+P` start/pause/resume, `Ctrl+Alt+Shift+P` skip. Both are remappable by capturing a new key combination in Settings; a conflicting shortcut is rejected and the old one is kept.
- **Native notifications** — one merged notification per phase change, using the Windows default sound. Clicking the toast brings the window back.
- **Taskbar progress** — the current phase shows as a progress bar on the taskbar button (system accent color while running, yellow while paused).
- **Single instance** — launching it again just shows the existing window.
- **Launch at login** — optional, off by default.
- **Bilingual UI** — follows the Windows system language by default (`zh*` → Chinese, everything else → English). The language can be switched in Settings at runtime, with no restart and no effect on a running timer.
- **Persistent settings and window position**; timer state is intentionally not persisted across restarts.

## Screenshots

Settings (English):

<p align="center">
  <img src="docs/screenshots/settings.png" width="300" alt="Settings">
</p>

## Requirements

- Windows 10/11 (WebView2 is included on Windows 11)
- Node.js 18+
- Rust stable MSVC toolchain (`rustup default stable-msvc`)
- Visual Studio 2022 Build Tools with the **Desktop development with C++** workload

## Development

```powershell
npm install
npm run tauri dev
```

> In dev mode Windows notifications appear under the PowerShell name/icon — this is a known Tauri behavior. The installed app shows **Minimal Pomodoro**.

## Build

```powershell
npm run tauri build -- --bundles nsis
```

Outputs:

- Installer: `src-tauri\target\release\bundle\nsis\极简番茄钟_0.1.0_x64-setup.exe`
- Main binary: `minimal-pomodoro.exe`

The NSIS installer is per-user (no admin rights required) and unsigned, so SmartScreen may warn on first launch.

## Behavior notes

- The countdown runs in the Rust backend, so it keeps running while the window is hidden or minimized (WebView2 throttles background pages, so the timer never lives in the frontend).
- Taskbar progress needs the taskbar button. If the window is fully hidden from the tray menu, the progress bar is not visible.
- System sleep/hibernation pauses the timer; there are no catch-up notifications on wake.
- Focus Assist / Do Not Disturb may suppress toasts and sounds. Allow notifications for the app in Windows settings if they don't appear.
- Timer state is not persisted: restarting the app always starts a fresh 30:00 work round.
- The language is stored in `settings.json`. "Follow system" re-reads the Windows language on the next launch.
- Launch at login starts the app minimized to the tray.
- The installer filename, install folder, and Start Menu shortcut use the Chinese product name 极简番茄钟 (Tauri's `productName` is fixed at build time). The in-app window title, tray menu, notifications, and UI follow the selected language.

## Known limitations

- Not code-signed.
- Notification clicks are only reported while the toast is still on screen; clicking from the notification center may not work.
- macOS and Linux are kept buildable in the code, but are not tested or packaged.

## Uninstall

Turn off **Launch at login** in Settings before uninstalling, to avoid a leftover Run registry entry.

## License

[MIT](LICENSE)