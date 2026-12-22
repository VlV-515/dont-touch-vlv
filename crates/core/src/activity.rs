//! What happened during a lock, in the file format of version 1.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unix time of January 1, 2001, the zero of the stored dates.
pub const REFERENCE_DATE: f64 = 978_307_200.0;

/// The current moment as a stored date.
pub fn now() -> f64 {
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    unix - REFERENCE_DATE
}

/// Something that happened during a lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub enum Kind {
    Key,
    PrimaryClick,
    SecondaryClick,
    OtherClick,
    ScrollUp,
    ScrollDown,
    UnlockAccepted,
    LockStopped,
}

/// One event of a session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Identifier, an uppercase UUID.
    pub id: String,
    /// Seconds since 2001.
    pub date: f64,
    /// What happened.
    pub kind: Kind,
    /// The key, for key presses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// One lock, from start to end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// Identifier, an uppercase UUID.
    pub id: String,
    /// Seconds since 2001.
    pub started_at: f64,
    /// Seconds since 2001.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<f64>,
    /// Events, oldest first.
    pub entries: Vec<Entry>,
}

fn new_id() -> String {
    Uuid::new_v4().to_string().to_uppercase()
}

impl Entry {
    /// An event at a moment.
    pub fn new(kind: Kind, detail: Option<String>, date: f64) -> Self {
        Self { id: new_id(), date, kind, detail }
    }
}

impl Session {
    /// An empty session.
    pub fn new(started_at: f64) -> Self {
        Self { id: new_id(), started_at, ended_at: None, entries: Vec::new() }
    }
}

/// Equal events in a row.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Group {
    /// Moment of the first one.
    pub date: f64,
    /// What happened.
    pub kind: Kind,
    /// The key, for key presses.
    pub detail: Option<String>,
    /// How many times.
    pub count: usize,
}

/// Joins equal events that happened in a row.
pub fn group(entries: &[Entry]) -> Vec<Group> {
    entries
        .chunk_by(|a, b| a.kind == b.kind && a.detail == b.detail)
        .map(|same| Group {
            date: same[0].date,
            kind: same[0].kind,
            detail: same[0].detail.clone(),
            count: same.len(),
        })
        .collect()
}

/// Reads the activity file.
pub fn decode_sessions(data: &[u8]) -> Result<Vec<Session>, serde_json::Error> {
    serde_json::from_slice(data)
}

/// Writes the activity file.
pub fn encode_sessions(sessions: &[Session]) -> Vec<u8> {
    serde_json::to_vec(sessions).expect("sessions always serialize")
}
