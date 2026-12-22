//! A lock in progress: reads the code and writes down everything else.

use std::collections::VecDeque;

use crate::activity::{Entry, Kind, Session};
use crate::keyboard::{describe, Layout};
use crate::passcode::Passcode;

/// The state between locking and unlocking.
#[derive(Debug)]
pub struct Lock {
    passcode: Vec<char>,
    layout: Layout,
    session: Session,
    /// Keys that so far match the start of the code, with their place in the session.
    typed: VecDeque<([Option<char>; 3], usize)>,
}

impl Lock {
    /// Starts a lock.
    pub fn new(passcode: &Passcode, layout: Layout, date: f64) -> Self {
        Self {
            passcode: passcode.as_str().chars().collect(),
            layout,
            session: Session::new(date),
            typed: VecDeque::new(),
        }
    }

    /// Records a key press; true when it completes the code.
    ///
    /// Keys that write nothing, such as arrows, are recorded but do not interrupt the code.
    pub fn key(&mut self, code: i64, flags: u64, date: f64) -> bool {
        let detail = describe(code, flags, &self.layout);
        self.session.entries.push(Entry::new(Kind::Key, Some(detail), date));
        let candidates = self.layout.candidates(code);
        if candidates == [None; 3] {
            return false;
        }
        self.typed.push_back((candidates, self.session.entries.len() - 1));
        while !self.matches_start() {
            self.typed.pop_front();
        }
        self.typed.len() == self.passcode.len()
    }

    fn matches_start(&self) -> bool {
        self.typed.len() <= self.passcode.len()
            && self.typed.iter().zip(&self.passcode).all(|((keys, _), c)| keys.contains(&Some(*c)))
    }

    /// Records a click or a scroll.
    pub fn record(&mut self, kind: Kind, date: f64) {
        self.session.entries.push(Entry::new(kind, None, date));
    }

    /// Ends the lock after the right code, whose keys leave the record.
    pub fn unlock(mut self, date: f64) -> Session {
        // From the last to the first, so the places stay valid.
        for (_, place) in self.typed.drain(..).rev() {
            self.session.entries.remove(place);
        }
        self.end(Kind::UnlockAccepted, date)
    }

    /// Ends the lock without the code, because the app quits.
    pub fn stop(self, date: f64) -> Session {
        self.end(Kind::LockStopped, date)
    }

    fn end(mut self, outcome: Kind, date: f64) -> Session {
        self.record(outcome, date);
        self.session.ended_at = Some(date);
        self.session
    }
}
