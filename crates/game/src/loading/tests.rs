//! Reads copies of the packed files in which one is missing, damaged or slow. Build the packed
//! library first.

use super::*;
use crate::library::THEME;
use crate::play::tests::folder;
use crate::shell::tests::packed;
use std::fs;

/// A copy of the packed files for one test. The files are links to the real ones, which stay as
/// they are.
pub struct Copy(pub PathBuf);

impl Copy {
    pub fn new(name: &str) -> Self {
        let copy = Self(folder(&format!("loading-{name}")));
        link(
            &packed().canonicalize().expect("a packed library"),
            &copy.packed(),
        );
        copy
    }

    pub fn packed(&self) -> PathBuf {
        self.0.join("assets/build")
    }

    /// Puts other bytes in the place of a file. Without any, it is missing.
    pub fn replace(&self, file: &str, bytes: Option<&[u8]>) {
        let path = self.packed().join(file);
        fs::remove_file(&path).unwrap();
        if let Some(bytes) = bytes {
            fs::write(path, bytes).unwrap();
        }
    }

    /// Cuts a file off after half of it.
    pub fn cut(&self, file: &str) {
        let bytes = fs::read(self.packed().join(file)).unwrap();
        self.replace(file, Some(&bytes[..bytes.len() / 2]));
    }

    /// Lets reading a file wait. The returned function lets it go on.
    pub fn hold(&self, file: &str) -> impl FnOnce() + Send + 'static {
        let path = self.packed().join(file);
        let bytes = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let made = std::process::Command::new("mkfifo").arg(&path).status();
        assert!(made.expect("mkfifo").success());
        move || fs::write(path, bytes).unwrap()
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn link(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            link(&entry.path(), &to);
        } else {
            std::os::unix::fs::symlink(entry.path(), to).unwrap();
        }
    }
}

fn problem(copy: &Copy) -> Problem {
    let folder = copy.packed();
    let mut loading = Loading::start(move || Ok(folder), || false, |_, _| panic!("no level"));
    loop {
        if let Some(ended) = loading.poll() {
            return ended.err().expect("a problem");
        }
        thread::sleep(Duration::from_millis(5));
    }
}

/// "Damaged sound", and the same for art: the player reads the file's place in the game's folder
/// and the reason, and the terminal gets the whole path and the build command.
#[test]
fn a_problem_names_the_file() {
    let music = format!("{THEME}/music.wav");
    let layer = format!("{THEME}/background-near.png");
    let cycles = format!("{THEME}/cycles.json");
    type Harm = fn(&Copy, &str);
    let missing: Harm = |copy, file| copy.replace(file, None);
    let cut: Harm = |copy, file| copy.cut(file);
    let newer: Harm = |copy, file| copy.replace(file, Some(b"{\"version\": 99}"));
    let empty: Harm = |copy, file| {
        copy.replace(
            file,
            Some(b"{\"version\":1,\"still_ms\":0,\"cycles\":[],\"roles\":{},\"colourways\":[]}"),
        )
    };
    for (i, (file, harm, reason)) in [
        (&*music, cut, "The file is too short."),
        ("shared/sound/loss.wav", missing, "No such file"),
        ("shared/sounds.json", newer, "It has version 99, not 1."),
        ("shared/atlas-0.png", missing, "No such file"),
        (&layer, cut, ""),
        (&cycles, cut, "EOF"),
        (&cycles, newer, "It has version 99, not 1."),
        (&cycles, empty, "It has no colourway."),
    ]
    .into_iter()
    .enumerate()
    {
        let copy = Copy::new(&format!("problem-{i}"));
        harm(&copy, file);
        let Problem { detail, terminal } = problem(&copy);
        let start = format!("assets/build/{file}: ");
        assert!(detail.starts_with(&start), "{detail}");
        assert!(
            detail.contains(reason) && detail.len() > start.len(),
            "{detail}"
        );
        let outside = copy.0.display().to_string();
        assert!(
            !detail.contains(&outside) && !detail.contains("cargo"),
            "{detail}"
        );
        assert!(terminal.contains(&outside), "{terminal}");
        assert!(terminal.contains(library::BUILD_COMMAND), "{terminal}");
    }
}

/// "No packed files".
#[test]
fn a_missing_folder_is_a_problem() {
    let none = || Err("nothing here".into());
    let mut loading = Loading::start(none, || false, |_, _| panic!("no level"));
    let problem = loop {
        if let Some(ended) = loading.poll() {
            break ended.err().expect("a problem");
        }
    };
    assert_eq!(problem.detail, "assets/build: The folder is missing.");
    assert_eq!(problem.terminal, "nothing here");
}

/// A thread that fails leaves no page that counts for ever.
#[test]
fn a_lost_thread_is_a_problem() {
    let folder = || Ok(packed());
    let mut loading = Loading::start(folder, || false, |_, _| panic!("on purpose"));
    let problem = loop {
        if let Some(ended) = loading.poll() {
            break ended.err().expect("a problem");
        }
        thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(problem.detail, "The level cannot be started.");
}
