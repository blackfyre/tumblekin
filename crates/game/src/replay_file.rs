//! Reads and writes recordings as local files.

use sim::replay::{MAX_BYTES, Recording};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

/// Saves a recording. When this fails, an existing file is unchanged. The error's text states
/// the reason.
pub fn save(recording: &Recording, path: &Path) -> io::Result<()> {
    let text = recording.to_text().map_err(io::Error::other)?;
    replace(path, |mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    })
}

/// Puts a new file in the place of an older one, or leaves everything as it was.
pub(crate) fn replace(path: &Path, write: impl FnOnce(File) -> io::Result<()>) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "This is not a file name."))?;
    // Written beside the target first, because only a rename replaces a file in one step.
    let mut temporary = name.to_owned();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = path.with_file_name(temporary);
    let file = File::create_new(&temporary)?;
    let written = write(file).and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// Reads a recording. Never reads more than a recording may hold.
pub fn load(path: &Path) -> io::Result<Recording> {
    let mut bytes = vec![];
    let limit = MAX_BYTES as u64 + 1;
    File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Recording::parse(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Action, reference};
    use std::path::PathBuf;

    /// A new empty folder for one test.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("tumblekin-{name}-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        folder
    }

    fn recording() -> Recording {
        let mut recording = Recording::new(&reference::level(), 0);
        recording.note(&[Action::Fire]);
        recording
    }

    #[test]
    fn save_and_load() {
        let folder = folder("save");
        let path = folder.join("session.replay");
        fs::write(&path, "an older file").unwrap();
        save(&recording(), &path).unwrap();
        assert_eq!(load(&path).unwrap(), recording());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    /// "Save fails": the target is a folder, or lies in a folder that does not exist.
    #[test]
    fn failed_save_changes_nothing() {
        let folder = folder("fail");
        let target = folder.join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("kept"), "kept").unwrap();
        let error = save(&recording(), &target).unwrap_err();
        assert!(!error.to_string().is_empty());
        assert_eq!(fs::read_to_string(target.join("kept")).unwrap(), "kept");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        assert!(save(&recording(), &folder.join("missing/file")).is_err());
        fs::remove_dir_all(folder).unwrap();
    }

    /// "Save fails" after part of the file was written, and when no new file can be created: the
    /// older file stays as it was, and nothing else is left.
    #[test]
    fn unfinished_save_keeps_the_older_file() {
        let folder = folder("unfinished");
        let path = folder.join("session.replay");
        fs::write(&path, "an older file").unwrap();
        let full = replace(&path, |mut file| {
            file.write_all(b"half of")?;
            Err(io::Error::other("The disk is full."))
        });
        assert_eq!(full.unwrap_err().to_string(), "The disk is full.");
        assert_eq!(fs::read_to_string(&path).unwrap(), "an older file");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);

        let temporary = format!("session.replay.{}.tmp", std::process::id());
        fs::create_dir(folder.join(temporary)).unwrap();
        assert!(save(&recording(), &path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "an older file");
        fs::remove_dir_all(folder).unwrap();
    }

    /// "Damaged file": an oversized one is refused after a limited part of it was read.
    #[test]
    fn unsuitable_files() {
        let folder = folder("unsuitable");
        let path = folder.join("large");
        let large = File::create(&path).unwrap();
        large.set_len(1 << 40).unwrap(); // takes no space on the disk
        assert_eq!(
            load(&path).unwrap_err().to_string(),
            "This replay is too large."
        );
        fs::write(&path, "something else").unwrap();
        assert!(load(&path).is_err());
        assert!(load(&folder).is_err());
        assert!(load(&folder.join("missing")).is_err());
        fs::remove_dir_all(folder).unwrap();
    }
}
