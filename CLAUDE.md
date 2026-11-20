# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目

Windows 优先的桌面番茄钟：Tauri v2（Rust）+ vanilla TypeScript/Vite。中文名「极简番茄钟」，英文名 Minimal Pomodoro；默认跟随 Windows 系统语言（`zh*` → 中文，其它 → 英文），设置中可手动选「跟随系统 / 中文 / English」，保存后运行时切换。代码只使用跨平台 API，macOS / Linux 保留构建路径；本机只在 Windows 上构建与验证。

- Windows 路径：`D:\mist\Documents\code\my-timer`
- WSL 路径：`/mnt/d/mist/Documents/code/my-timer`
- 文档：`README.md` 是英文主文档（GitHub 首页），`README.zh-CN.md` 是中文版；界面截图在 `docs/screenshots/`（英文界面，timer / running / settings）。
- **不要在 WSL 内构建**：WSL 没有 Rust 和 webkit2gtk。所有 cargo / npm 命令都通过 Windows PowerShell 执行。

## 命令

Windows 侧前置：Rust stable-msvc（`%USERPROFILE%\.cargo\bin`）、VS 2022 Build Tools 的 C++ 工作负载 + Windows SDK、WebView2。

在 Windows 项目目录执行：

```powershell
npm install
npm run tauri dev                              # 开发：Vite(1420) + cargo run
npm run build                                  # tsc strict + vite build（没有 ESLint/Prettier）
cargo test --manifest-path src-tauri\Cargo.toml
cargo test --manifest-path src-tauri\Cargo.toml timer::tests::break_end_does_not_auto_start_work
npm run tauri build -- --bundles nsis          # 仅 NSIS，当前用户安装
```

产物：`src-tauri\target\release\bundle\nsis\极简番茄钟_0.1.0_x64-setup.exe`；Cargo 包名与 `tauri.conf.json` 的 `mainBinaryName` 均为 `minimal-pomodoro`，主程序是 `minimal-pomodoro.exe`。

图标源文件：`src-tauri/icons/icon-source.png`（1024×1024 对称几何番茄：红色正圆 + 五角星蒂 + 居中茎）。改图标后运行 `npx tauri icon src-tauri/icons/icon-source.png` 重新生成全套图标；`tomato-source.png` 是旧版写实源图，已不再使用。

从 WSL 驱动时，补 PATH 并调用 Windows 的 cargo：

```bash
PS='/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe'
"$PS" -NoProfile -Command '$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path; Set-Location "D:\mist\Documents\code\my-timer"; & "$env:USERPROFILE\.cargo\bin\cargo.exe" test --manifest-path src-tauri\Cargo.toml'
```

注意：`powershell.exe` 不在 WSL 的 PATH 中；首次测试/编译约数分钟，release LTO 打包约 2–5 分钟。

## 架构

**Rust 是唯一事实来源，前端只渲染快照。** 计时、快捷键、托盘、通知、任务栏进度全部在 Rust；前端不做计时或业务判断。窗口最小化/隐藏时 WebView2 会被节流，把计时放前端会失效。

```
src-tauri/src/
  lib.rs           Builder、插件、setup、命令、每秒 tick、语言初始化、原生窗口标题
  timer.rs         纯状态机（无 Tauri 依赖），Phase/Status/Completion/Snapshot + 主要单测
  settings.rs      Settings 模型、校验、settings.json 读写（错误文案按语言）
  shortcuts.rs     accelerator 校验、启动注册、事务式换绑（失败回滚，错误文案按语言）
  tray.rs          托盘菜单、tooltip、菜单文案同步（按语言）
  notifications.rs 阶段通知（按语言）、Windows 默认声音、通知点击唤起窗口
  taskbar.rs       set_progress_bar（任务栏进度条）
  window.rs        显示/隐藏/最小化/设置视图高度切换
  i18n.rs          中/英文案、系统语言检测（sys-locale）、运行时语言切换（AtomicU8）、菜单/通知/错误文案
src/
  main.ts          按语言渲染、订阅 timer-state、视图切换、invoke 命令
  i18n.ts          前端中/英文案、静态文本/标题/占位符替换
  settings-view.ts 设置表单、快捷键录制、自启开关、语言下拉框（文案来自 i18n）
```

数据流：UI 按钮 / 全局快捷键 / 托盘菜单 → 同一个 `*_impl` 修改 `AppState` → `push_state` 同时 emit `timer-state`、更新托盘和任务栏。每秒 tick 由 `tokio::time::interval` + `MissedTickBehavior::Skip` 驱动。

前端命令：`get_snapshot`、`get_language`、`toggle_timer`、`skip_phase`、`reset_cycle`、`get_settings`、`default_settings`、`save_settings`、`set_autostart`、`set_view`、`minimize_window`。
事件：`timer-state`（快照）、`show-view`（托盘「设置」）。

## 计时规则（改动前先读 timer.rs 测试）

- 阶段：`Work | ShortBreak | LongBreak`；状态：`Idle | Running | Paused`。
- 工作自然结束：轮次 +1；达到 `long_break_interval` 进入长休并清零轮次，否则短休；`auto_switch` 决定是否自动开始休息。
- 工作被跳过：立即进入短休（Running），**不计入**轮次。
- 休息（自然结束或跳过）→ 下一工作阶段一律 `Idle`，绝不自动开始。
- 重置：Work/Idle、轮次 0、完整工作时长。
- 修改时长：Idle 时立即更新剩余；Running/Paused 时下一阶段生效。
- 轮次按本地日期统计：`Timer::roll_day(today)` 在每秒 tick 中检查，本地日期变化时把 `completed_work_rounds` 清零（长休计数重新从第 1 轮开始）。日期来自 `chrono::Local`，不持久化。
- 计时不跨重启恢复；系统睡眠期间视为暂停（interval Skip 不会补发 tick）。
- 设置项 `autoSwitch` 现在只影响「工作→休息」，界面标签为「工作结束后自动开始休息」。

## 窗口 / 托盘 / 任务栏

- 窗口 320×180，无边框透明、不可缩放；config `visible:false`，setup 中显示，`--autostart` 时保持隐藏。启动时按 `settings.language.resolve()` 设置原生窗口标题（极简番茄钟 / Minimal Pomodoro）；HTML title、header 和设置标签由前端 `src/i18n.ts` 替换。语言在设置中切换时，Rust 侧更新窗口标题/托盘，前端保存后更新静态文案。
- 关闭按钮与 Alt+F4（CloseRequested）都是**最小化到任务栏**（不是隐藏）；托盘菜单「显示/隐藏窗口」仍可彻底隐藏。
- 任务栏进度依赖任务栏按钮：**不要重新加 `skipTaskbar`，不要把关闭改回隐藏**（隐藏后没有按钮，也就没有进度）。
- 进度用 `ProgressBarStatus::Normal`（Windows 11 显示系统强调色，非固定绿色）和 `Paused`（黄色），空闲时清除。运行/暂停时进度有 **3% 下限**：30 分钟阶段前 17 秒真实进度为 0%，Windows 不绘制 0%，看起来像没出现；不要随意改成 0/1%。
- 曾尝试自绘 overlay 圆环（`set_overlay_icon`），在本机 Windows 11 任务栏不显示，已移除；不要未经实测重新引入。
- 设置视图会把窗口改为 320×380，Esc 返回计时视图；窗口位置由 window-state 插件只恢复 POSITION。
- 托盘左键显隐；菜单：开始/暂停、跳过、设置、显示/隐藏窗口、退出；tooltip 显示阶段 + 剩余时间。
- 单实例插件必须最先注册；二次启动唤起已有窗口。`--autostart` 参数由 autostart 插件传入。

## 设置 / 快捷键 / 通知

- 设置 JSON：`%APPDATA%\com.longbiao.tomatoclock\settings.json`；字段使用 serde camelCase；缺字段或损坏 JSON 回退默认。校验范围：工作 1–180、短休 1–60、长休 1–120 分钟、长休间隔 1–12 轮。`language` 为 `system | zh | en`，默认 `system`。
- 保存是事务式：校验 → 注册新快捷键（失败回滚旧组合）→ 写 JSON（失败回滚快捷键）→ 应用到 Timer。开机自启是独立命令，状态以 OS 为准。
- 语言在保存成功后解析并应用：`settings.language.resolve()` → `i18n::set_current`，更新原生窗口标题和托盘菜单文案；`push_state` 刷新 tooltip/菜单按钮。前端保存后重新调用 `get_language`、`setLang`、`applyStaticTranslations` 并重新填充设置表单；不会重启应用或重置计时。校验/注册错误使用保存前的当前语言。
- 快捷键必须含 Ctrl/Alt/Shift/Win 修饰键；默认 `Ctrl+Alt+P` / `Ctrl+Alt+Shift+P`；冲突靠注册失败检测。
- 通知由 Rust 插件发送；阶段切换发**合并的一条**通知；Windows 必须显式 `.sound("Default")`，否则 toast 静音；休息结束文案为「…结束 · 工作待开始」（英文为 “… finished · Work ready to start”）。通知标题使用当前语言的应用名。
- 所有用户可见文案（托盘、通知、设置校验/快捷键/自启错误、窗口标题）都走 `i18n.rs`；前端静态文案走 `src/i18n.ts`。启动语言由 `settings.language` 解析（`system` → `sys-locale`；`zh`/`en` 强制），保存设置时可在运行中切换（`i18n::set_current`）。
- `identifier` 固定为 `com.longbiao.tomatoclock`：改名不影响设置文件、AUMID 或通知归属，不要随意修改。
- dev 模式通知显示 PowerShell 名称/图标，安装版才显示「极简番茄钟」/ Minimal Pomodoro；点击只在 toast 仍可见时上报。
- 所有插件只在 Rust 侧调用；`src-tauri/capabilities/default.json` 只有 `core:default`。若以后从 JS 调用插件 API，需要补对应权限标识符；当前 npm 侧没有插件包。

## 测试 / 验收

- `cargo test` 覆盖 timer / settings / shortcuts，当前 30 项；无前端测试，也没有 lint 脚本。
- 改计时语义时同步更新 timer.rs 测试、README 行为说明、设置标签（如 autoSwitch）。
- 通知归属、托盘、全局热键、单实例、自启、任务栏进度需要在**安装版**验证；`tauri dev` 只能验证基本 UI/计时（通知显示 PowerShell）。
- 英文界面可直接在设置里切到 English 验证；保存后界面、窗口标题、托盘和后续通知应立即切换，且不影响正在进行的计时。切回「跟随系统」后，中文系统应恢复中文。
- 打包使用 productName「极简番茄钟」+ NSIS `SimpChinese`/`English`；安装文件名、安装目录和开始菜单名称固定为中文，英文系统仅应用内窗口标题/托盘/通知/界面为英文。未签名，首次运行可能出现 SmartScreen 提示。
