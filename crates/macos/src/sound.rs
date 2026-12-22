//! The sounds in `Contents/Resources/Sounds`.

use std::cell::RefCell;

use dtvlv_core::Sound;
use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::NSSound;
use objc2_foundation::{NSBundle, NSString};

thread_local! {
    /// A sound stops when it is released.
    static PLAYING: RefCell<Option<Retained<NSSound>>> = const { RefCell::new(None) };
}

/// Plays a sound, replacing the previous one.
pub fn play(sound: Sound) {
    let Some(name) = sound.file() else { return };
    let path = NSBundle::mainBundle().pathForResource_ofType_inDirectory(
        Some(&NSString::from_str(name)),
        Some(&NSString::from_str("wav")),
        Some(&NSString::from_str("Sounds")),
    );
    let audio =
        path.and_then(|p| NSSound::initWithContentsOfFile_byReference(NSSound::alloc(), &p, false));
    match audio {
        Some(audio) => {
            audio.play();
            PLAYING.set(Some(audio));
        }
        None => eprintln!("sound: {name}.wav is missing"),
    }
}
