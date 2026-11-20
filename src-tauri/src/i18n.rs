use std::sync::atomic::{AtomicU8, Ordering};

use crate::timer::{format_mmss, Completion, Phase, Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn detect() -> Lang {
    let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    if locale.starts_with("zh") {
        Lang::Zh
    } else {
        Lang::En
    }
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Zh,
        2 => Lang::En,
        _ => {
            let lang = detect();
            set_current(lang);
            lang
        }
    }
}

pub fn set_current(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::Zh => 1,
            Lang::En => 2,
        },
        Ordering::Relaxed,
    );
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
        }
    }

    pub fn app_name(self) -> &'static str {
        match self {
            Lang::Zh => "极简番茄钟",
            Lang::En => "Minimal Pomodoro",
        }
    }

    pub fn phase_name(self, phase: Phase) -> &'static str {
        match (self, phase) {
            (Lang::Zh, Phase::Work) => "工作",
            (Lang::Zh, Phase::ShortBreak) => "短休",
            (Lang::Zh, Phase::LongBreak) => "长休",
            (Lang::En, Phase::Work) => "Work",
            (Lang::En, Phase::ShortBreak) => "Short break",
            (Lang::En, Phase::LongBreak) => "Long break",
        }
    }

    pub fn button_label(self, status: Status) -> &'static str {
        match (self, status) {
            (Lang::Zh, Status::Idle) => "开始",
            (Lang::Zh, Status::Running) => "暂停",
            (Lang::Zh, Status::Paused) => "继续",
            (Lang::En, Status::Idle) => "Start",
            (Lang::En, Status::Running) => "Pause",
            (Lang::En, Status::Paused) => "Resume",
        }
    }

    pub fn tooltip(self, phase: Phase, remaining_secs: u64, status: Status) -> String {
        let mut text = format!(
            "{} · {} {}",
            self.app_name(),
            self.phase_name(phase),
            format_mmss(remaining_secs)
        );
        if status == Status::Paused {
            text.push_str(match self {
                Lang::Zh => "（已暂停）",
                Lang::En => " (paused)",
            });
        }
        text
    }

    pub fn notification_start(self, phase: Phase, secs: u64) -> String {
        match self {
            Lang::Zh => format!("{}开始 · {}", self.phase_name(phase), format_mmss(secs)),
            Lang::En => format!("{} started · {}", self.phase_name(phase), format_mmss(secs)),
        }
    }

    pub fn notification_completion(self, completion: &Completion, next_secs: u64) -> String {
        if completion.auto_started {
            match self {
                Lang::Zh => format!(
                    "{}结束 · {}开始 · {}",
                    self.phase_name(completion.from),
                    self.phase_name(completion.to),
                    format_mmss(next_secs)
                ),
                Lang::En => format!(
                    "{} finished · {} started · {}",
                    self.phase_name(completion.from),
                    self.phase_name(completion.to),
                    format_mmss(next_secs)
                ),
            }
        } else if matches!(completion.from, Phase::ShortBreak | Phase::LongBreak) {
            match self {
                Lang::Zh => format!("{}结束 · 工作待开始", self.phase_name(completion.from)),
                Lang::En => format!(
                    "{} finished · Work ready to start",
                    self.phase_name(completion.from)
                ),
            }
        } else {
            match self {
                Lang::Zh => format!("{}结束 · 已暂停", self.phase_name(completion.from)),
                Lang::En => format!("{} finished · Paused", self.phase_name(completion.from)),
            }
        }
    }

    pub fn menu_skip(self) -> &'static str {
        match self {
            Lang::Zh => "跳过",
            Lang::En => "Skip",
        }
    }

    pub fn menu_settings(self) -> &'static str {
        match self {
            Lang::Zh => "设置",
            Lang::En => "Settings",
        }
    }

    pub fn menu_show_hide(self) -> &'static str {
        match self {
            Lang::Zh => "显示/隐藏窗口",
            Lang::En => "Show/Hide window",
        }
    }

    pub fn menu_quit(self) -> &'static str {
        match self {
            Lang::Zh => "退出",
            Lang::En => "Quit",
        }
    }

    pub fn err_work_range(self) -> &'static str {
        match self {
            Lang::Zh => "工作时长需在 1–180 分钟之间",
            Lang::En => "Work duration must be between 1 and 180 minutes.",
        }
    }

    pub fn err_short_break_range(self) -> &'static str {
        match self {
            Lang::Zh => "短休时长需在 1–60 分钟之间",
            Lang::En => "Short break must be between 1 and 60 minutes.",
        }
    }

    pub fn err_long_break_range(self) -> &'static str {
        match self {
            Lang::Zh => "长休时长需在 1–120 分钟之间",
            Lang::En => "Long break must be between 1 and 120 minutes.",
        }
    }

    pub fn err_interval_range(self) -> &'static str {
        match self {
            Lang::Zh => "长休间隔需在 1–12 轮之间",
            Lang::En => "Long break interval must be between 1 and 12 rounds.",
        }
    }

    pub fn err_shortcuts_empty(self) -> &'static str {
        match self {
            Lang::Zh => "快捷键不能为空",
            Lang::En => "Shortcuts cannot be empty.",
        }
    }

    pub fn err_shortcuts_same(self) -> &'static str {
        match self {
            Lang::Zh => "主快捷键和跳过快捷键不能相同",
            Lang::En => "Primary and skip shortcuts must differ.",
        }
    }

    pub fn err_modifier(self, primary: bool) -> &'static str {
        match (self, primary) {
            (Lang::Zh, true) => "主快捷键至少需要 Ctrl、Alt、Shift 或 Win 修饰键",
            (Lang::Zh, false) => "跳过快捷键至少需要 Ctrl、Alt、Shift 或 Win 修饰键",
            (Lang::En, true) => {
                "The primary shortcut needs at least one of Ctrl, Alt, Shift, or Win."
            }
            (Lang::En, false) => {
                "The skip shortcut needs at least one of Ctrl, Alt, Shift, or Win."
            }
        }
    }

    pub fn err_unrecognized(self, primary: bool, value: &str) -> String {
        match (self, primary) {
            (Lang::Zh, true) => format!("无法识别主快捷键：{value}"),
            (Lang::Zh, false) => format!("无法识别跳过快捷键：{value}"),
            (Lang::En, true) => format!("Unrecognized primary shortcut: {value}"),
            (Lang::En, false) => format!("Unrecognized skip shortcut: {value}"),
        }
    }

    pub fn err_register(self, primary: bool, err: &str) -> String {
        match (self, primary) {
            (Lang::Zh, true) => format!("主快捷键注册失败（可能被其他程序占用）：{err}"),
            (Lang::Zh, false) => format!("跳过快捷键注册失败（可能被其他程序占用）：{err}"),
            (Lang::En, true) => {
                format!("Failed to register the primary shortcut (possibly in use): {err}")
            }
            (Lang::En, false) => {
                format!("Failed to register the skip shortcut (possibly in use): {err}")
            }
        }
    }

    pub fn err_config_dir(self, err: &str) -> String {
        match self {
            Lang::Zh => format!("无法定位配置目录：{err}"),
            Lang::En => format!("Could not locate the config directory: {err}"),
        }
    }

    pub fn err_create_config_dir(self, err: &str) -> String {
        match self {
            Lang::Zh => format!("创建配置目录失败：{err}"),
            Lang::En => format!("Failed to create the config directory: {err}"),
        }
    }

    pub fn err_serialize_settings(self, err: &str) -> String {
        match self {
            Lang::Zh => format!("序列化设置失败：{err}"),
            Lang::En => format!("Failed to serialize settings: {err}"),
        }
    }

    pub fn err_save_settings(self, err: &str) -> String {
        match self {
            Lang::Zh => format!("保存设置失败：{err}"),
            Lang::En => format!("Failed to save settings: {err}"),
        }
    }

    pub fn err_shortcut_state(self) -> &'static str {
        match self {
            Lang::Zh => "快捷键状态不可用",
            Lang::En => "Shortcut state unavailable",
        }
    }

    pub fn err_timer_state(self) -> &'static str {
        match self {
            Lang::Zh => "计时状态不可用",
            Lang::En => "Timer state unavailable",
        }
    }

    pub fn err_autostart(self, enable: bool, err: &str) -> String {
        match (self, enable) {
            (Lang::Zh, true) => format!("开启开机自启失败：{err}"),
            (Lang::Zh, false) => format!("关闭开机自启失败：{err}"),
            (Lang::En, true) => format!("Failed to enable autostart: {err}"),
            (Lang::En, false) => format!("Failed to disable autostart: {err}"),
        }
    }
}