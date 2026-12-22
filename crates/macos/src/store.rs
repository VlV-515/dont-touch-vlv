//! Preferences in `NSUserDefaults`, with the keys and formats of version 1.
//!
//! Only known keys are read or written; anything else in the domain is left alone.

use dtvlv_core::{keys, IconPair, Language, Passcode, Settings, Shortcut, Sound, Theme, Toggle};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSData, NSNumber, NSString, NSUserDefaults};

/// A preferences domain.
pub struct Store(Retained<NSUserDefaults>);

impl Store {
    /// The domain of the app.
    pub fn standard() -> Self {
        Self(NSUserDefaults::standardUserDefaults())
    }

    /// Reads every preference; missing or invalid values take their default.
    pub fn load(&self) -> Settings {
        let mut s = Settings::default();
        s.language = self.string(keys::LANGUAGE, Language::from_raw).unwrap_or(s.language);
        s.theme = self.string(keys::THEME, Theme::from_raw).unwrap_or(s.theme);
        s.icon = self.string(keys::MENU_BAR_ICON, IconPair::from_raw).unwrap_or(s.icon);
        s.lock_sound = self.string(keys::LOCK_SOUND, Sound::from_raw).unwrap_or(s.lock_sound);
        s.unlock_sound = self.string(keys::UNLOCK_SOUND, Sound::from_raw).unwrap_or(s.unlock_sound);
        if let Some(code) = self.string(keys::PASSCODE, |raw| Some(Passcode::from_stored(raw))) {
            s.passcode = code;
        }
        for toggle in Toggle::ALL {
            if let Some(on) = self.boolean(toggle.raw_value()) {
                s.set_toggle(*toggle, on);
            }
        }
        if let Some(minutes) = self.integer(keys::IDLE_MINUTES) {
            s.set_idle_minutes(minutes);
        }
        if let Some(on) = self.boolean(keys::SCHEDULE_ENABLED) {
            s.schedule.enabled = on;
        }
        if let Some(days) = self.integers(keys::SCHEDULE_DAYS) {
            s.schedule.set_days(&days);
        }
        if let Some(minutes) = self.integer(keys::SCHEDULE_START) {
            s.schedule.set_start(minutes);
        }
        if let Some(minutes) = self.integer(keys::SCHEDULE_END) {
            s.schedule.set_end(minutes);
        }
        let shortcut = self.0.dataForKey(&NSString::from_str(keys::SHORTCUT));
        s.shortcut = Shortcut::decode(shortcut.map(|data| data.to_vec()).as_deref());
        s
    }

    /// Writes the values that differ.
    pub fn save_changes(&self, before: &Settings, after: &Settings) {
        let text = |key, old: &str, new: &str| {
            if old != new {
                self.set(key, &NSString::from_str(new));
            }
        };
        text(keys::LANGUAGE, before.language.raw_value(), after.language.raw_value());
        text(keys::THEME, before.theme.raw_value(), after.theme.raw_value());
        text(keys::MENU_BAR_ICON, before.icon.raw_value(), after.icon.raw_value());
        text(keys::LOCK_SOUND, before.lock_sound.raw_value(), after.lock_sound.raw_value());
        text(keys::UNLOCK_SOUND, before.unlock_sound.raw_value(), after.unlock_sound.raw_value());
        text(keys::PASSCODE, before.passcode.as_str(), after.passcode.as_str());

        for toggle in Toggle::ALL {
            if before.is_on(*toggle) != after.is_on(*toggle) {
                self.set(toggle.raw_value(), &NSNumber::new_bool(after.is_on(*toggle)));
            }
        }
        let number = |key, old: i64, new: i64| {
            if old != new {
                self.set(key, &NSNumber::new_i64(new));
            }
        };
        let (old, new) = (&before.schedule, &after.schedule);
        number(keys::IDLE_MINUTES, before.idle_minutes().into(), after.idle_minutes().into());
        number(keys::SCHEDULE_START, old.start().into(), new.start().into());
        number(keys::SCHEDULE_END, old.end().into(), new.end().into());
        if old.enabled != new.enabled {
            self.set(keys::SCHEDULE_ENABLED, &NSNumber::new_bool(new.enabled));
        }
        if old.days() != new.days() {
            let days: Vec<_> =
                new.days().iter().map(|day| NSNumber::new_i64((*day).into())).collect();
            self.set(keys::SCHEDULE_DAYS, &NSArray::from_retained_slice(&days));
        }
        if before.shortcut != after.shortcut {
            self.set(keys::SHORTCUT, &NSData::with_bytes(&Shortcut::encode(after.shortcut)));
        }
        // Waits until the other process can read the values.
        self.0.synchronize();
    }

    fn string<T>(&self, key: &str, parse: fn(&str) -> Option<T>) -> Option<T> {
        parse(&self.0.stringForKey(&NSString::from_str(key))?.to_string())
    }

    fn number(&self, key: &str) -> Option<Retained<NSNumber>> {
        self.0.objectForKey(&NSString::from_str(key))?.downcast().ok()
    }

    fn boolean(&self, key: &str) -> Option<bool> {
        self.number(key).map(|value| value.boolValue())
    }

    fn integer(&self, key: &str) -> Option<i64> {
        self.number(key).and_then(|value| whole(&value))
    }

    /// Like version 1, one invalid element discards the whole list.
    fn integers(&self, key: &str) -> Option<Vec<i64>> {
        self.0
            .arrayForKey(&NSString::from_str(key))?
            .iter()
            .map(|value| whole(&*value.downcast::<NSNumber>().ok()?))
            .collect()
    }

    fn set(&self, key: &str, value: &AnyObject) {
        // SAFETY: callers only pass strings, numbers, data and arrays of numbers, which are
        // property list types.
        unsafe { self.0.setObject_forKey(Some(value), &NSString::from_str(key)) };
    }
}

fn whole(value: &NSNumber) -> Option<i64> {
    (value.doubleValue().fract() == 0.0).then(|| value.longLongValue())
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::AnyThread;

    /// A throwaway domain, removed on drop.
    struct Domain(Store, Retained<NSString>);

    impl Domain {
        fn new(name: &str) -> Self {
            let name = NSString::from_str(&format!("dtvlv-test-{name}-{}", std::process::id()));
            let defaults =
                NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&name)).unwrap();
            defaults.removePersistentDomainForName(&name);
            Self(Store(defaults), name)
        }
    }

    impl Drop for Domain {
        fn drop(&mut self) {
            self.0 .0.removePersistentDomainForName(&self.1);
        }
    }

    #[test]
    fn an_empty_domain_gives_the_defaults() {
        assert_eq!(Domain::new("empty").0.load(), Settings::default());
    }

    #[test]
    fn every_change_survives_a_reload() {
        let domain = Domain::new("reload");
        let before = Settings::default();
        let mut after = before.clone();
        after.language = Language::Spanish;
        after.theme = Theme::Light;
        after.icon = IconPair::Hand;
        after.passcode = Passcode::new("example9").unwrap();
        after.shortcut = None;
        after.lock_sound = Sound::Alert;
        after.unlock_sound = Sound::SoftChime;
        after.set_idle_minutes(12);
        after.schedule.enabled = true;
        after.schedule.set_days(&[1, 7]);
        after.schedule.set_start(90);
        after.schedule.set_end(30);
        Toggle::ALL.iter().for_each(|t| after.set_toggle(*t, !before.is_on(*t)));
        domain.0.save_changes(&before, &after);
        assert_eq!(domain.0.load(), after);
        let mut last = after.clone();
        last.shortcut = Some(Shortcut { key_code: 0, modifiers: 256 });
        domain.0.save_changes(&after, &last);
        assert_eq!(domain.0.load(), last);
    }

    #[test]
    fn unknown_keys_and_invalid_values_are_left_alone() {
        let domain = Domain::new("foreign");
        domain.0.set("other", &NSData::with_bytes(b"[1]"));
        domain.0.set(keys::LANGUAGE, &NSString::from_str("fr"));
        domain.0.set(keys::IDLE_MINUTES, &NSNumber::new_f64(2.5));
        domain.0.set(keys::SCHEDULE_DAYS, &NSArray::from_retained_slice(&[NSNumber::new_f64(1.5)]));
        domain.0.set(keys::SHORTCUT, &NSData::with_bytes(b"broken"));
        assert_eq!(domain.0.load(), Settings::default());
        let kept = domain.0 .0.dataForKey(&NSString::from_str("other")).unwrap();
        assert_eq!(kept.to_vec(), b"[1]");
    }
}
