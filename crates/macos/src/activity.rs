//! The activity file, in the place and format of version 1.

use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use dtvlv_core::{decode_sessions, encode_sessions, Session};
use objc2_foundation::{
    NSSearchPathDirectory, NSSearchPathDomainMask, NSSearchPathForDirectoriesInDomains,
};

/// Only this user can read it: it holds the keys pressed during a lock.
const PRIVATE: u32 = 0o600;

/// The file of the app.
pub fn standard() -> PathBuf {
    let folders = NSSearchPathForDirectoriesInDomains(
        NSSearchPathDirectory::ApplicationSupportDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        true,
    );
    let folder = folders.firstObject().map(|path| path.to_string()).unwrap_or_default();
    Path::new(&folder).join("Dont Touch vlv").join("activity.json")
}

/// Reads the sessions, newest first; a missing file has none.
pub fn load(file: &Path) -> io::Result<Vec<Session>> {
    match fs::read(file) {
        // A file cut short is damaged too; its error would otherwise be `UnexpectedEof`.
        Ok(data) => decode_sessions(&data).map_err(|e| io::Error::new(ErrorKind::InvalidData, e)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Adds a session at the start of the file.
///
/// A file that cannot be read is set aside, never overwritten.
pub fn add(file: &Path, session: Session) -> io::Result<()> {
    // One write at a time, so quick locks cannot lose a session.
    static WRITING: Mutex<()> = Mutex::new(());
    let _guard = WRITING.lock().unwrap_or_else(PoisonError::into_inner);

    let mut sessions = match load(file) {
        Ok(sessions) => sessions,
        Err(error) if error.kind() == ErrorKind::InvalidData => {
            set_aside(file)?;
            Vec::new()
        }
        Err(error) => return Err(error),
    };
    sessions.insert(0, session);

    fs::create_dir_all(file.parent().unwrap_or(Path::new("/")))?;
    let temporary = file.with_extension("json.new");
    let mut output = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(PRIVATE)
        .open(&temporary)?;
    output.write_all(&encode_sessions(&sessions))?;
    output.sync_all()?;
    fs::set_permissions(&temporary, Permissions::from_mode(PRIVATE))?;
    fs::rename(temporary, file)
}

/// Where the first damaged file goes; later ones get a number.
fn set_aside(file: &Path) -> io::Result<()> {
    let name = |n: u32| match n {
        0 => file.with_extension("damaged.json"),
        n => file.with_extension(format!("damaged-{n}.json")),
    };
    let free = (0..).map(name).find(|path| !path.exists()).expect("some number is free");
    fs::rename(file, free)
}

/// Whether a damaged file was set aside.
pub fn has_damaged_copy(file: &Path) -> bool {
    file.with_extension("damaged.json").exists()
}

/// Deletes the activity.
pub fn clear(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("dtvlv-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join("app").join("activity.json")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn sessions_are_added_first_and_stay_private() {
        let folder = Folder::new("add");
        let file = folder.file();
        assert!(load(&file).unwrap().is_empty());
        let (old, new) = (Session::new(1.0), Session::new(2.0));
        add(&file, old.clone()).unwrap();
        fs::set_permissions(&file, Permissions::from_mode(0o644)).unwrap();
        add(&file, new.clone()).unwrap();
        assert_eq!(load(&file).unwrap(), [new, old]);
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, PRIVATE);
        clear(&file).unwrap();
        clear(&file).unwrap();
        assert!(!file.exists());
    }

    #[test]
    fn a_damaged_file_is_kept() {
        let folder = Folder::new("damaged");
        let file = folder.file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        for _ in 0..2 {
            fs::write(&file, "[{").unwrap();
            assert!(load(&file).is_err());
            add(&file, Session::new(1.0)).unwrap();
            assert_eq!(load(&file).unwrap().len(), 1);
        }
        assert!(has_damaged_copy(&file));
        assert_eq!(fs::read(file.with_extension("damaged-1.json")).unwrap(), b"[{");
    }
}
