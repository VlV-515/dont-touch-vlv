//! Days and hours when the automatic lock and keep-awake may work.

use chrono::{DateTime, Datelike, Duration, TimeZone, Timelike};

use crate::localization::Text;

const LAST_MINUTE: u16 = 24 * 60 - 1;

/// A weekly schedule.
///
/// An end earlier than the start, such as 22:00 to 06:00, belongs to the day it starts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule {
    /// Whether it limits anything.
    pub enabled: bool,
    days: [bool; 7],
    start: u16,
    end: u16,
}

impl Default for Schedule {
    fn default() -> Self {
        let mut schedule = Self { enabled: false, days: [false; 7], start: 8 * 60, end: 20 * 60 };
        schedule.set_days(&[2, 3, 4, 5, 6]);
        schedule
    }
}

impl Schedule {
    /// Selected days: 1 is Sunday and 7 is Saturday.
    pub fn days(&self) -> Vec<u8> {
        (1..=7).filter(|day| self.days[usize::from(day - 1)]).collect()
    }

    /// Selects days; numbers outside 1 to 7 are ignored.
    pub fn set_days(&mut self, days: &[i64]) {
        self.days = std::array::from_fn(|i| days.contains(&(i as i64 + 1)));
    }

    /// Minutes since midnight.
    pub fn start(&self) -> u16 {
        self.start
    }

    /// Minutes since midnight.
    pub fn end(&self) -> u16 {
        self.end
    }

    /// Sets the start, limited to one day.
    pub fn set_start(&mut self, minutes: i64) {
        self.start = minutes.clamp(0, LAST_MINUTE.into()) as u16;
    }

    /// Sets the end, limited to one day.
    pub fn set_end(&mut self, minutes: i64) {
        self.end = minutes.clamp(0, LAST_MINUTE.into()) as u16;
    }

    /// Whether automatic actions are allowed. Always true while the schedule is off.
    pub fn allows<Tz: TimeZone>(&self, date: &DateTime<Tz>) -> bool {
        if !self.enabled {
            return true;
        }
        let today = date.weekday().num_days_from_sunday() as usize;
        let yesterday = (today + 6) % 7;
        let now = (date.hour() * 60 + date.minute()) as u16;
        if self.start == self.end {
            self.days[today]
        } else if self.start < self.end {
            self.days[today] && (self.start..self.end).contains(&now)
        } else {
            (self.days[today] && now >= self.start) || (self.days[yesterday] && now < self.end)
        }
    }

    /// Next moment the schedule starts or ends, up to 8 days ahead.
    ///
    /// Walks real minutes, so clock changes need no special case.
    pub fn next_change<Tz: TimeZone>(&self, date: &DateTime<Tz>) -> Option<DateTime<Tz>> {
        if !self.enabled || self.days == [false; 7] {
            return None;
        }
        let current = self.allows(date);
        let minute = date.clone()
            - Duration::seconds(date.second().into())
            - Duration::nanoseconds(date.nanosecond().into());
        (1..=8 * 24 * 60)
            .map(|offset| minute.clone() + Duration::minutes(offset))
            .find(|candidate| self.allows(candidate) != current)
    }

    /// Status line of the menu, and the seconds that replace its `%@`.
    pub fn menu_text<Tz: TimeZone>(&self, date: &DateTime<Tz>) -> (Text, Option<f64>) {
        if !self.enabled {
            return (Text::ScheduleMenuOff, None);
        }
        let active = self.allows(date);
        match self.next_change(date) {
            Some(change) => {
                let left = (change - date.clone()).num_milliseconds() as f64 / 1000.0;
                let text =
                    if active { Text::ScheduleMenuEndsIn } else { Text::ScheduleMenuStartsIn };
                (text, Some(((left / 60.0).ceil() * 60.0).max(60.0)))
            }
            None if active => (Text::ScheduleMenuAlways, None),
            None => (Text::ScheduleMenuNever, None),
        }
    }
}
