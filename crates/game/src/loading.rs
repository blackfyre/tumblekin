//! Reads the packed files and prepares the game beside the window, so that the window can show what
//! is going on.

use crate::library::{self, Library};
use crate::pages::Step;
use crate::play::Game;
use crate::sounds::{self, Sounds};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

/// Longest time from the question about reduced motion to its answer. Without one the game starts
/// as on a desktop that does not know the question.
const ANSWER: Duration = Duration::from_millis(1500);
/// The folder with the packed files, inside the folder of the game.
const PACKED: &str = "assets/build";

/// Why the game cannot start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// For the player: the file inside the game's folder, and the reason.
    pub detail: String,
    /// For the terminal, with the whole path and the command that builds the files.
    pub terminal: String,
}

impl Problem {
    fn new(folder: &Path, reason: &str, terminal: String) -> Self {
        // A path outside the game's folder says nothing to the player, and can be private.
        let detail = reason.replace(&folder.display().to_string(), PACKED);
        Self { detail, terminal }
    }
}

type Loaded = Result<Box<(Game, Sounds)>, Problem>;

enum News {
    Step(Step),
    Ended(Loaded),
}

/// The game while it loads.
pub struct Loading {
    since: Instant,
    step: Step,
    news: Mutex<Receiver<News>>,
}

impl Loading {
    /// Starts to load. `folder` finds the packed files, `less_motion` asks the desktop for reduced
    /// motion, and `prepare` makes the game from the library and the answer.
    pub fn start(
        folder: impl FnOnce() -> Result<PathBuf, String> + Send + 'static,
        less_motion: impl FnOnce() -> bool + Send + 'static,
        prepare: impl FnOnce(Library, bool) -> Game + Send + 'static,
    ) -> Self {
        let (tell, news) = channel();
        let (answer, answered) = channel();
        let since = Instant::now();
        thread::spawn(move || answer.send(less_motion()));
        let less_motion = move || {
            let left = ANSWER.saturating_sub(since.elapsed());
            answered.recv_timeout(left).unwrap_or(false)
        };
        thread::spawn(move || {
            let ended = load(&tell, folder, less_motion, prepare);
            // Nobody listens any more when the player has quit.
            let _ = tell.send(News::Ended(ended));
        });
        Self {
            since,
            step: Step::Art,
            news: Mutex::new(news),
        }
    }

    pub fn step(&self) -> Step {
        self.step
    }

    pub fn elapsed(&self) -> Duration {
        self.since.elapsed()
    }

    /// Full seconds since loading began.
    pub fn seconds(&self) -> u64 {
        self.elapsed().as_secs()
    }

    /// The game or the problem, as soon as loading has ended.
    pub fn poll(&mut self) -> Option<Loaded> {
        let news = self.news.get_mut().unwrap_or_else(|e| e.into_inner());
        loop {
            match news.try_recv() {
                Ok(News::Step(step)) => self.step = step,
                Ok(News::Ended(ended)) => return Some(ended),
                Err(TryRecvError::Empty) => return None,
                // The thread has failed, and has told the terminal why.
                Err(TryRecvError::Disconnected) => {
                    let detail = match self.step {
                        Step::Art => "The art cannot be used.",
                        Step::Sound => "The sound cannot be used.",
                        Step::Level => "The level cannot be started.",
                    };
                    return Some(Err(Problem {
                        detail: detail.into(),
                        terminal: detail.into(),
                    }));
                }
            }
        }
    }
}

fn load(
    tell: &Sender<News>,
    folder: impl FnOnce() -> Result<PathBuf, String>,
    less_motion: impl FnOnce() -> bool,
    prepare: impl FnOnce(Library, bool) -> Game,
) -> Loaded {
    let step = |step: Step| {
        let _ = tell.send(News::Step(step));
    };
    step(Step::Art);
    let folder = folder().map_err(|terminal| Problem {
        detail: format!("{PACKED}: The folder is missing."),
        terminal,
    })?;
    let library = library::read(&folder, None)
        .map_err(|reason| Problem::new(&folder, &reason, library::unusable(&reason)))?;
    step(Step::Sound);
    let sounds = sounds::read(&folder)
        .map_err(|reason| Problem::new(&folder, &reason, sounds::unusable(&reason)))?;
    step(Step::Level);
    Ok(Box::new((prepare(library, less_motion()), sounds)))
}

#[cfg(test)]
pub(crate) mod tests;
