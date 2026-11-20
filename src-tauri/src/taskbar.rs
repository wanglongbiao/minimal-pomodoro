use tauri::window::{ProgressBarState, ProgressBarStatus};
use tauri::{AppHandle, Manager};

use crate::timer::{Snapshot, Status};

pub fn update(app: &AppHandle, snapshot: &Snapshot) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let percent = if snapshot.total_secs == 0 {
        0
    } else {
        snapshot
            .total_secs
            .saturating_sub(snapshot.remaining_secs)
            .saturating_mul(100)
            / snapshot.total_secs
    };

    let (status, progress) = match snapshot.status {
        Status::Idle => (ProgressBarStatus::None, None),
        // Keep a small visible fill so the bar is clearly visible as soon as the timer starts.
        Status::Paused => (ProgressBarStatus::Paused, Some(percent.max(3))),
        Status::Running => (ProgressBarStatus::Normal, Some(percent.max(3))),
    };

    if let Err(err) = window.set_progress_bar(ProgressBarState {
        status: Some(status),
        progress,
    }) {
        eprintln!("更新任务栏进度失败：{err}");
    }
}
