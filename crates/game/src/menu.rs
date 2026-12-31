//! The menu: its pages, their entries, and where everything stands. It knows no Bevy, and the game
//! carries out what the player wants.
//!
//! Nothing on a page moves, and all its palette numbers belong to the interface, so none cycles.

use crate::library::Library;
use crate::settings::{MAX_VOLUME, Setting, Settings};
use crate::strip::{self, ACCENT, DARK, LINE, Sign, TEXT, panel, put, wrap, write};
use draw::Image;
use sim::Level;

pub const TITLE: &str = "Tumblekin: Back by Morning";

/// A level that the game offers to players.
pub struct Offer {
    /// The name in the level and in the start option.
    pub name: &'static str,
    pub title: &'static str,
    pub level: fn() -> Level,
}

/// The practice level first, then each trial level.
pub const LEVELS: [Offer; 4] = [
    Offer {
        name: "sandbox",
        title: "Practice level",
        level: Level::sandbox,
    },
    Offer {
        name: "trial-swim",
        title: "Trial: Swim",
        level: sim::trial_swim::level,
    },
    Offer {
        name: "trial-soft-landing",
        title: "Trial: Soft landing",
        level: sim::trial_soft_landing::level,
    },
    Offer {
        name: "trial-tunnel",
        title: "Trial: Tunnel",
        level: sim::trial_tunnel::level,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Play,
    /// Back to the level.
    Return,
    Restart,
    Levels,
    Options,
    Controls,
    Save,
    Newest,
    Quit,
    /// A number in [`LEVELS`].
    Level(usize),
    Set(Setting),
    /// Back to the first page.
    Back,
}

impl Entry {
    fn label(self) -> &'static str {
        match self {
            Self::Play => "Play",
            Self::Return => "Back to the level",
            Self::Restart => "Start again",
            Self::Levels => "Levels",
            Self::Options => "Options",
            Self::Controls => "Controls",
            Self::Save => "Save a replay",
            Self::Newest => "Play the newest replay",
            Self::Quit => "Quit",
            Self::Level(i) => LEVELS[i].title,
            Self::Set(Setting::Sound) => "Sound",
            Self::Set(Setting::Music) => "Music",
            Self::Set(Setting::Effects) => "Effects",
            Self::Set(Setting::Screen) => "Screen",
            Self::Set(Setting::Cycling) => "Moving colours",
            Self::Set(Setting::Colours) => "Colours",
            Self::Back => "Back",
        }
    }

    /// The key that does the same.
    fn key(self) -> &'static str {
        match self {
            Self::Return | Self::Back => "Esc",
            Self::Restart => "R",
            Self::Controls => "F1",
            Self::Save => "F5",
            Self::Newest => "F9",
            Self::Quit => "Ctrl+Q",
            Self::Set(Setting::Sound) => "V",
            Self::Set(Setting::Music) => "B",
            Self::Set(Setting::Screen) => "F11",
            Self::Set(Setting::Cycling) => "M",
            Self::Set(Setting::Colours) => "C",
            Self::Set(Setting::Effects)
            | Self::Play
            | Self::Levels
            | Self::Options
            | Self::Level(_) => "",
        }
    }

    fn is_volume(self) -> bool {
        matches!(self, Self::Set(Setting::Music | Setting::Effects))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    First,
    Levels,
    Options,
}

/// What the game has to do for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    Use(Entry),
    /// Changes a setting to its next value, or to the one before it with -1.
    Change(Setting, i32),
}

/// What a page shows apart from its entries.
pub struct Shown<'a> {
    /// The title of the open level.
    pub level: &'a str,
    /// Its name.
    pub open: &'a str,
    pub settings: &'a Settings,
    /// Whether the game has found no sound device.
    pub no_device: bool,
    /// The name of the colours in use.
    pub colours: &'a str,
    pub message: Option<(Sign, &'a str)>,
}

pub struct Menu {
    /// Whether no level has been started yet.
    at_start: bool,
    page: Page,
    entries: Vec<Entry>,
    /// The number of the chosen entry.
    chosen: usize,
    /// The entry with which the list begins, in a picture too low for all of them.
    top: usize,
    /// What was chosen on the first page before another one opened.
    first: usize,
}

impl Menu {
    pub fn new(at_start: bool) -> Self {
        let mut menu = Self {
            at_start,
            page: Page::First,
            entries: vec![],
            chosen: 0,
            top: 0,
            first: 0,
        };
        menu.open(Page::First);
        menu
    }

    pub fn is_at_start(&self) -> bool {
        self.at_start
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn chosen(&self) -> Entry {
        self.entries[self.chosen]
    }

    fn open(&mut self, page: Page) {
        if self.page == Page::First {
            self.first = self.chosen;
        }
        self.page = page;
        self.entries = match page {
            Page::First if self.at_start => vec![
                Entry::Play,
                Entry::Levels,
                Entry::Options,
                Entry::Controls,
                Entry::Newest,
                Entry::Quit,
            ],
            Page::First => vec![
                Entry::Return,
                Entry::Restart,
                Entry::Levels,
                Entry::Options,
                Entry::Controls,
                Entry::Save,
                Entry::Newest,
                Entry::Quit,
            ],
            Page::Levels => (0..LEVELS.len())
                .map(Entry::Level)
                .chain([Entry::Back])
                .collect(),
            Page::Options => Setting::ALL
                .map(Entry::Set)
                .into_iter()
                .chain([Entry::Back])
                .collect(),
        };
        self.chosen = if page == Page::First { self.first } else { 0 };
        self.top = 0;
    }

    /// Goes back one page. Returns whether there was one.
    pub fn back(&mut self) -> bool {
        let deeper = self.page != Page::First;
        if deeper {
            self.open(Page::First);
        }
        deeper
    }

    /// Chooses the entry below, or above with -1, and goes round at both ends.
    pub fn step(&mut self, way: i32, size: [i32; 2]) {
        let count = self.entries.len() as i32;
        self.choose((self.chosen as i32 + way).rem_euclid(count) as usize, size);
    }

    fn choose(&mut self, entry: usize, size: [i32; 2]) {
        self.chosen = entry;
        // The list moves only as far as it has to, so nothing slips away from under the pointer.
        self.top = self.place(size).first;
    }

    /// The pointer moved to this place in a picture of this size.
    pub fn hover(&mut self, at: [i32; 2], size: [i32; 2]) {
        if let Some(Target::Entry(i) | Target::Less(i) | Target::More(i)) = self.target(at, size) {
            self.choose(i, size);
        }
    }

    /// Uses the chosen entry. A page opens by itself.
    pub fn enter(&mut self) -> Option<Wish> {
        match self.chosen() {
            Entry::Levels => self.open(Page::Levels),
            Entry::Options => self.open(Page::Options),
            Entry::Back => {
                self.back();
            }
            entry if entry.is_volume() => {}
            Entry::Set(setting) => return Some(Wish::Change(setting, 1)),
            entry => return Some(Wish::Use(entry)),
        }
        None
    }

    /// Changes the chosen value upwards, or downwards with -1.
    pub fn change(&self, way: i32) -> Option<Wish> {
        match self.chosen() {
            Entry::Set(setting) => Some(Wish::Change(setting, way)),
            _ => None,
        }
    }

    pub fn click(&mut self, at: [i32; 2], size: [i32; 2]) -> Option<Wish> {
        let place = self.place(size);
        let shown = place.end - place.first;
        match self.target(at, size)? {
            Target::Entry(i) => {
                self.choose(i, size);
                self.enter()
            }
            Target::Less(i) => {
                self.choose(i, size);
                self.change(-1)
            }
            Target::More(i) => {
                self.choose(i, size);
                self.change(1)
            }
            // The list moves on by what it shows, so it leaves nothing out.
            Target::Above => {
                self.top = place.first.saturating_sub(shown);
                self.choose(place.first - 1, size);
                None
            }
            Target::Below => {
                self.top = place.end;
                self.choose(place.end, size);
                None
            }
        }
    }

    fn place(&self, size: [i32; 2]) -> Place {
        Place::new(size, self.entries.len(), self.chosen, self.top)
    }

    fn target(&self, at: [i32; 2], size: [i32; 2]) -> Option<Target> {
        let targets = self.place(size).targets(&self.entries);
        let hit = targets.into_iter().find(|(_, area)| holds(*area, at));
        hit.map(|(target, _)| target)
    }

    // ── The picture ─────────────────────────────────────────────────────

    pub fn draw(&self, to: &mut Image, library: &Library, shown: &Shown) {
        let size = [to.w as i32, to.h as i32];
        let place = self.place(size);
        let [x, y, w, h] = place.area;
        to.fill(x, y, w, h, ACCENT);
        panel(to, x + 1, y + 1, w - 2, h - 2);
        for (target, [x, y, w, h]) in place.targets(&self.entries) {
            if target == Target::Entry(self.chosen) {
                to.fill(x, y, w, h, ACCENT);
                to.fill(x + 1, y + 1, w - 2, h - 2, DARK);
            }
        }
        for (target, [x, y, w, h]) in place.targets(&self.entries) {
            if matches!(target, Target::Less(_) | Target::More(_)) {
                to.fill(x + 3, y + 3, w - 6, h - 6, TEXT);
                to.fill(x + 4, y + 4, w - 8, h - 8, DARK);
            }
        }
        for (i, entry) in place.rows(&self.entries) {
            if let Some(volume) = volume(entry, shown.settings) {
                let [x, y, w, h] = place.bar(i);
                to.fill(x, y, w, h, TEXT);
                to.fill(x + 1, y + 1, w - 2, h - 2, DARK);
                to.fill(x + 1, y + 1, i32::from(volume) * BAR_STEP, h - 2, TEXT);
            }
        }
        for text in self.texts(size, shown) {
            let [x, y] = text.at;
            if text.large {
                let letters = text.text.chars().count();
                let mut line = Image::new(letters * CELL as usize, LINE as usize);
                write(&mut line, library, "hud.typeface", &text.text, [0, 0], TEXT);
                to.draw(&line.enlarged(2), x, y);
            } else {
                write(to, library, "hud.typeface", &text.text, [x, y], TEXT);
            }
        }
        if let Some((sign, _)) = shown.message
            && let Some(sign) = strip::sprite(sign)
        {
            let at = [x + 13, place.footer() + LINE / 2];
            put(to, &library.sprite(sign).frames[0], at[0], at[1]);
        }
    }

    /// Every piece of text on the page and its place.
    fn texts(&self, size: [i32; 2], shown: &Shown) -> Vec<Text> {
        let place = self.place(size);
        let [x, y, w, _] = place.area;
        let mut texts = vec![];
        let mut text = |text: &str, x: i32, y: i32| {
            texts.push(Text {
                text: text.into(),
                at: [x, y],
                large: false,
            });
        };
        if let Some(y) = place.above() {
            text("... more above", x + LABEL, y + IN_ROW);
        }
        if let Some(y) = place.below() {
            text("... more below", x + LABEL, y + IN_ROW);
        }
        for (i, entry) in place.rows(&self.entries) {
            let y = place.row(i) + IN_ROW;
            if i == self.chosen {
                text(">", x + 8, y);
            }
            text(entry.label(), x + LABEL, y);
            if let Some(volume) = volume(entry, shown.settings) {
                text("-", x + LESS + 9, y);
                text(&format!("{volume:2}"), x + LESS + 28, y);
                text("+", x + MORE + 9, y);
            } else if let Some(value) = value(entry, shown) {
                text(&value, x + VALUE, y);
            }
            let key = entry.key();
            text(key, x + w - 10 - key.len() as i32 * CELL, y);
        }
        let length = ((w - 26 - 13) / CELL) as usize;
        for (i, line) in wrap(&self.words(shown), length).iter().enumerate() {
            text(line, x + 26, place.footer() + i as i32 * (LINE + 1));
        }
        if place.heading > 0 {
            let title = match self.page {
                Page::First if self.at_start => TITLE,
                Page::First => shown.level,
                Page::Levels => "Levels",
                Page::Options => "Options",
            };
            let long = title.chars().count() as i32 * CELL;
            let large = 2 * long <= w - 16;
            let wide = if large { 2 * long } else { long };
            texts.push(Text {
                text: title.into(),
                at: [x + (w - wide) / 2, y + if large { 8 } else { 13 }],
                large,
            });
        }
        texts
    }

    /// What the lines below the entries say.
    fn words(&self, shown: &Shown) -> String {
        // One thing at a time: a message goes away with the next step, and the rest comes back.
        let text = match (shown.message, self.page) {
            (Some((_, message)), _) => message,
            (None, Page::Options) if shown.settings.less_motion => {
                "The system asks for less motion: moving colours start off."
            }
            (None, Page::Options) => "Left and Right change a value. The mouse works too.",
            (None, _) => "Up and Down choose, Enter uses. The mouse works too.",
        };
        text.into()
    }
}

struct Text {
    text: String,
    at: [i32; 2],
    large: bool,
}

fn volume(entry: Entry, settings: &Settings) -> Option<u8> {
    match entry {
        Entry::Set(Setting::Music) => Some(settings.music),
        Entry::Set(Setting::Effects) => Some(settings.effects),
        _ => None,
    }
}

fn value(entry: Entry, shown: &Shown) -> Option<String> {
    let switch = |on: bool| Some(if on { "On" } else { "Off" }.to_owned());
    match entry {
        Entry::Level(i) => (LEVELS[i].name == shown.open).then(|| "open now".into()),
        Entry::Set(Setting::Sound) if shown.no_device => {
            let on = if shown.settings.sound { "On " } else { "Off" };
            Some(format!("{on}  No sound device found"))
        }
        Entry::Set(Setting::Sound) => switch(shown.settings.sound),
        Entry::Set(Setting::Cycling) => switch(shown.settings.cycling),
        Entry::Set(Setting::Screen) => Some(
            if shown.settings.full_screen {
                "Full screen"
            } else {
                "Window"
            }
            .into(),
        ),
        Entry::Set(Setting::Colours) => {
            let mut letters = shown.colours.chars();
            let first = letters.next()?;
            Some(first.to_uppercase().chain(letters).collect())
        }
        _ => None,
    }
}

// ── Where everything stands ─────────────────────────────────────────────

/// Width of a page, unless the picture is narrower.
const WIDTH: i32 = 380;
/// Height of an entry. A target should have at least 24 screen pixels.
const ROW: i32 = 24;
/// Height of the part with the title, and of that with the message.
const HEADING: i32 = 34;
/// Width of a character.
const CELL: i32 = 6;
/// Upper border of a line of text in its row.
const IN_ROW: i32 = (ROW - LINE) / 2;
/// Places in a row, from the left border of the page.
const LABEL: i32 = 20;
const VALUE: i32 = 140;
const LESS: i32 = 132;
const MORE: i32 = LESS + ROW + 78;
/// Width of one step of a volume.
const BAR_STEP: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Entry(usize),
    Less(usize),
    More(usize),
    /// The rows that lead to the entries that are not shown.
    Above,
    Below,
}

fn holds([x, y, w, h]: [i32; 4], at: [i32; 2]) -> bool {
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// Where a page stands in a picture.
struct Place {
    /// Left border, upper border, width and height, with the frame.
    area: [i32; 4],
    /// Height of the title. A very low picture has none.
    heading: i32,
    /// The entries that are shown, and how many there are.
    first: usize,
    end: usize,
    count: usize,
}

impl Place {
    fn new([width, height]: [i32; 2], count: usize, chosen: usize, top: usize) -> Self {
        let w = WIDTH.min(width);
        let footer = 4 + lines(w) * (LINE + 1) + 6;
        let fit = |heading: i32| (height - 2 - heading - footer) / ROW;
        let heading = if fit(HEADING) >= 3 { HEADING } else { 0 };
        // The chosen entry needs a row, and each cut end needs another.
        let room = fit(heading).max(3) as usize;
        let (first, end) = window(count, room, chosen, top);
        let rows = (end - first) + usize::from(first > 0) + usize::from(end < count);
        let h = 2 + heading + rows as i32 * ROW + footer;
        // It leaves the strip free if it can.
        let view = height - strip::Layout::new(width).height();
        let y = if h <= view { view - h } else { height - h };
        Self {
            area: [(width - w) / 2, y.max(0) / 2, w, h],
            heading,
            first,
            end,
            count,
        }
    }

    fn rows<'a>(&self, entries: &'a [Entry]) -> impl Iterator<Item = (usize, Entry)> + use<'a> {
        let entries = entries.iter().copied().enumerate();
        entries.take(self.end).skip(self.first)
    }

    /// The upper border of the first row, whatever it shows.
    fn list(&self) -> i32 {
        self.area[1] + 1 + self.heading
    }

    /// The upper border of an entry.
    fn row(&self, entry: usize) -> i32 {
        let slot = entry - self.first + usize::from(self.first > 0);
        self.list() + slot as i32 * ROW
    }

    fn above(&self) -> Option<i32> {
        (self.first > 0).then(|| self.list())
    }

    fn below(&self) -> Option<i32> {
        (self.end < self.count).then(|| self.row(self.end))
    }

    /// The upper border of the first line of the message.
    fn footer(&self) -> i32 {
        let end = self.below().map_or(self.row(self.end), |y| y + ROW);
        end + 4
    }

    fn bar(&self, entry: usize) -> [i32; 4] {
        let wide = i32::from(MAX_VOLUME) * BAR_STEP + 2;
        [self.area[0] + LESS + 46, self.row(entry) + 6, wide, 12]
    }

    /// Everything that can be clicked. The first one that holds a place counts.
    fn targets(&self, entries: &[Entry]) -> Vec<(Target, [i32; 4])> {
        let [x, _, w, _] = self.area;
        let row = |y: i32| [x + 1, y, w - 2, ROW];
        let mut targets = vec![];
        targets.extend(self.above().map(|y| (Target::Above, row(y))));
        targets.extend(self.below().map(|y| (Target::Below, row(y))));
        for (i, entry) in self.rows(entries) {
            let y = self.row(i);
            if entry.is_volume() {
                targets.push((Target::Less(i), [x + LESS, y, ROW, ROW]));
                targets.push((Target::More(i), [x + MORE, y, ROW, ROW]));
            }
            targets.push((Target::Entry(i), row(y)));
        }
        targets
    }
}

/// Lines below the entries. A narrow page needs more of them, and has the height.
fn lines(width: i32) -> i32 {
    if width < WIDTH { 4 } else { 2 }
}

/// The entries that fit into some rows, with the chosen one, as near to `top` as possible. A list
/// that is cut needs one of the rows at each cut end.
fn window(count: usize, room: usize, chosen: usize, top: usize) -> (usize, usize) {
    if count <= room {
        return (0, count);
    }
    let end = |first: usize| {
        let room = room - usize::from(first > 0);
        if first + room >= count {
            count
        } else {
            first + room - 1
        }
    };
    let mut first = top.min(chosen);
    if first == 1 {
        first = 0; // the row for "more above" shows the entry itself
    }
    while end(first) <= chosen {
        first += 1;
    }
    (first, end(first))
}

#[cfg(test)]
pub(crate) mod tests;
