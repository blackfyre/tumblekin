//! What the player sees and does, without a window.
//!
//! The game turns commands into actions, and only [`Simulation::step`] changes the simulation.
//! An action holds a position in the level, so replays do not depend on the camera.

use crate::camera::Camera;
use crate::effects::{Effect, Effects};
use crate::library::{Library, SCALE};
use crate::menu::Menu;
use crate::painter::{Ghost, PIECES, Painter, Pen, Pieces, View, length};
use crate::replay_file;
use crate::scenery::Scenery;
use crate::settings::{MAX_VOLUME, Setting, Settings, Store};
use crate::strip::{self, Button, Buttons, Look, Page, Sign, Strip};
use draw::Image;
use palette::Colour;
use sim::replay::Recording;
use sim::{
    Action, Cause, Clearing, CrateKind, Facing, Level, MAX_CRATES, MAX_PARTICLES, MAX_WALKERS,
    Offer, Pacer, Refusal, Report, Simulation, Skill, State, Vector,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

mod loading;
mod menu;
mod pace;

#[cfg(test)]
pub(crate) use loading::PATIENCE;
use loading::{Patience, Pending, Wanted};
use pace::Pace;

/// The simulation's speed was measured with this many threads.
const THREADS: usize = 4;
/// Half the width of the circle that the tool removes, in cells. The cursor has this size.
const REMOVE_RADIUS: i32 = 6;
/// Ticks between two uses of a tool whose button is held.
const REPEAT: u32 = 4;
/// Most actions that wait for the next tick.
const MAX_WAITING: usize = 200;
/// Cells around a walker's outline in which the pointer still finds it.
const NEAR: f32 = 3.0;
/// Ticks in which the picture of a lost walker fades out.
const FADE: u32 = 30;
/// Seconds that a message stays.
const MESSAGE: f64 = 5.0;
/// Seconds after the first use of Clear all in which a second one starts it.
const ARMED: f64 = 3.0;
/// Ticks from the start of a level in which the strip names the key for all keys.
const HINT: u32 = 10 * sim::TICKS_PER_SECOND;
/// Seconds that the sign at the place of a refused action stays.
const SIGN: f64 = 1.0;
/// Height of the marker over the highlighted walker, in cells. The signs of what it has learnt
/// stand on it.
const MARKER: f32 = 6.0;
/// How much higher they stand above a walker whose aid for Soft landing is open.
const AID: f32 = 12.0;
/// Art pixels between the aim and the edge of the view.
const MARGIN: i32 = 60;
/// Art pixels that the aim moves in a second, slowly and fast.
const AIM_SPEED: [f64; 2] = [120.0, 480.0];
/// Where the camera starts: the hatch and the surface of the pool are in view.
const START: [i32; 2] = [0, 118];
/// Files looked at when the newest replay is searched.
const MAX_FILES: usize = 10_000;
const NOT_OFFERED: &str = "this level does not offer it.";
const NOBODY: &str = "no walker is there.";
/// Said once in a session, when the bucket of the catapult first keeps a walker. The player calls it
/// the basket.
const BASKET: &str = "With no tool chosen, click the basket to let walkers out.";
/// Said once in a session, when the sound is first on.
const NO_DEVICE: &str = "No sound device was found. The game goes on without sound.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// What a button of the strip or its key does.
    Press(Button),
    /// Uses the selected tool where the player aims.
    Use,
    /// Pauses, or goes on.
    Pause,
    /// Chooses the next or the previous walker.
    Choose {
        back: bool,
    },
    /// Changes the colours of the level.
    Colourway,
    /// Lets the colours move, or holds them still.
    Cycling,
    /// Turns all sound on or off.
    Sound,
    /// Turns the music off, or on at its last volume. Effects stay.
    Music,
    /// Changes between full screen and window.
    Screen,
    /// Saves a replay.
    Save,
    /// Plays the newest replay.
    Open,
    Help,
    /// An arrow in the menu, to the right and downwards. Elsewhere arrows are [`Held`].
    Arrow([i32; 2]),
    /// Goes back in the menu, closes the help, stops a replay, puts the tool away, or opens the
    /// menu.
    Leave,
}

/// What the player holds down during a frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Held {
    /// Directions for the camera and for the aim: -1, 0 or 1, downwards and to the right.
    pub scroll: [i32; 2],
    pub aim: [i32; 2],
    pub fast: bool,
    /// The key that uses a tool.
    pub using: bool,
    /// The main button of the mouse.
    pub dragging: bool,
}

struct Message {
    sign: Sign,
    text: String,
    left: f64,
    /// Where in the level something was refused.
    at: Option<Vector>,
}

pub struct Game {
    library: Arc<Library>,
    pub(crate) level: Level,
    /// The folder for recordings. It is empty when no folder is known.
    replays: PathBuf,
    sim: Simulation,
    painter: Painter,
    scenery: Scenery,
    recording: Recording,
    /// The recording that is played instead of the player's actions.
    playback: Option<Recording>,
    pacer: Pacer,
    pace: Pace,
    /// A level or a replay that a thread prepares.
    pending: Option<Pending>,
    patience: Patience,
    /// Pictures whose length can still have the time of a start in it.
    fresh: u8,
    /// Rises with each new simulation.
    run: u32,
    paused: bool,
    waiting: Vec<Action>,
    /// Whether the player's own actions are part of this session and in no file yet.
    unsaved: bool,
    held: bool,
    /// Whether the main button of the mouse went down in the level, and is still down.
    drag: bool,
    ghosts: Vec<Ghost>,
    pieces: Vec<Pieces>,
    effects: Effects,

    pub camera: Camera,
    /// The selected tool.
    tool: Option<Button>,
    crate_kind: CrateKind,
    /// Seconds in which another use of Clear all starts it. 0 when it has not been used.
    armed: f64,
    /// The pointer's place in the picture. `None` while the player aims with keys.
    pointer: Option<[i32; 2]>,
    /// The aim of the keys, as a pixel of the level.
    aim: Option<[f64; 2]>,
    /// The walker chosen with a key.
    chosen: Option<u32>,
    message: Option<Message>,
    help: bool,
    menu: Option<Menu>,
    /// Seconds until the menu may open again.
    menu_waits: f64,
    /// Whether the key that uses a tool has been down since the menu closed.
    enter_waits: bool,
    quit: bool,

    settings: Settings,
    /// Where changed settings are kept. Without it they last for the session.
    store: Option<Store>,
    /// Whether the game has found no sound device, and whether the player still has to be told.
    no_device: bool,
    untold: bool,
    /// Whether the player has been told how to open the bucket.
    knows_basket: bool,
    /// The last volume of the music above 0.
    last_music: u8,
    /// Time of the cycle clock, in nanoseconds. The simulation never reads it.
    clock: u64,
}

impl Game {
    /// Starts a level. `replays` is the folder for recordings, or empty when none
    /// is known.
    pub fn new(library: Library, level: Level, replays: PathBuf) -> Self {
        let sim = Simulation::new(&level, 0, THREADS);
        let mut camera = Camera::new([level.width, level.height].map(|v| v as i32));
        camera.at = START;
        camera.strip = Buttons::of(&level.supply);
        Self {
            painter: Painter::new(&library, &sim),
            scenery: Scenery::new(&library, library.scenery(level.name), sim.terrain()),
            recording: Recording::new(&level, 0),
            playback: None,
            pacer: Pacer::default(),
            pace: Pace::default(),
            pending: None,
            patience: Patience::default(),
            fresh: 0,
            run: 0,
            paused: false,
            waiting: vec![],
            unsaved: false,
            held: false,
            drag: false,
            ghosts: vec![],
            pieces: vec![],
            effects: Effects::default(),
            camera,
            tool: None,
            crate_kind: CrateKind::Light,
            armed: 0.0,
            pointer: None,
            aim: None,
            chosen: None,
            message: None,
            help: false,
            menu: None,
            menu_waits: 0.0,
            enter_waits: false,
            quit: false,
            settings: Settings::default(),
            store: None,
            last_music: MAX_VOLUME,
            clock: 0,
            no_device: false,
            untold: false,
            knows_basket: false,
            sim,
            library: Arc::new(library),
            level,
            replays,
        }
    }

    pub fn sim(&self) -> &Simulation {
        &self.sim
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn recording(&self) -> &Recording {
        &self.recording
    }

    /// The message in the strip.
    pub fn message(&self) -> Option<&str> {
        self.message.as_ref().map(|m| m.text.as_str())
    }

    /// The effects of what happened since the last call, for the picture that shows it.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        self.effects.take()
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    // These five apply to the session. Only what the player changes is kept.

    /// Turns the sound off before the start.
    pub fn mute(&mut self) {
        self.settings.sound = false;
    }

    /// The game has found no sound device. The player is told when the sound is on.
    pub fn no_sound_device(&mut self) {
        self.untold |= !self.no_device;
        self.no_device = true;
    }

    pub fn set_full_screen(&mut self, on: bool) {
        self.settings.full_screen = on;
    }

    pub fn set_cycling(&mut self, on: bool) {
        self.settings.cycling = on;
    }

    pub fn set_colourway(&mut self, colourway: usize) {
        self.settings.colourway = colourway % self.library.colourways();
    }

    // ── Commands ────────────────────────────────────────────────────────

    /// The pointer's place in the picture.
    pub fn pointer(&self) -> Option<[i32; 2]> {
        self.pointer
    }

    /// The pointer moved to this place in the picture, or left it.
    pub fn point(&mut self, place: Option<[i32; 2]>) {
        self.pointer = place;
        if self.pending.is_some() {
            return;
        }
        if place.is_some() {
            self.aim = None;
            self.chosen = None;
        }
        self.point_in_menu();
    }

    /// The main button of the mouse went down. `size` is that of the picture.
    pub fn click(&mut self, size: [i32; 2]) {
        self.drag = false;
        let Some(place) = self.pointer.filter(|_| self.pending.is_none()) else {
            return;
        };
        if self.help {
            self.help = self.help_page(size).holds(place);
            return;
        }
        if self.menu.is_some() {
            self.click_in_menu(place, size);
            return;
        }
        match self.camera.strip.at(place, size) {
            Some(button) => self.command(Command::Press(button)),
            None if self.camera.level_pixel(place).is_some() => {
                self.drag = true;
                self.command(Command::Use);
            }
            None => {}
        }
    }

    pub fn command(&mut self, command: Command) {
        if self.pending.is_some() {
            return;
        }
        if self.menu.is_some() {
            self.command_in_menu(command);
            return;
        }
        // Whoever goes on playing has read the help.
        let beside = [
            Command::Help,
            Command::Leave,
            Command::Colourway,
            Command::Cycling,
            Command::Sound,
            Command::Music,
            Command::Screen,
        ];
        self.help &= beside.contains(&command);
        match command {
            Command::Press(button) => self.press(button),
            Command::Use => self.use_tool(),
            Command::Pause => self.set_paused(!self.paused),
            Command::Choose { back } => self.choose(back),
            Command::Colourway => self.change(Setting::Colours, 1),
            Command::Cycling => self.change(Setting::Cycling, 1),
            Command::Sound => self.change(Setting::Sound, 1),
            Command::Music => self.switch_music(),
            Command::Screen => self.change(Setting::Screen, 1),
            Command::Save => self.save(),
            Command::Open => self.open_newest(),
            Command::Arrow(_) => {}
            Command::Help => self.help = !self.help,
            Command::Leave => {
                if self.help {
                    self.help = false;
                } else if self.playback.take().is_some() {
                    self.say(Sign::None, "Replay stopped. You can go on.");
                } else if self.tool.is_some() || self.chosen.is_some() {
                    self.tool = None;
                    self.chosen = None;
                } else {
                    self.open_menu();
                }
            }
        }
    }

    fn press(&mut self, button: Button) {
        if self.left(button) == Some(Offer::Missing) {
            self.refuse(&format!("{button}: {NOT_OFFERED}"), None);
            return;
        }
        match button {
            Button::Crate if self.tool == Some(Button::Crate) => {
                self.crate_kind = match self.crate_kind {
                    CrateKind::Light => CrateKind::Heavy,
                    CrateKind::Heavy => CrateKind::Light,
                };
                self.message = None;
            }
            Button::Dig
            | Button::Bridge
            | Button::Block
            | Button::Swim
            | Button::SoftLanding
            | Button::Tunnel
            | Button::Crate
            | Button::Pour
            | Button::Remove => {
                self.tool = Some(button);
                self.message = None;
            }
            Button::Spawn => self.act(Action::Spawn),
            Button::Fire => self.act(Action::Fire),
            Button::Clear => self.clear(),
            Button::Pause => self.set_paused(true),
            Button::Resume => self.set_paused(false),
            Button::Step if self.paused => self.tick(),
            Button::Step => self.refuse("Pause first, then go tick by tick.", None),
            Button::Reset => self.begin(Wanted::Again(self.level.clone())),
            Button::Menu => self.open_menu(),
        }
    }

    /// How often the simulation still accepts what a button does, if that uses something up.
    fn left(&self, button: Button) -> Option<Offer> {
        button.item().map(|item| self.sim.supply().offer(item))
    }

    /// Clear all: the first use asks for a second one, which starts the countdown. One more use
    /// calls it off.
    fn clear(&mut self) {
        let armed = std::mem::take(&mut self.armed) > 0.0;
        if self.playback.is_some() || self.waiting.len() == MAX_WAITING {
            self.act(Action::Clear); // which says why not
        } else if matches!(self.sim.clearing(), Some(Clearing::WindingDown(_))) {
            self.refuse("Clear all: every walker winds down already.", None);
        } else if self.is_counting_down() {
            self.act(Action::Clear);
            self.say(Sign::None, "Clear all is called off.");
        } else if self.sim.walkers().is_empty() {
            self.refuse(&format!("Clear all: {NOBODY}"), None);
        } else {
            self.message = None;
            if armed {
                self.act(Action::Clear);
            } else {
                self.armed = ARMED;
            }
        }
    }

    /// Whether the countdown of Clear all runs after the next tick. While the game is paused, the
    /// player's choice waits.
    fn is_counting_down(&self) -> bool {
        let runs = matches!(self.sim.clearing(), Some(Clearing::Countdown(_)));
        let waiting = self.waiting.iter().filter(|a| **a == Action::Clear);
        runs ^ (waiting.count() % 2 == 1)
    }

    /// The seconds that the countdown still takes.
    fn seconds_to_clear(&self) -> Option<u32> {
        match self.sim.clearing() {
            Some(Clearing::Countdown(left)) if self.is_counting_down() => {
                Some(left.div_ceil(sim::TICKS_PER_SECOND))
            }
            // The second use came in this picture, and the next tick starts the countdown.
            None if !self.paused && self.is_counting_down() => {
                Some(sim::CLEAR_COUNTDOWN.div_ceil(sim::TICKS_PER_SECOND))
            }
            _ => None,
        }
    }

    /// What the player has to know about Clear all at the moment.
    fn clear_text(&self) -> Option<String> {
        let paused = if self.paused { "Paused. " } else { "" };
        let stops = if self.playback.is_some() {
            ""
        } else {
            " X stops it."
        };
        if self.armed > 0.0 {
            return Some("Clear all: use it again now, and every walker winds down.".into());
        }
        if let Some(seconds) = self.seconds_to_clear() {
            return Some(format!("{paused}Clear all in {seconds} s.{stops}"));
        }
        if matches!(self.sim.clearing(), Some(Clearing::WindingDown(_))) {
            return Some(format!("{paused}Clear all: some are still in the air."));
        }
        let waits = self.is_counting_down();
        waits.then(|| format!("Paused. Clear all begins when you go on.{stops}"))
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.pacer = Pacer::default();
    }

    /// Lets an action wait for the next tick.
    fn act(&mut self, action: Action) {
        if self.playback.is_some() {
            self.refuse("A replay is playing. Esc stops it.", None);
        } else if self.waiting.len() == MAX_WAITING {
            self.refuse("Too many commands wait already.", None);
        } else {
            self.waiting.push(action);
        }
    }

    fn use_tool(&mut self) {
        let Some(tool) = self.tool else {
            if self.aims_at_bucket() {
                self.message = None;
                self.knows_basket = true;
                self.act(Action::Bucket);
            } else {
                self.refuse("Choose a skill or a tool first.", None);
            }
            return;
        };
        if let Some(skill) = skill(tool) {
            match self.target() {
                Some(walker) => {
                    let blocks = |w: &&sim::Walker| w.id == walker && w.state == State::Block;
                    let blocks = self.sim.walkers().iter().any(|w| blocks(&w));
                    self.act(if skill == Skill::Block && blocks {
                        Action::Release { walker }
                    } else {
                        Action::Assign { walker, skill }
                    });
                }
                None => {
                    let at = self.aimed();
                    let way = if at.is_some_and(|at| self.sim.is_on_bucket(at)) {
                        " For the basket itself, press Esc first."
                    } else {
                        ""
                    };
                    self.refuse(&format!("{tool}: point at a walker.{way}"), at);
                }
            }
        } else if let Some(action) = self.placed(tool) {
            self.act(action);
        }
    }

    /// The action of a tool that works at a place.
    fn placed(&self, tool: Button) -> Option<Action> {
        let at = self.aimed()?;
        let (x, y) = (at.x.floor() as i32, at.y.floor() as i32);
        match tool {
            Button::Crate => Some(Action::Crate {
                kind: self.crate_kind,
                x: at.x.round() as i32,
                y: at.y.round() as i32,
            }),
            Button::Pour => Some(Action::Pour { x, y }),
            Button::Remove => Some(Action::Carve {
                x,
                y,
                radius: REMOVE_RADIUS,
            }),
            _ => None,
        }
    }

    /// Where the player aims, as a pixel of the level.
    fn aimed_pixel(&self) -> Option<[i32; 2]> {
        if let Some(walker) = self.chosen_walker() {
            return Some(self.camera.pixel(self.sim.walker_pose(walker).translation));
        }
        match self.aim {
            Some(aim) => Some(aim.map(|v| v as i32)),
            None => self.camera.level_pixel(self.pointer?),
        }
    }

    fn aimed(&self) -> Option<Vector> {
        self.aimed_pixel().map(|pixel| self.camera.position(pixel))
    }

    /// Whether using what the player aims at opens or closes the bucket. A selected skill or tool,
    /// or a chosen walker, means something else.
    fn aims_at_bucket(&self) -> bool {
        let on = |at| self.sim.is_on_bucket(at);
        self.tool.is_none() && self.chosen.is_none() && self.aimed().is_some_and(on)
    }

    fn chosen_walker(&self) -> Option<&sim::Walker> {
        let chosen = self.chosen?;
        self.sim.walkers().iter().find(|w| w.id == chosen)
    }

    /// The walker that would receive a skill now: the chosen one, or the nearest to the aim.
    pub fn target(&self) -> Option<u32> {
        if let Some(walker) = self.chosen_walker() {
            return Some(walker.id);
        }
        let at = self.aimed()?;
        let away = |w: &sim::Walker| (self.sim.walker_pose(w).translation - at).abs();
        let found = self.sim.walkers().iter().filter(|w| {
            let away = away(w);
            away.x <= 3.0 + NEAR && away.y <= 5.0 + NEAR
        });
        let nearest = found.min_by(|a, b| away(a).length().total_cmp(&away(b).length()));
        nearest.map(|w| w.id)
    }

    fn choose(&mut self, back: bool) {
        // Walkers are listed in the order in which they came.
        let walkers = self.sim.walkers();
        let last = walkers.len().checked_sub(1);
        let now = walkers.iter().position(|w| Some(w.id) == self.chosen);
        let next = match (now, last) {
            (_, None) => {
                self.refuse("There is no walker to choose.", None);
                return;
            }
            (None, Some(last)) => {
                if back {
                    last
                } else {
                    0
                }
            }
            (Some(now), Some(last)) if back => now.checked_sub(1).unwrap_or(last),
            (Some(now), Some(last)) => {
                if now == last {
                    0
                } else {
                    now + 1
                }
            }
        };
        self.chosen = Some(walkers[next].id);
        self.aim = None;
    }

    // ── Time ────────────────────────────────────────────────────────────

    /// Advances everything by the length of a frame.
    pub fn update(&mut self, seconds: f64, held: Held) {
        if self.pending.is_some() {
            self.armed = (self.armed - seconds).max(0.0);
            self.settle(std::time::Duration::ZERO);
            return;
        }
        let seconds = self.length_after_start(seconds);
        self.drag &= held.dragging;
        self.enter_waits &= held.using;
        self.held = (held.using && !self.enter_waits) || self.drag;
        self.menu_waits -= seconds;
        self.armed = (self.armed - seconds).max(0.0);
        if self.settings.cycling {
            self.clock += (seconds * 1e9) as u64;
        }
        // A page of the menu does not change by itself, so its message stays.
        if self.menu.is_none()
            && let Some(message) = &mut self.message
        {
            message.left -= seconds;
            if message.left <= 0.0 {
                self.message = None;
            }
        }
        // It waits until the player has had the time for another message.
        if self.untold && self.settings.sound && self.message.is_none() && !self.help {
            self.untold = false;
            self.say(Sign::None, NO_DEVICE);
        }
        self.tell_of_basket();
        if self.help || self.menu.is_some() {
            return;
        }
        if !self.paused {
            let ticks = self.pacer.ticks(seconds);
            for _ in 0..ticks {
                self.tick();
            }
            self.pace.count(seconds, ticks);
        }
        self.camera.scroll(held.scroll, self.pointer, seconds);
        self.move_aim(held, seconds);
    }

    fn tell_of_basket(&mut self) {
        let free = self.message.is_none() && !self.help && self.menu.is_none();
        if self.knows_basket || !free || self.playback.is_some() {
            return;
        }
        if self.sim.walkers().iter().any(|w| self.sim.is_kept(w)) {
            self.knows_basket = true;
            self.say(Sign::None, BASKET);
        }
    }

    fn move_aim(&mut self, held: Held, seconds: f64) {
        if held.aim != [0, 0] {
            let middle = [0, 1].map(|i| self.camera.at[i] + self.camera.size[i] / 2);
            let from = self.aimed_pixel().unwrap_or(middle).map(f64::from);
            let from = self.aim.unwrap_or(from);
            self.pointer = None;
            self.chosen = None;
            let way = AIM_SPEED[usize::from(held.fast)] * seconds.min(0.1);
            let last = [self.level.width, self.level.height].map(|v| v as f64 * f64::from(SCALE));
            self.aim = Some([0, 1].map(|i| {
                let to = from[i] + f64::from(held.aim[i]) * way;
                to.clamp(0.0, last[i] - 1.0)
            }));
        }
        // The camera keeps the aim of the keys in view, but it can still be scrolled away.
        let moved = held.aim != [0, 0] || (self.chosen.is_some() && held.scroll == [0, 0]);
        if moved && let Some(pixel) = self.aimed_pixel() {
            self.camera.show(pixel, MARGIN);
        }
    }

    /// Advances the simulation by one tick.
    fn tick(&mut self) {
        let tick = self.sim.tick();
        let actions = match &self.playback {
            Some(playback) => playback.at(tick).collect(),
            None => {
                let repeats = matches!(self.tool, Some(Button::Pour | Button::Remove));
                if self.held && repeats && !self.paused && tick.is_multiple_of(REPEAT) {
                    let over_strip = self.pointer.is_some() && self.aimed_pixel().is_none();
                    let action = self.tool.and_then(|tool| self.placed(tool));
                    if !over_strip && self.waiting.is_empty() {
                        self.waiting.extend(action);
                    }
                }
                std::mem::take(&mut self.waiting)
            }
        };
        // A walker that is lost is no longer there after the step.
        let before: Vec<(u32, Vector, Vector)> = self
            .sim
            .walkers()
            .iter()
            .map(|w| (w.id, self.sim.walker_pose(w).translation, w.feet))
            .collect();
        self.unsaved |= self.playback.is_none() && !actions.is_empty();
        let report = self.sim.step(&actions);
        self.recording.note(&actions);
        self.effects
            .after_tick(&actions, &report, self.sim.walkers());
        self.scenery.update(self.sim.terrain());
        self.keep_ghosts(&report, &before);
        let now = self.sim.tick();
        self.pieces.retain(|pieces| now < pieces.since + PIECES);
        self.pieces.extend(report.broken.iter().map(|of| Pieces {
            of: *of,
            since: now,
        }));
        if !report.broken.is_empty() {
            self.say(Sign::None, "The catapult's arm broke a crate.");
        }
        if let Some((i, refusal)) = report.refused.last() {
            self.explain(actions[*i], *refusal);
        }
        let ended = |p: &Recording| self.sim.tick() >= p.ticks();
        if self.playback.as_ref().is_some_and(ended) {
            self.playback = None;
            self.set_paused(true);
            self.say(Sign::None, "The replay has ended.");
        }
    }

    /// Keeps the pictures of walkers that have just left the simulation.
    fn keep_ghosts(&mut self, report: &Report, before: &[(u32, Vector, Vector)]) {
        let now = self.sim.tick();
        let library = &self.library;
        self.ghosts.retain(|ghost| {
            let ends = ghost.since + length(library.sprite(ghost.asset)) + ghost.fade;
            now < ends
        });
        for loss in &report.lost {
            let middle = before.iter().find(|(id, ..)| *id == loss.walker);
            let (asset, at) = match loss.cause {
                Cause::Impact | Cause::Cleared { afloat: false } => ("walker.impact", loss.feet),
                Cause::Drowned | Cause::Tired | Cause::Cleared { afloat: true } => (
                    "walker.lost-in-water",
                    middle.map_or(loss.feet, |(_, middle, _)| *middle),
                ),
                // It is outside the view.
                Cause::LeftLevel => continue,
            };
            self.ghosts.push(Ghost {
                asset,
                at,
                mirror: loss.facing == Facing::Left,
                since: now,
                fade: FADE,
            });
        }
        for (_, _, feet) in before.iter().filter(|(id, ..)| report.rescued.contains(id)) {
            self.ghosts.push(Ghost {
                asset: "walker.rescued",
                at: *feet,
                mirror: false,
                since: now,
                fade: 0,
            });
        }
    }

    // ── Replays ─────────────────────────────────────────────────────────

    /// Writes the session into a new file, and returns its name.
    fn store(&mut self) -> std::io::Result<String> {
        if self.replays.as_os_str().is_empty() {
            return Err(std::io::Error::other("no folder for replays is known."));
        }
        fs::create_dir_all(&self.replays)?;
        let names = (1..=MAX_FILES).map(|i| format!("session-{i:04}.replay"));
        let mut free = names.filter(|name| !self.replays.join(name).exists());
        let name = free.next().ok_or(std::io::ErrorKind::StorageFull)?;
        replay_file::save(&self.recording, &self.replays.join(&name))?;
        self.unsaved = false;
        Ok(name)
    }

    fn save(&mut self) {
        match self.store() {
            Ok(name) => self.say(Sign::None, &format!("Saved: {name}")),
            Err(error) => self.refuse(&format!("Not saved: {}", reason(&error)), None),
        }
    }

    fn open_newest(&mut self) {
        self.begin(Wanted::Newest(self.replays.clone()));
    }

    /// Plays a recording from its start.
    pub fn open(&mut self, path: &Path) {
        self.begin(Wanted::Replay(path.into()));
    }

    // ── Messages ────────────────────────────────────────────────────────

    fn say(&mut self, sign: Sign, text: &str) {
        self.message = Some(Message {
            sign,
            text: text.into(),
            left: MESSAGE,
            at: None,
        });
    }

    fn refuse(&mut self, text: &str, at: Option<Vector>) {
        self.effects.add(Effect::Refusal);
        self.say(Sign::Refused, text);
        if let Some(message) = &mut self.message {
            message.at = at;
        }
    }

    /// Tells the player why an action changed nothing.
    fn explain(&mut self, action: Action, refusal: Refusal) {
        let walker = |id: u32| self.sim.walkers().iter().find(|w| w.id == id);
        let (name, at) = match action {
            Action::Spawn => ("Spawn", None),
            Action::Crate { x, y, .. } => ("Crate", Some((x, y))),
            Action::Pour { x, y } => ("Pour", Some((x, y))),
            Action::Carve { x, y, .. } => ("Remove", Some((x, y))),
            Action::Fire => ("Fire", None),
            Action::Bucket => ("Basket", None),
            Action::Clear => ("Clear all", None),
            Action::Release { .. } => ("Block", None),
            Action::Assign { skill, .. } => (
                match skill {
                    Skill::Dig => "Dig",
                    Skill::Bridge => "Bridge",
                    Skill::Block => "Block",
                    Skill::Swim => "Swim",
                    Skill::SoftLanding => "Soft landing",
                    Skill::Tunnel => "Tunnel",
                },
                None,
            ),
        };
        let who = match action {
            Action::Assign { walker: id, .. } | Action::Release { walker: id } => walker(id),
            _ => None,
        };
        let at = at.map(|(x, y)| Vector::new(x as f32, y as f32));
        let at = at.or(who.map(|w| self.sim.walker_pose(w).translation));
        let reason = match refusal {
            Refusal::WalkerLimit => format!("{MAX_WALKERS} walkers are the limit."),
            Refusal::CrateLimit => format!("{MAX_CRATES} crates are the limit."),
            Refusal::LiquidLimit => format!("{MAX_PARTICLES} drops are the limit."),
            Refusal::NotFree if action == Action::Spawn => "the hatch is not free.".into(),
            Refusal::NotFree => "this place is not free.".into(),
            Refusal::NothingToRemove => "nothing to remove here.".into(),
            Refusal::NotReady if action == Action::Bucket => "wait until the arm is down.".into(),
            Refusal::NotReady => "the catapult is not ready.".into(),
            Refusal::NoSuchWalker => "that walker is gone.".into(),
            Refusal::NotOnGround => match who.map(|w| w.state) {
                Some(State::Body { afloat: true, .. }) => "that walker is in the water.".into(),
                Some(State::Recover { .. }) => "that walker is getting up.".into(),
                _ => "that walker is in the air.".into(),
            },
            Refusal::NotPossible if name == "Swim" => "that walker can swim already.".into(),
            Refusal::NotPossible if name == "Soft landing" => {
                "that walker has learnt it already.".into()
            }
            Refusal::NotPossible if name == "Tunnel" => {
                if who.is_some_and(|w| matches!(w.state, State::Tunnel { .. })) {
                    "that walker does it already.".into()
                } else {
                    "no ground to go through close ahead.".into()
                }
            }
            Refusal::NotPossible => "not possible for that walker.".into(),
            Refusal::NotOffered => NOT_OFFERED.into(),
            Refusal::UsedUp => "none is left in this level.".into(),
            Refusal::Clearing => "not while Clear all is running.".into(),
            Refusal::NobodyThere => NOBODY.into(),
        };
        self.refuse(&format!("{name}: {reason}"), at);
        let limit = [
            Refusal::WalkerLimit,
            Refusal::CrateLimit,
            Refusal::LiquidLimit,
        ];
        if limit.contains(&refusal)
            && let Some(message) = &mut self.message
        {
            message.sign = Sign::Limit;
        }
    }

    // ── The picture ─────────────────────────────────────────────────────

    /// The colours of the moment.
    pub fn colours(&self) -> Vec<Colour> {
        let still = u64::from(self.library.still_ms) * 1_000_000;
        let clock = if self.settings.cycling {
            self.clock
        } else {
            still
        };
        let tension = self.sim.catapult().map_or(0.0, |c| c.tension());
        self.library
            .colours(self.settings.colourway, clock, tension)
    }

    /// Draws everything into a picture of palette numbers.
    pub fn paint(&mut self, to: &mut Image) {
        let size = [to.w as i32, to.h as i32];
        self.painter.paint(
            to,
            &self.library,
            &View {
                sim: &self.sim,
                run: self.run,
                camera: self.camera.at,
                scenery: &self.scenery.places,
                fallen: &self.scenery.fallen,
                ghosts: &self.ghosts,
                pieces: &self.pieces,
                lit: self.target(),
            },
        );
        self.paint_signs(to);
        self.paint_strip(to, size);
        if self.help {
            self.help_page(size).draw(to, &self.library);
        } else {
            self.paint_menu(to);
        }
        self.paint_cursor(to);
    }

    /// The highlighted walker, who has learnt the selected skill, and the place of a refused
    /// action.
    fn paint_signs(&self, to: &mut Image) {
        let mut pen = Pen {
            to,
            camera: self.camera.at,
            height: self.level.height as i32,
        };
        let skill = self.tool.and_then(skill).is_some() || self.chosen.is_some();
        let target = self.target().filter(|_| skill);
        for walker in self.sim.walkers() {
            let marked = Some(walker.id) == target;
            let mut above = self.sim.walker_pose(walker).translation + Vector::new(0.0, 7.5);
            if walker.aid_is_open() {
                above.y += AID;
            }
            if marked {
                let marker = &self.library.sprite("marker.walker").frames[0];
                pen.sprite(marker, above, false);
                above.y += MARKER;
            }
            for (learnt, button, sign) in [
                (walker.can_swim(), Button::Swim, "marker.swim"),
                (
                    walker.can_land_softly(),
                    Button::SoftLanding,
                    "marker.soft-landing",
                ),
            ] {
                if learnt && (marked || self.tool == Some(button)) {
                    pen.sprite(&self.library.sprite(sign).frames[0], above, false);
                    above.y += MARKER;
                }
            }
            // It has the order, but does not remove anything yet.
            if matches!(walker.state, State::Tunnel { floor: None, .. }) {
                let sign = &self.library.sprite("marker.tunnel").frames[0];
                pen.sprite(sign, above, walker.facing == Facing::Left);
            }
        }
        if let Some(Message {
            at: Some(at), left, ..
        }) = self.message
            && left > MESSAGE - SIGN
        {
            pen.sprite(&self.library.sprite("hud.refused").frames[0], at, false);
        }
    }

    fn paint_strip(&self, to: &mut Image, size: [i32; 2]) {
        let sim = &self.sim;
        // The page of the menu shows the message, and takes every click.
        let used = self.menu.is_none();
        let buttons = &self.camera.strip;
        let hovered = self.pointer.and_then(|p| buttons.at(p, size));
        let hovered = hovered.filter(|_| used);
        let message = self.message.as_ref().filter(|_| used);
        let look = |button: Button| {
            let limit = match button {
                Button::Spawn => sim.walkers().len() >= MAX_WALKERS,
                Button::Crate => sim.crates().len() >= MAX_CRATES,
                Button::Pour => sim.liquid().positions().len() >= MAX_PARTICLES,
                _ => false,
            };
            let used_up = self.left(button) == Some(Offer::Left(0));
            let ends = matches!(sim.clearing(), Some(Clearing::WindingDown(_)));
            let counts = self.is_counting_down();
            let unavailable = match button {
                Button::Spawn => ends || counts,
                Button::Clear => ends || !counts && sim.walkers().is_empty(),
                Button::Fire => !sim.catapult().is_some_and(|c| c.is_ready()),
                Button::Pause => self.paused,
                Button::Resume | Button::Step => !self.paused,
                _ => false,
            };
            let clears = self.armed > 0.0 || counts;
            if used_up {
                Look::Unavailable
            } else if limit {
                Look::Limit
            } else if unavailable {
                Look::Unavailable
            } else if self.tool == Some(button) || button == Button::Clear && clears {
                Look::Selected
            } else {
                Look::Idle
            }
        };
        let (sign, text) = match (message, hovered) {
            _ if used && let Some(clear) = self.clear_text() => {
                // Both can matter: what Clear all does, and why something else was refused.
                let sign = message.map_or(Sign::None, |m| m.sign);
                let more = match message {
                    Some(message) => format!(" {}", message.text),
                    None if self.playback.is_some() => format!(" {}", self.hint()),
                    None => String::new(),
                };
                (sign, clear + &more)
            }
            // It can be about the button on which the pointer still rests.
            (Some(message), _) => (message.sign, message.text.clone()),
            (None, Some(button)) => (Sign::None, button.label().to_owned()),
            (None, None) => (Sign::None, self.hint()),
        };
        let count = |button| match self.left(button) {
            Some(Offer::Left(left)) => Some(left.into()),
            _ => None,
        };
        let seconds = self.seconds_to_clear().map(|s| s.to_string());
        let controls: Vec<_> = (buttons.iter())
            .map(|button| {
                let mut control = button.control(look(button), hovered == Some(button));
                control.left = count(button);
                if button == Button::Clear {
                    control.key = seconds.as_deref().unwrap_or(control.key);
                }
                control
            })
            .collect();
        let strip = Strip {
            counts: [sim.walkers().len() as u32, sim.rescued(), sim.lost()],
            controls: &controls,
            sign,
            text: &text,
            slow: self.pace.is_slow(),
        };
        strip::draw(to, &self.library, &strip);
    }

    /// What the strip says when nothing else happens. It is empty most of the time, so that no
    /// slip hides the level.
    fn hint(&self) -> String {
        if self.help || self.menu.is_some() {
            return "The game waits while this page is open.".into();
        }
        let paused = if self.paused { "Paused. " } else { "" };
        if let Some(playback) = &self.playback {
            let left = playback.ticks().saturating_sub(self.sim.tick()) / sim::TICKS_PER_SECOND;
            return format!("{paused}Replay: {left} s left. Esc stops.");
        }
        let used_up = |tool: &Button| self.left(*tool) == Some(Offer::Left(0));
        if let Some(tool) = self.tool.filter(used_up) {
            let more = if tool == Button::Block {
                " Click on a blocking walker to end it."
            } else {
                ""
            };
            return format!("{paused}{tool}: none is left.{more}");
        }
        let bucket = self.sim.catapult().filter(|_| self.aims_at_bucket());
        let by_keys = self.pointer.is_none();
        let hint = match (self.tool, self.crate_kind) {
            _ if bucket.is_some_and(|c| c.is_open()) => {
                if by_keys {
                    "Basket: Enter closes it."
                } else {
                    "Basket: click to close it."
                }
            }
            _ if bucket.is_some_and(|c| !c.is_away()) => {
                if by_keys {
                    "Basket: Enter lets all walk out."
                } else {
                    "Basket: click to let all walk out."
                }
            }
            (Some(Button::Crate), CrateKind::Light) => "Light crate. 5: heavy crate.",
            (Some(Button::Crate), CrateKind::Heavy) => "Heavy crate. 5: light crate.",
            (Some(Button::Pour), _) => "Pour: hold to pour more.",
            (Some(Button::Remove), _) => "Remove: hold to go on.",
            (Some(Button::Dig), _) => "Dig: click on a walker.",
            (Some(Button::Bridge), _) => "Bridge: click on a walker.",
            (Some(Button::Block), _) => "Block: click on a walker.",
            (Some(Button::Swim), _) => "Swim: click on a walker.",
            (Some(Button::SoftLanding), _) => "Soft landing: click on a walker.",
            (Some(Button::Tunnel), _) => "Tunnel: click on a walker that faces a wall.",
            _ if self.sim.tick() < HINT => "F1 shows all keys.",
            _ => "",
        };
        format!("{paused}{hint}").trim_end().into()
    }

    fn paint_cursor(&self, to: &mut Image) {
        let on_strip = self
            .pointer
            .filter(|p| self.camera.level_pixel(*p).is_none());
        let in_menu = self.menu.is_some();
        let sprite = match self.tool {
            _ if on_strip.is_some() || in_menu => "cursor.pointer",
            Some(tool) if skill(tool).is_some() => "cursor.assign",
            Some(_) => "cursor.place",
            None => "cursor.pointer",
        };
        let by_keys = self.pointer.is_none() && !in_menu;
        let aimed = self.aimed_pixel().filter(|_| by_keys);
        let aimed = aimed.map(|p| [0, 1].map(|i| p[i] - self.camera.at[i]));
        let Some([x, y]) = self.pointer.or(aimed) else {
            return;
        };
        let sprite = &self.library.sprite(sprite).frames[0];
        to.draw(&sprite.art, x - sprite.pivot[0], y - sprite.pivot[1]);
    }

    fn help_page(&self, size: [i32; 2]) -> Page {
        Page::new(&self.library, &self.help_lines(), size)
    }

    fn help_lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = [
            "Click a skill or a tool in the strip, then click in the level.",
            "A number on it says how often it can still be used.",
            "1 Dig  2 Bridge  3 Block, or end it  9 Swim  0 Soft landing  G Tunnel",
            "4 Spawn a walker   5 Crate, light or heavy   6 Pour water",
            "7 Remove ground   8 Fire the catapult   X twice: Clear all",
            "Click the basket of the catapult with no tool chosen to open",
            "it and let all walk out. Click it again to close it.",
            "",
            "Space  Pause, or go on       N  One tick while paused",
            "R      Start again           F5 Save a replay",
            "F9     Play the newest one",
            "Esc    Stop a replay, or put a tool away, or open the menu",
            "",
            "Without a mouse:",
            "W A S D  Move the aim, with Shift faster",
            "Tab      Choose the next walker, with Shift the previous one",
            "Enter    Use the skill or the tool, or open the basket",
            "Arrows   Scroll the level",
            "",
            "C Dusk or moonlight   M Moving colours on or off",
            "V Sound on or off   B Music off, or on again",
            "F11 Window or full screen   Ctrl+Q Quit",
            "Running slow: this computer cannot keep up, so time in the",
            "level passes more slowly. The result stays the same.",
            "F1, Esc or a click beside this page closes it.",
            "",
        ]
        .map(String::from)
        .to_vec();
        let place = |path: Option<&Path>| match path {
            Some(path) => path.display().to_string(),
            None => "no folder is known".into(),
        };
        let replays = Some(&*self.replays).filter(|path| !path.as_os_str().is_empty());
        lines.push(format!("Replays: {}", place(replays)));
        if let Some(store) = &self.store {
            lines.push(format!("Settings: {}", place(store.path())));
        }
        lines
    }
}

/// The reason without the system's number for it.
fn reason(error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(_) => format!("{}.", error.kind()),
        None => error.to_string(),
    }
}

fn skill(tool: Button) -> Option<Skill> {
    match tool {
        Button::Dig => Some(Skill::Dig),
        Button::Bridge => Some(Skill::Bridge),
        Button::Block => Some(Skill::Block),
        Button::Swim => Some(Skill::Swim),
        Button::SoftLanding => Some(Skill::SoftLanding),
        Button::Tunnel => Some(Skill::Tunnel),
        _ => None,
    }
}

#[cfg(test)]
mod effect_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod status_tests;
#[cfg(test)]
mod supply_tests;
#[cfg(test)]
pub(crate) mod tests;
