//! Behavior and property tests of the core logic.

use chrono::{DateTime, FixedOffset, TimeZone};
use dtvlv_core::*;
use proptest::prelude::*;

/// Key codes of a text in the US layout.
fn codes(text: &str) -> Vec<i64> {
    text.chars().map(|c| (0..=50).find(|k| us_character(*k) == Some(c)).unwrap()).collect()
}

fn lock(code: &str) -> Lock {
    Lock::new(&Passcode::new(code).unwrap(), Layout::default(), 0.0)
}

fn details(session: &Session) -> Vec<&str> {
    session.entries.iter().filter_map(|e| e.detail.as_deref()).collect()
}

fn at(day: u32, hour: u32, minute: u32) -> DateTime<FixedOffset> {
    // June 1, 2025 is a Sunday.
    let zone = FixedOffset::west_opt(6 * 3600).unwrap();
    zone.with_ymd_and_hms(2025, 6, day, hour, minute, 30).unwrap()
}

fn schedule(days: &[i64], start: i64, end: i64) -> Schedule {
    let mut s = Schedule::default();
    s.enabled = true;
    s.set_days(days);
    s.set_start(start);
    s.set_end(end);
    s
}

#[test]
fn every_code_that_can_be_saved_unlocks() {
    for code in ["abc", "aab1", "niño", "ÁRBOL9", "000"] {
        let passcode = Passcode::new(code).unwrap();
        let mut lock = Lock::new(&passcode, Layout::default(), 0.0);
        let keys = codes(passcode.as_str());
        let (last, first) = keys.split_last().unwrap();
        assert!(first.iter().all(|k| !lock.key(*k, 0, 1.0)), "{code}");
        assert!(lock.key(*last, 0, 1.0), "{code}");
    }
}

#[test]
fn codes_no_latin_keyboard_can_type_are_rejected() {
    for code in ["код", "ab", "a-b-c", "", "ab ", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"] {
        assert!(Passcode::new(code).is_none(), "{code}");
    }
    assert!(!Passcode::from_stored("код").is_typable());
    assert_eq!(Passcode::from_stored(" -- "), Passcode::default());
    assert_eq!(format!("{:?}", Passcode::default()), "Passcode(hidden)");
}

#[test]
fn an_interrupted_code_leaves_no_trace() {
    // Return and an arrow in the middle: version 1 removed those and kept two letters of the code.
    let mut lock = lock("wow");
    let mut done = false;
    for key in [codes("a")[0], codes("w")[0], 36, codes("o")[0], 123, codes("w")[0]] {
        done = lock.key(key, 0, 1.0);
    }
    assert!(done);
    assert_eq!(details(&lock.unlock(2.0)), ["A", "RETURN", "LEFT ARROW"]);
}

#[test]
fn a_wrong_start_does_not_hide_the_code() {
    let mut lock = lock("aab");
    let done: Vec<bool> = codes("aaab").into_iter().map(|k| lock.key(k, 0, 1.0)).collect();
    assert_eq!(done, [false, false, false, true]);
    let session = lock.unlock(3.0);
    assert_eq!(details(&session), ["A"]);
    assert_eq!(session.entries.last().unwrap().kind, Kind::UnlockAccepted);
    assert_eq!(session.ended_at, Some(3.0));
}

#[test]
fn the_keypad_and_other_layouts_unlock() {
    let mut keypad = lock("189");
    assert!([83, 91, 92].map(|k| keypad.key(k, 0, 1.0))[2]);
    // On a French keyboard the key 0 writes `q`, and digits need Shift.
    let mut keys = vec![[None; 2]; 128];
    keys[0] = [Some('q'), Some('Q')];
    keys[18] = [Some('&'), Some('1')];
    keys[41] = [Some('ñ'), Some('Ñ')];
    keys[49] = [Some(' '), Some(' ')];
    let layout = Layout::new(keys);
    let mut french = Lock::new(&Passcode::new("q1ñ").unwrap(), layout.clone(), 0.0);
    assert!([0, 18, 49, 41].map(|k| french.key(k, 0, 1.0))[3]);
    assert_eq!(describe(0, flags::COMMAND, &layout), "⌘Q");
    assert_eq!(describe(200, 0, &layout), "KEY 200");
}

#[test]
fn stopping_keeps_the_record() {
    let mut lock = lock("wow");
    lock.key(codes("w")[0], 0, 1.0);
    lock.record(Kind::PrimaryClick, 1.0);
    let session = lock.stop(2.0);
    let kinds: Vec<Kind> = session.entries.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [Kind::Key, Kind::PrimaryClick, Kind::LockStopped]);
}

#[test]
fn equal_events_in_a_row_are_grouped() {
    let entry = |kind, key: Option<&str>, date| Entry::new(kind, key.map(str::to_owned), date);
    let groups = group(&[
        entry(Kind::ScrollUp, None, 1.0),
        entry(Kind::ScrollUp, None, 2.0),
        entry(Kind::Key, Some("A"), 3.0),
        entry(Kind::Key, Some("B"), 4.0),
        entry(Kind::ScrollUp, None, 5.0),
    ]);
    let seen: Vec<_> = groups.iter().map(|g| (g.date, g.count)).collect();
    assert_eq!(seen, [(1.0, 2), (3.0, 1), (4.0, 1), (5.0, 1)]);
}

#[test]
fn the_schedule_follows_days_and_hours() {
    let day = schedule(&[2], 9 * 60, 17 * 60);
    assert!(day.allows(&at(2, 9, 0)) && day.allows(&at(2, 16, 59)));
    assert!(!day.allows(&at(2, 17, 0)) && !day.allows(&at(3, 10, 0)));
    let night = schedule(&[2], 22 * 60, 6 * 60);
    assert!(night.allows(&at(2, 23, 0)) && night.allows(&at(3, 5, 59)));
    assert!(!night.allows(&at(2, 5, 0)) && !night.allows(&at(3, 22, 0)));
    assert!(Schedule::default().allows(&at(1, 3, 0)));
}

#[test]
fn the_menu_tells_the_state_of_the_schedule() {
    assert_eq!(Schedule::default().menu_text(&at(1, 3, 0)), (Text::ScheduleMenuOff, None));
    let day = schedule(&[2], 9 * 60, 17 * 60);
    assert_eq!(day.menu_text(&at(2, 8, 0)), (Text::ScheduleMenuStartsIn, Some(3600.0)));
    assert_eq!(day.menu_text(&at(2, 16, 59)), (Text::ScheduleMenuEndsIn, Some(60.0)));
    // Version 1 said "not active" in both cases.
    let always = schedule(&[1, 2, 3, 4, 5, 6, 7], 60, 60);
    assert_eq!(always.menu_text(&at(2, 8, 0)), (Text::ScheduleMenuAlways, None));
    assert_eq!(schedule(&[], 0, 60).menu_text(&at(2, 8, 0)), (Text::ScheduleMenuNever, None));
}

#[test]
fn recording_a_shortcut_needs_a_real_modifier() {
    let option = modifiers::OPTION;
    assert_eq!(Shortcut::from_key_press(53, 0), KeyPress::Cancel);
    assert_eq!(Shortcut::from_key_press(0, 0), KeyPress::Ignore);
    assert_eq!(Shortcut::from_key_press(0, modifiers::SHIFT), KeyPress::Ignore);
    let shortcut = Shortcut { key_code: 123, modifiers: option | modifiers::SHIFT };
    assert_eq!(Shortcut::from_key_press(123, shortcut.modifiers), KeyPress::Accept(shortcut));
    assert_eq!(shortcut.display_text(), "⌥⇧←");
    assert_eq!(Shortcut::DEFAULT.display_text(), "⌥⌘L");
    assert_eq!(modifiers::from_event_flags(1 << 19), option);
}

#[test]
fn stored_values_keep_the_format_of_version_1() {
    let stored = br#"{"keyCode":37,"modifiers":2304}"#;
    assert_eq!(Shortcut::encode(Some(Shortcut::DEFAULT)), stored);
    assert_eq!(Shortcut::decode(Some(b"broken")), Some(Shortcut::DEFAULT));
    let file =
        br#"[{"id":"A","startedAt":1.5,"entries":[{"id":"B","date":2.25,"kind":"scrollUp"}]}]"#;
    assert_eq!(encode_sessions(&decode_sessions(file).unwrap()), file);
    assert!(decode_sessions(b"[{").is_err());
}

#[test]
fn defaults_match_a_fresh_installation() {
    let mut s = Settings::default();
    let on: Vec<_> = Toggle::ALL.iter().filter(|t| s.is_on(**t)).map(|t| t.raw_value()).collect();
    assert_eq!(on, ["showPreferencesOnLaunch", "keepMacAwake", "idleLockEnabled"]);
    assert_eq!((s.idle_minutes(), s.schedule.start(), s.schedule.end()), (5, 480, 1200));
    assert_eq!(s.schedule.days(), [2, 3, 4, 5, 6]);
    s.set_idle_minutes(400);
    assert_eq!(s.idle_minutes(), 60);
}

#[test]
fn names_survive_a_round_trip() {
    IconPair::ALL.iter().for_each(|v| assert_eq!(IconPair::from_raw(v.raw_value()), Some(*v)));
    IconPair::ALL.iter().for_each(|v| assert_ne!(v.symbol(true), v.symbol(false)));
    Request::ALL.iter().for_each(|v| assert_eq!(Request::from_raw(v.raw_value()), Some(*v)));
    Notice::ALL.iter().for_each(|v| assert_eq!(Notice::from_raw(v.raw_value()), Some(*v)));
    Pane::ALL.iter().for_each(|v| assert_eq!(Pane::from_raw(v.raw_value()), Some(*v)));
    assert_eq!((Sound::None.file(), Sound::Alert.file()), (None, Some("alert")));
    assert_eq!(Sound::SoftChime.file(), Some("soft-chime"));
    assert_eq!(Theme::from_raw("blue"), None);
}

#[test]
fn the_interface_has_the_current_texts() {
    let file = include_str!("../../../src/lib/texts.json");
    assert!(file == texts_json(), "update src/lib/texts.json with the `texts` example");
}

proptest! {
    #[test]
    fn any_valid_code_unlocks_after_any_keys(
        code in "[a-z0-9]{3,32}",
        before in prop::collection::vec(0i64..127, 0..40),
    ) {
        let mut lock = lock(&code);
        // Random keys may type the code themselves, which already unlocks.
        let early = before.iter().any(|k| lock.key(*k, 0, 1.0));
        prop_assert!(early || codes(&code).into_iter().any(|k| lock.key(k, 0, 1.0)));
    }

    #[test]
    fn the_next_change_is_the_first_one(
        days in prop::collection::vec(1i64..8, 1..7),
        start in 0i64..1440,
        end in 0i64..1440,
        minute in 0u32..1440,
    ) {
        let s = schedule(&days, start, end);
        let date = at(4, minute / 60, minute % 60);
        if let Some(change) = s.next_change(&date) {
            prop_assert!(change > date);
            prop_assert_ne!(s.allows(&change), s.allows(&date));
            prop_assert_eq!(s.allows(&(change - chrono::Duration::minutes(1))), s.allows(&date));
        } else {
            prop_assert_eq!(s.days().len(), 7);
        }
    }
}
