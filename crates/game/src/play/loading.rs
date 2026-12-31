//! Starts levels and replays. A thread prepares them, so that a slow one cannot stop the window.
//!
//! What is ready soon starts at once. While the player waits for the rest, nothing in the game
//! moves, and nothing that the player does reaches it.

use super::*;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

/// Longest time in which the picture stands still before the loading page. The page has to be
/// there 0.5 s after the choice.
pub(crate) const PATIENCE: Duration = Duration::from_millis(300);
/// Pictures after a start whose length can still have the time of the start in it.
const FRESH: u8 = 2;

/// What the player wants to start.
pub(super) enum Wanted {
    Level(Level),
    /// The open level from its beginning.
    Again(Level),
    Replay(PathBuf),
    /// The newest replay of a folder.
    Newest(PathBuf),
}

/// A level that can start.
struct Prepared {
    level: Level,
    sim: Simulation,
    scenery: Scenery,
    /// Only for a level that is not open.
    painter: Option<Painter>,
    recording: Recording,
    playback: Option<Recording>,
}

impl Prepared {
    fn new(wanted: Wanted, library: &Library, open: &str, threads: usize) -> Result<Self, String> {
        let (level, playback) = match wanted {
            Wanted::Level(level) | Wanted::Again(level) => (level, None),
            Wanted::Replay(path) => read(&path)?,
            Wanted::Newest(folder) => read(&newest(&folder).ok_or("There is no saved replay.")?)?,
        };
        let seed = playback.as_ref().map_or(0, |recording| recording.seed);
        let sim = Simulation::new(&level, seed, threads);
        Ok(Self {
            scenery: Scenery::new(library, library.scenery(level.name), sim.terrain()),
            painter: (level.name != open).then(|| Painter::new(library, &sim)),
            recording: Recording::new(&level, seed),
            sim,
            level,
            playback,
        })
    }
}

/// The start that the player waits for.
pub(super) struct Pending {
    since: Instant,
    again: bool,
    ready: Mutex<Receiver<Result<Prepared, String>>>,
}

/// How long the player waits before the loading page, and in tests what holds the next start up.
pub(super) struct Patience {
    pub(super) most: Duration,
    #[cfg(test)]
    pub(super) held_up: Option<Mutex<Receiver<()>>>,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            // Most tests are not about the page, so they wait until the level is there.
            most: if cfg!(test) { Duration::MAX } else { PATIENCE },
            #[cfg(test)]
            held_up: None,
        }
    }
}

impl Game {
    /// Whether a level or a replay is on its way, and for how many full seconds already.
    pub fn loading(&self) -> Option<u64> {
        let pending = self.pending.as_ref()?;
        Some(pending.since.elapsed().as_secs())
    }

    /// Starts it at once if it is ready soon. Otherwise `update` starts it later.
    pub(super) fn begin(&mut self, wanted: Wanted) {
        if self.pending.is_some() {
            return;
        }
        self.drag = false;
        let again = matches!(wanted, Wanted::Again(_));
        let (tell, ready) = channel();
        let library = self.library.clone();
        let open = self.level.name;
        #[cfg(test)]
        let held_up = self.patience.held_up.take();
        thread::spawn(move || {
            #[cfg(test)]
            if let Some(go) = held_up {
                let _ = go.into_inner().unwrap().recv();
            }
            let prepared = Prepared::new(wanted, &library, open, THREADS);
            drop(library);
            // Nobody listens any more when the player has quit.
            let _ = tell.send(prepared);
        });
        self.pending = Some(Pending {
            since: Instant::now(),
            again,
            ready: Mutex::new(ready),
        });
        self.settle(self.patience.most);
    }

    /// Starts what is ready, and waits for it at most this long.
    pub(super) fn settle(&mut self, most: Duration) {
        let Some(pending) = &mut self.pending else {
            return;
        };
        let ready = pending.ready.get_mut().unwrap_or_else(|e| e.into_inner());
        let prepared = match ready.recv_timeout(most) {
            Ok(prepared) => prepared,
            Err(RecvTimeoutError::Timeout) => return,
            // The thread has failed, and has told the terminal why. The open level goes on.
            Err(RecvTimeoutError::Disconnected) => Err("The level cannot be started.".into()),
        };
        let again = pending.again;
        self.pending = None;
        self.fresh = FRESH;
        match prepared {
            Ok(prepared) if prepared.playback.is_some() => self.play_back(prepared),
            Ok(prepared) => {
                self.close_menu();
                self.playback = None;
                self.install(prepared);
                if again {
                    self.say(Sign::None, "The level starts again.");
                }
            }
            Err(reason) => self.refuse(&reason, None),
        }
    }

    /// Plays a recording from its start. Saves the running session first, unless nothing in it is
    /// new. When that fails, the session goes on.
    fn play_back(&mut self, prepared: Prepared) {
        let kept = match self.unsaved.then(|| self.store()).transpose() {
            Ok(kept) => kept,
            Err(error) => {
                let text = format!("Not opened, session not saved: {}", reason(&error));
                return self.refuse(&text, None);
            }
        };
        self.close_menu();
        self.install(prepared);
        self.set_paused(false);
        self.message = None;
        if let Some(name) = kept {
            self.say(Sign::None, &format!("Your session was saved: {name}"));
        }
    }

    fn install(&mut self, prepared: Prepared) {
        let Prepared {
            level,
            sim,
            scenery,
            painter,
            recording,
            playback,
        } = prepared;
        self.sim = sim;
        self.scenery = scenery;
        if let Some(painter) = painter {
            self.painter = painter;
            let size = self.camera.size;
            self.camera = Camera::new([level.width, level.height].map(|v| v as i32));
            self.camera.size = size;
            self.camera.at = START;
        }
        self.camera.strip = Buttons::of(&level.supply);
        self.recording = recording;
        self.playback = playback;
        self.unsaved = false;
        self.level = level;
        self.run += 1;
        self.waiting.clear();
        self.armed = 0.0;
        self.tool = self
            .tool
            .filter(|tool| self.left(*tool) != Some(Offer::Missing));
        self.ghosts.clear();
        self.pieces.clear();
        self.effects.restart();
        self.chosen = None;
        self.pacer = Pacer::default();
        self.pace = Pace::default();
    }

    /// The part of a picture's length that counts for play. The time that a start took is not made
    /// up.
    pub(super) fn length_after_start(&mut self, seconds: f64) -> f64 {
        if self.fresh == 0 {
            return seconds;
        }
        self.fresh -= 1;
        seconds.min(1.0 / f64::from(sim::TICKS_PER_SECOND))
    }

    /// Opens a recording and waits until it plays or is refused, however long that takes.
    pub(crate) fn open_and_wait(&mut self, path: &Path) {
        let usual = std::mem::replace(&mut self.patience.most, Duration::MAX);
        self.open(path);
        self.patience.most = usual;
    }
}

/// The level and the recording of a file.
fn read(path: &Path) -> Result<(Level, Option<Recording>), String> {
    let recording = replay_file::load(path).map_err(|e| reason(&e))?;
    let level = recording.suitable_level().map_err(|e| e.to_string())?;
    Ok((level, Some(recording)))
}

fn newest(folder: &Path) -> Option<PathBuf> {
    let files = fs::read_dir(folder).into_iter().flatten();
    let replay = |path: &PathBuf| path.extension().is_some_and(|e| e == "replay");
    files
        .take(MAX_FILES)
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(replay)
        .max_by_key(|path| {
            let changed = path.metadata().and_then(|m| m.modified());
            (changed.unwrap_or(SystemTime::UNIX_EPOCH), path.clone())
        })
}
