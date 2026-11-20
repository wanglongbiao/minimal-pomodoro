use chrono::{Local, NaiveDate};
use serde::Serialize;

use crate::settings::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Idle,
    Running,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub from: Phase,
    pub to: Phase,
    pub auto_started: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub phase: Phase,
    pub status: Status,
    pub remaining_secs: u64,
    pub total_secs: u64,
    pub completed_work_rounds: u32,
    pub long_break_interval: u32,
    pub auto_switch: bool,
}

#[derive(Debug, Clone)]
pub struct Timer {
    pub phase: Phase,
    pub status: Status,
    pub remaining_secs: u64,
    pub total_secs: u64,
    pub completed_work_rounds: u32,
    settings: Settings,
    day: NaiveDate,
}

pub fn phase_secs(settings: &Settings, phase: Phase) -> u64 {
    let minutes = match phase {
        Phase::Work => settings.work_minutes,
        Phase::ShortBreak => settings.short_break_minutes,
        Phase::LongBreak => settings.long_break_minutes,
    };
    minutes as u64 * 60
}

pub fn format_mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

impl Timer {
    pub fn new(settings: &Settings) -> Self {
        let total = phase_secs(settings, Phase::Work);
        Self {
            phase: Phase::Work,
            status: Status::Idle,
            remaining_secs: total,
            total_secs: total,
            completed_work_rounds: 0,
            settings: settings.clone(),
            day: Local::now().date_naive(),
        }
    }

    /// Starts, pauses or resumes. Returns true only when a phase starts from Idle.
    pub fn toggle(&mut self) -> bool {
        match self.status {
            Status::Idle => {
                self.status = Status::Running;
                true
            }
            Status::Running => {
                self.status = Status::Paused;
                false
            }
            Status::Paused => {
                self.status = Status::Running;
                false
            }
        }
    }

    /// One second elapsed. Returns the completion when the phase ends.
    pub fn tick(&mut self) -> Option<Completion> {
        if self.status != Status::Running {
            return None;
        }
        if self.remaining_secs > 1 {
            self.remaining_secs -= 1;
            return None;
        }
        self.remaining_secs = 0;
        Some(self.finish_phase(true))
    }

    /// Skips the current phase and immediately starts the next one.
    pub fn skip(&mut self) -> Option<Completion> {
        if self.status == Status::Idle {
            return None;
        }
        Some(self.finish_phase(false))
    }

    /// Round counts are per local day: crossing midnight resets the counter so
    /// the next completed work phase is round 1. Returns true when it reset.
    pub fn roll_day(&mut self, today: NaiveDate) -> bool {
        if today == self.day {
            return false;
        }
        self.day = today;
        if self.completed_work_rounds == 0 {
            return false;
        }
        self.completed_work_rounds = 0;
        true
    }

    pub fn reset(&mut self) {
        self.phase = Phase::Work;
        self.status = Status::Idle;
        self.completed_work_rounds = 0;
        self.total_secs = phase_secs(&self.settings, Phase::Work);
        self.remaining_secs = self.total_secs;
    }

    /// Duration changes apply immediately only while idle; otherwise next phase.
    pub fn apply_settings(&mut self, settings: Settings) {
        self.settings = settings;
        if self.status == Status::Idle {
            self.total_secs = phase_secs(&self.settings, self.phase);
            self.remaining_secs = self.total_secs;
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            phase: self.phase,
            status: self.status,
            remaining_secs: self.remaining_secs,
            total_secs: self.total_secs,
            completed_work_rounds: self.completed_work_rounds,
            long_break_interval: self.settings.long_break_interval,
            auto_switch: self.settings.auto_switch,
        }
    }

    fn finish_phase(&mut self, natural: bool) -> Completion {
        let from = self.phase;
        let to = match from {
            Phase::Work => {
                if natural {
                    self.completed_work_rounds += 1;
                    if self.completed_work_rounds >= self.settings.long_break_interval.max(1) {
                        Phase::LongBreak
                    } else {
                        Phase::ShortBreak
                    }
                } else {
                    // Skipped work never counts toward the long-break counter.
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak | Phase::LongBreak => Phase::Work,
        };

        if from == Phase::Work && to == Phase::LongBreak {
            self.completed_work_rounds = 0;
        }

        // Work ends follow the auto-switch setting; skipping work starts the
        // break immediately. Break ends always leave the next work phase idle.
        let auto_started = if from == Phase::Work {
            !natural || self.settings.auto_switch
        } else {
            false
        };

        self.phase = to;
        self.status = if auto_started {
            Status::Running
        } else {
            Status::Idle
        };
        self.total_secs = phase_secs(&self.settings, to);
        self.remaining_secs = self.total_secs;

        Completion {
            from,
            to,
            auto_started,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auto_timer() -> Timer {
        Timer::new(&Settings::default())
    }

    fn complete_current_phase(timer: &mut Timer) -> Completion {
        timer.remaining_secs = 1;
        timer.tick().expect("phase should complete")
    }

    #[test]
    fn initial_state_is_idle_work() {
        let t = auto_timer();
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 1800);
        assert_eq!(t.total_secs, 1800);
        assert_eq!(t.completed_work_rounds, 0);
    }

    #[test]
    fn toggle_cycles_idle_running_paused() {
        let mut t = auto_timer();
        assert!(t.toggle());
        assert_eq!(t.status, Status::Running);
        assert!(!t.toggle());
        assert_eq!(t.status, Status::Paused);
        assert!(!t.toggle());
        assert_eq!(t.status, Status::Running);
    }

    #[test]
    fn tick_counts_down_only_while_running() {
        let mut t = auto_timer();
        t.toggle();
        t.remaining_secs = 2;
        assert!(t.tick().is_none());
        assert_eq!(t.remaining_secs, 1);

        t.toggle(); // pause
        assert!(t.tick().is_none());
        assert_eq!(t.remaining_secs, 1);

        t.toggle(); // resume
        let completion = t.tick().unwrap();
        assert_eq!(completion.from, Phase::Work);
        assert_eq!(completion.to, Phase::ShortBreak);
        assert!(completion.auto_started);
    }

    #[test]
    fn four_work_rounds_lead_to_long_break() {
        let mut t = auto_timer();
        t.toggle();

        for round in 1..=4 {
            complete_current_phase(&mut t); // work -> break
            if round < 4 {
                assert_eq!(t.phase, Phase::ShortBreak);
            } else {
                assert_eq!(t.phase, Phase::LongBreak);
                assert_eq!(t.completed_work_rounds, 0);
            }
            complete_current_phase(&mut t); // break -> work idle
            if round < 4 {
                t.toggle(); // manually start the next work round
            }
        }

        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.completed_work_rounds, 0);
    }

    #[test]
    fn long_break_ends_back_at_idle_work() {
        let mut t = auto_timer();
        t.toggle();
        for round in 1..=4 {
            complete_current_phase(&mut t); // work -> break
            complete_current_phase(&mut t); // break -> work idle
            if round < 4 {
                t.toggle();
            }
        }
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 1800);
    }

    #[test]
    fn break_end_does_not_auto_start_work() {
        let mut t = auto_timer();
        t.toggle();
        complete_current_phase(&mut t); // work -> short break
        let completion = complete_current_phase(&mut t); // short break -> work
        assert_eq!(completion.from, Phase::ShortBreak);
        assert!(!completion.auto_started);
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 1800);
    }

    #[test]
    fn auto_switch_off_leaves_next_phase_idle() {
        let mut settings = Settings::default();
        settings.auto_switch = false;
        let mut t = Timer::new(&settings);
        t.toggle();

        let completion = complete_current_phase(&mut t);
        assert!(!completion.auto_started);
        assert_eq!(t.phase, Phase::ShortBreak);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 300);
    }

    #[test]
    fn skip_work_does_not_count_toward_long_break() {
        let mut t = auto_timer();
        t.toggle();
        let completion = t.skip().unwrap();
        assert_eq!(completion.from, Phase::Work);
        assert_eq!(t.phase, Phase::ShortBreak);
        assert_eq!(t.status, Status::Running);
        assert_eq!(t.completed_work_rounds, 0);

        for _ in 0..3 {
            complete_current_phase(&mut t); // finish break -> work idle
            t.toggle(); // start work
            t.skip(); // skip work again
            assert_eq!(t.completed_work_rounds, 0);
        }
        assert_eq!(t.phase, Phase::ShortBreak);
    }

    #[test]
    fn skip_while_idle_is_noop() {
        let mut t = auto_timer();
        assert!(t.skip().is_none());
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
    }

    #[test]
    fn skip_break_returns_to_idle_work() {
        let mut t = auto_timer();
        t.toggle();
        complete_current_phase(&mut t); // now in short break
        let completion = t.skip().unwrap();
        assert_eq!(completion.from, Phase::ShortBreak);
        assert!(!completion.auto_started);
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 1800);
    }

    #[test]
    fn skip_long_break_returns_to_idle_work() {
        let mut t = auto_timer();
        t.toggle();
        loop {
            complete_current_phase(&mut t); // work -> break
            if t.phase == Phase::LongBreak {
                break;
            }
            complete_current_phase(&mut t); // short break -> work idle
            t.toggle(); // start next work
        }
        assert_eq!(t.phase, Phase::LongBreak);
        let completion = t.skip().unwrap();
        assert_eq!(completion.from, Phase::LongBreak);
        assert!(!completion.auto_started);
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 1800);
    }

    #[test]
    fn skip_work_starts_break_immediately() {
        let mut t = auto_timer();
        t.toggle();
        let completion = t.skip().unwrap();
        assert_eq!(completion.from, Phase::Work);
        assert!(completion.auto_started);
        assert_eq!(t.phase, Phase::ShortBreak);
        assert_eq!(t.status, Status::Running);
    }

    #[test]
    fn reset_clears_cycle() {
        let mut t = auto_timer();
        t.toggle();
        complete_current_phase(&mut t);
        assert_eq!(t.phase, Phase::ShortBreak);

        t.reset();
        assert_eq!(t.phase, Phase::Work);
        assert_eq!(t.status, Status::Idle);
        assert_eq!(t.remaining_secs, 1800);
        assert_eq!(t.completed_work_rounds, 0);
    }

    #[test]
    fn same_day_keeps_round_counter() {
        let mut t = auto_timer();
        t.toggle();
        complete_current_phase(&mut t);
        assert_eq!(t.completed_work_rounds, 1);

        assert!(!t.roll_day(t.day));
        assert_eq!(t.completed_work_rounds, 1);
    }

    #[test]
    fn new_day_resets_round_counter() {
        let mut t = auto_timer();
        t.toggle();
        complete_current_phase(&mut t); // round 1
        complete_current_phase(&mut t); // break -> work idle
        t.toggle();
        complete_current_phase(&mut t); // round 2
        assert_eq!(t.completed_work_rounds, 2);

        let tomorrow = t.day + chrono::Duration::days(1);
        assert!(t.roll_day(tomorrow));
        assert_eq!(t.completed_work_rounds, 0);
    }

    #[test]
    fn first_round_after_midnight_is_one() {
        let mut t = auto_timer();
        t.toggle();
        complete_current_phase(&mut t); // round 1
        complete_current_phase(&mut t); // break -> work idle
        t.toggle();
        complete_current_phase(&mut t); // round 2, short break running

        t.roll_day(t.day + chrono::Duration::days(1));
        complete_current_phase(&mut t); // break -> work idle on the new day
        t.toggle();
        complete_current_phase(&mut t); // first work round of the new day
        assert_eq!(t.completed_work_rounds, 1);
    }

    #[test]
    fn roll_day_without_rounds_is_noop() {
        let mut t = auto_timer();
        assert!(!t.roll_day(t.day + chrono::Duration::days(1)));
        assert_eq!(t.completed_work_rounds, 0);
    }

    #[test]
    fn duration_changes_apply_only_when_idle() {
        let mut t = auto_timer();
        let mut settings = Settings::default();
        settings.work_minutes = 25;
        t.apply_settings(settings.clone());
        assert_eq!(t.remaining_secs, 1500);

        t.toggle();
        settings.work_minutes = 50;
        t.apply_settings(settings);
        assert_eq!(t.remaining_secs, 1500);
        assert_eq!(t.total_secs, 1500);
    }

    #[test]
    fn format_mmss_pads_seconds() {
        assert_eq!(format_mmss(1800), "30:00");
        assert_eq!(format_mmss(65), "01:05");
    }
}
