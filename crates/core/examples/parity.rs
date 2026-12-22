//! Prints the same values as the Swift reference harness, for differential testing.
//!
//! `parity N` runs N random cases of each kind; see `docs/migration/parity.md`.

use chrono::{Local, TimeZone};
use dtvlv_core::*;

/// SplitMix64, identical to the generator in the Swift harness.
struct Rng(u64);

impl Rng {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % limit
    }
}

const FLAGS: [u64; 5] =
    [flags::CONTROL, flags::OPTION, flags::SHIFT, flags::COMMAND, flags::FUNCTION];

fn main() {
    let count: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).expect("count");
    let mut rng = Rng(42);
    for case in 0..count {
        let mut schedule = Schedule::default();
        schedule.enabled = rng.below(10) > 0;
        let days: Vec<i64> = (1..=7).filter(|_| rng.below(2) == 1).collect();
        schedule.set_days(&days);
        schedule.set_start(rng.below(1440) as i64);
        schedule.set_end(rng.below(1440) as i64);
        // Four years from January 1, 2025.
        let date = 1_735_689_600 + rng.below(126_230_400) as i64;
        let date = Local.timestamp_opt(date, 0).unwrap();
        let next = schedule.next_change(&date).map_or(0, |d| d.timestamp());
        println!("schedule {case} {} {next}", schedule.allows(&date));
    }
    let letters = b"abcde12";
    for case in 0..count {
        let code: String =
            (0..3 + rng.below(4)).map(|_| letters[rng.below(7) as usize] as char).collect();
        let keys: Vec<i64> = code
            .chars()
            .map(|c| (0..47).find(|k| us_character(*k) == Some(c)).unwrap())
            .chain([24])
            .collect();
        let mut lock = Lock::new(&Passcode::new(&code).unwrap(), Layout::default(), 0.0);
        let mut unlocked = None;
        for step in 0..400 {
            if lock.key(keys[rng.below(keys.len() as u64) as usize], 0, 0.0) {
                unlocked = Some(step);
                break;
            }
        }
        let session = if unlocked.is_some() { lock.unlock(1.0) } else { lock.stop(1.0) };
        let kept: Vec<String> = group(&session.entries)
            .iter()
            .map(|g| format!("{}x{}", g.detail.as_deref().unwrap_or("-"), g.count))
            .collect();
        println!("lock {case} {code} {} {}", unlocked.unwrap_or(-1), kept.join(","));
    }
    for code in (0..140).filter(|c| !(82..=92).contains(c)) {
        for bits in 0..32 {
            let all = (0..5).filter(|i| bits & (1 << i) != 0).fold(0, |f, i| f | FLAGS[i]);
            println!("key {code} {bits} {}", describe(code, all, &Layout::default()));
        }
        for bits in 0..16u32 {
            let m = [modifiers::CONTROL, modifiers::OPTION, modifiers::SHIFT, modifiers::COMMAND];
            let all = (0..4).filter(|i| bits & (1 << i) != 0).fold(0, |f, i| f | m[i]);
            let shortcut = Shortcut { key_code: code as u32, modifiers: all };
            println!("shortcut {code} {bits} {}", shortcut.display_text());
        }
    }
    for code in ["abc", "ABC", "a c", "ab", "ñandú", "Ünico1", "a-b", "", "123", "ａｂｃ", "дом"]
    {
        let valid = Passcode::new(code).is_some();
        println!("code {code:?} {valid} {}", Passcode::from_stored(code).as_str());
    }
    for language in Language::ALL {
        for key in Text::ALL {
            println!("text {} {} {}", language.raw_value(), key.key(), text(language, *key));
        }
    }
}
