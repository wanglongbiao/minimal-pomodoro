# 极简番茄钟 (Minimal Pomodoro)

[English](README.md) | **简体中文**

Windows 优先的桌面番茄钟，基于 Tauri v2（Rust + 原生 TypeScript/Vite）。中文名「极简番茄钟」，英文名 Minimal Pomodoro；默认按 Windows 系统语言显示（中文系统为中文，其他语言为英文），也可在设置中手动选择语言。代码只使用跨平台 API，macOS / Linux 保留构建路径。

## 功能

- 托盘常驻 + 320×180 无边框迷你窗口；左键托盘显示/隐藏，关闭按钮最小化到任务栏（继续计时；托盘右键菜单仍可彻底隐藏窗口）。
- Windows 任务栏按钮显示当前阶段进度：进行中使用系统强调色（Windows 11 随系统主题，默认蓝），已暂停显示黄色，空闲时清除。
- 标准四轮制：工作 30 分钟 / 短休 5 分钟，每 4 个自然完成的工作阶段后长休 15 分钟。
- 阶段结束规则：工作阶段结束默认自动开始休息（可在设置中关闭）；休息结束（自然结束或跳过）后停在工作阶段，需手动开始。
- 任意阶段可暂停/继续/跳过/重置；跳过工作不计入长休轮次。
- 轮次按本地日期统计：跨过午夜后轮次自动清零，下一轮从第 1 轮开始。
- 全局快捷键：`Ctrl+Alt+P` 开始/暂停/继续，`Ctrl+Alt+Shift+P` 跳过当前阶段，均可在设置中重新录制。
- 阶段开始与切换发送 Windows 系统通知（使用系统默认声音），点击通知显示迷你窗口。
- 单实例运行；设置中可开启开机自启（默认关闭）。
- 设置与窗口位置持久化；计时状态不跨应用重启恢复。
- 语言设置可选「跟随系统 / 中文 / English」；保存后立即切换界面、窗口标题、托盘和后续通知，不重启应用，也不重置正在进行的计时。

## 开发

前置条件：

- Node.js 18+
- Rust stable MSVC 工具链（`rustup default stable-msvc`）
- Visual Studio 2022 Build Tools 的「使用 C++ 的桌面开发」工作负载
- WebView2 运行时（Windows 10 1803+ / Windows 11 已内置）

```powershell
npm install
npm run tauri dev
```

> Windows 开发模式下系统通知会显示为 PowerShell 名称/图标，这是 Tauri 通知插件的已知行为；安装后的应用才显示「极简番茄钟」/ Minimal Pomodoro。点击事件也只在 toast 仍显示在屏幕上时上报。

## 构建

```powershell
npm run tauri build -- --bundles nsis
```

产物位于 `src-tauri\target\release\bundle\nsis\极简番茄钟_0.1.0_x64-setup.exe`，主程序为 `minimal-pomodoro.exe`（`mainBinaryName` 配置）。安装包为当前用户安装（无需管理员权限），未签名，首次运行可能出现 SmartScreen 提示。

## 行为说明

- 计时在 Rust 后端运行，窗口隐藏或最小化时不受 WebView2 后台节流影响。
- 任务栏进度依赖任务栏按钮：窗口被托盘菜单彻底隐藏时进度不可见，重新显示或最小化后恢复。
- 系统睡眠/休眠期间不计时（唤醒后从剩余时间继续），不补发结束通知。
- 专注助手/勿扰模式可能压制通知与声音；如需稳定提醒，请在 Windows 通知设置中允许本应用。
- 计时状态不持久化：退出应用后重新打开会回到「工作 · 30:00」。
- 语言选择保存在 settings.json 中；「跟随系统」会在下次启动时重新读取 Windows 系统语言。
- 开启开机自启后，登录时启动的应用只驻留托盘，不弹出窗口。
- 安装包文件名、安装目录和开始菜单名称固定为「极简番茄钟」；英文系统下应用内窗口标题、托盘、通知会显示 Minimal Pomodoro（Tauri 的 productName 在构建时固定，安装器 UI 支持中英双语）。

## 卸载注意

卸载前请先在设置中关闭「开机自动启动」，避免注册表启动项残留。

## 许可证

[MIT](LICENSE)