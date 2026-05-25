// ============================================================
// ff-signal-sf1 — Killzone Manager (CORRIGÉ FINAL)
// ============================================================

use chrono::{Datelike, Timelike, Utc, Weekday};

pub struct KillzoneManager {
    pub require_killzone: bool,
}

impl KillzoneManager {
    pub fn new() -> Self {
        Self { require_killzone: false }
    }

    pub fn is_active(&self) -> bool {
        if !self.require_killzone { return true; }

        let now = Utc::now();
        let weekday = now.weekday();
        if weekday == Weekday::Sat || weekday == Weekday::Sun { return false; }

        let time_minutes = now.hour() as i32 * 60 + now.minute() as i32;

        if time_minutes >= 360 && time_minutes <= 600 { return true; }
        if time_minutes >= 660 && time_minutes <= 900 { return true; }
        if time_minutes >= 1380 || time_minutes <= 240 { return true; }

        false
    }

    pub fn current_killzone(&self) -> Option<&str> {
        if !self.require_killzone { return Some("Always_Active"); }

        let now = Utc::now();
        let time_minutes = now.hour() as i32 * 60 + now.minute() as i32;

        if time_minutes >= 360 && time_minutes <= 600 { Some("London_Open") }
        else if time_minutes >= 660 && time_minutes <= 900 { Some("New_York_AM") }
        else if time_minutes >= 1380 || time_minutes <= 240 { Some("Asian") }
        else { None }
    }

    pub fn is_weekend(&self) -> bool {
        let now = Utc::now();
        now.weekday() == Weekday::Sat || now.weekday() == Weekday::Sun
    }
}

impl Default for KillzoneManager {
    fn default() -> Self { Self::new() }
}