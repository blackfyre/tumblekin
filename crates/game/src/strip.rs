//! The tool strip along the lower border, and all text.

use crate::camera::STRIP;
use crate::library::{Library, Sprite};
use draw::Image;

pub(crate) const DARK: u8 = 13;
pub(crate) const PANEL: u8 = 14;
const DIM: u8 = 15;
pub(crate) const TEXT: u8 = 16;
pub(crate) const ACCENT: u8 = 18;

/// Characters that fit into one line of the message panel, and its lines.
const MESSAGE_LENGTH: usize = 39;
const MESSAGE_LINES: usize = 2;
const MESSAGE_WIDTH: i32 = 268;
/// What the strip says while play does not keep up with the clock.
pub(crate) const SLOW: &str = "Running slow";
pub(crate) const LINE: i32 = 10;
/// Narrowest picture that shows the whole strip.
pub const LEAST_WIDTH: u32 = 288;

/// Free art pixels at both borders of the strip.
const BORDER: i32 = 10;
/// What stands together in the strip: how many pieces, the width of each, and the space before
/// them. First the counts, then the buttons.
const GROUPS: [(i32, i32, i32); 4] = [(3, 88, 0), (4, 42, 17), (5, 42, 18), (5, 42, 18)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Dig,
    Bridge,
    Block,
    Swim,
    Spawn,
    Crate,
    Pour,
    Remove,
    Fire,
    Pause,
    Resume,
    Step,
    Reset,
    Menu,
}

impl Button {
    pub const ALL: [Self; 14] = [
        Self::Dig,
        Self::Bridge,
        Self::Block,
        Self::Swim,
        Self::Spawn,
        Self::Crate,
        Self::Pour,
        Self::Remove,
        Self::Fire,
        Self::Pause,
        Self::Resume,
        Self::Step,
        Self::Reset,
        Self::Menu,
    ];

    fn icon(self) -> &'static str {
        match self {
            Self::Dig => "icon.skill-dig",
            Self::Bridge => "icon.skill-bridge",
            Self::Block => "icon.skill-block",
            Self::Swim => "icon.skill-swim",
            Self::Spawn => "icon.tool-spawn",
            Self::Crate => "icon.tool-crate",
            Self::Pour => "icon.tool-pour",
            Self::Remove => "icon.tool-remove",
            Self::Fire => "icon.tool-fire",
            Self::Pause => "icon.time-pause",
            Self::Resume => "icon.time-resume",
            Self::Step => "icon.time-step",
            Self::Reset => "icon.time-reset",
            Self::Menu => "icon.game-menu",
        }
    }

    /// Its name and its key.
    pub fn label(self) -> &'static str {
        match self {
            Self::Dig => "Dig: key 1",
            Self::Bridge => "Bridge: key 2",
            Self::Block => "Block, or end blocking: key 3",
            Self::Swim => "Swim, kept once learnt: key 9",
            Self::Spawn => "Spawn a walker: key 4",
            Self::Crate => "Crate: key 5, again for the other",
            Self::Pour => "Pour water: key 6",
            Self::Remove => "Remove ground: key 7",
            Self::Fire => "Fire the catapult: key 8",
            Self::Pause => "Pause: Space",
            Self::Resume => "Go on: Space",
            Self::Step => "One tick while paused: N",
            Self::Reset => "Start again: R",
            Self::Menu => "Menu: Esc",
        }
    }

    /// Its middle in a picture of this size.
    pub fn place(self, [width, height]: [i32; 2]) -> [i32; 2] {
        let layout = Layout::new(width);
        let [x, y] = layout.buttons[self as usize];
        [x, y + height - layout.height()]
    }

    /// The button at a place in a picture of this size.
    pub fn at([x, y]: [i32; 2], size: [i32; 2]) -> Option<Self> {
        let hit = |b: &Self| {
            let [bx, by] = b.place(size);
            (x - bx).abs() <= 18 && (y - by).abs() <= 18
        };
        Self::ALL.into_iter().find(hit)
    }
}

/// Where everything stands in a strip of some width. Measured from its left top corner.
pub struct Layout {
    rows: i32,
    /// Left border and middle of each plate.
    counts: [[i32; 2]; 3],
    /// Middle of each button.
    buttons: [[i32; 2]; Button::ALL.len()],
    /// Left border and middle of the message panel.
    message: [i32; 2],
}

impl Layout {
    /// One row where the width allows it. Otherwise the message gets the first row for itself,
    /// and the rest takes as many more as it needs.
    pub fn new(width: i32) -> Self {
        let (one_row, end) = Self::flow(width, 0);
        let message = end + 27;
        if one_row.rows == 1 && message + MESSAGE_WIDTH <= width {
            let message = [message, middle(0)];
            return Self { message, ..one_row };
        }
        Self::flow(width, 1).0
    }

    /// Fills rows from the left, beginning with this one. Returns the end of the last row too.
    fn flow(width: i32, first: i32) -> (Self, i32) {
        let (mut x, mut row) = (BORDER, first);
        let mut places = vec![];
        for (count, wide, gap) in GROUPS {
            if x > BORDER {
                x += gap;
                if x + count * wide > width {
                    (x, row) = (BORDER, row + 1);
                }
            }
            for _ in 0..count {
                if x + wide > width {
                    (x, row) = (BORDER, row + 1);
                }
                places.push([x, middle(row)]);
                x += wide;
            }
        }
        let layout = Self {
            rows: row + 1,
            counts: [0, 1, 2].map(|i| places[i]),
            buttons: Button::ALL.map(|b| {
                let [x, y] = places[3 + b as usize];
                [x + 21, y]
            }),
            message: [BORDER, middle(0)],
        };
        (layout, x)
    }

    pub fn height(&self) -> i32 {
        self.rows * STRIP
    }

    /// The left upper corner of [`SLOW`]: between the border of the strip and the message panel,
    /// above the text of the message. Nothing else ever stands there.
    fn slow(&self) -> [i32; 2] {
        [self.message[0] + 26, self.message[1] - 13 - LINE]
    }
}

/// Middle of a row.
fn middle(row: i32) -> i32 {
    row * STRIP + 27
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Idle,
    /// The pointer is on it.
    Focused,
    Selected,
    Unavailable,
    /// Unavailable, because a limit is reached.
    Limit,
}

/// Which sign stands before a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    None,
    Refused,
    Limit,
}

/// What the strip shows.
pub struct Strip<'a> {
    /// Active, rescued and lost walkers.
    pub counts: [u32; 3],
    pub look: &'a dyn Fn(Button) -> Look,
    pub sign: Sign,
    pub text: &'a str,
    /// Whether play does not keep up with the clock.
    pub slow: bool,
}

/// The picture of a sign.
pub(crate) fn sprite(sign: Sign) -> Option<&'static str> {
    match sign {
        Sign::None => None,
        Sign::Refused => Some("hud.refused"),
        Sign::Limit => Some("hud.limit"),
    }
}

pub(crate) fn put(to: &mut Image, sprite: &Sprite, x: i32, y: i32) {
    to.draw(&sprite.art, x - sprite.pivot[0], y - sprite.pivot[1]);
}

/// Writes text in one colour, with its left top corner at `x`, `y`. The lettering has only the
/// characters of ASCII, so others become question marks.
pub(crate) fn write(to: &mut Image, library: &Library, font: &str, text: &str, x: i32, y: i32) {
    let font = library.sprite(font);
    let mut at = x;
    for c in text.chars() {
        if let Some(mut letter) = font.letter(c).or_else(|| font.letter('?')) {
            letter
                .px
                .iter_mut()
                .filter(|n| **n != 0)
                .for_each(|n| *n = TEXT);
            to.draw(&letter, at, y);
        }
        at += font.cell()[0];
    }
}

pub fn draw(to: &mut Image, library: &Library, strip: &Strip) {
    let layout = Layout::new(to.w as i32);
    let top = to.h as i32 - layout.height();
    let art = &library.sprite("hud.strip").frames[0].art;
    for row in 0..layout.rows {
        for i in 0..to.w.div_ceil(art.w) {
            to.draw(art, (i * art.w) as i32, top + row * STRIP);
        }
    }
    let signs = ["hud.count-active", "hud.count-rescued", "hud.count-lost"];
    for (i, (sign, count)) in signs.iter().zip(strip.counts).enumerate() {
        let [x, mid] = layout.counts[i];
        let mid = top + mid;
        put(to, &library.sprite("hud.counter").frames[0], x, mid - 18);
        put(to, &library.sprite(sign).frames[0], x + 17, mid);
        // The plate has room for four digits.
        let number = format!("{:03}", count.min(9999));
        let lost = i == 2;
        if lost {
            write(to, library, "hud.typeface", "Stopped", x + 30, mid - 14);
        }
        let y = if lost { mid - 2 } else { mid - 7 };
        write(to, library, "hud.digits", &number, x + 34, y);
    }
    for button in Button::ALL {
        let ([x, mid], look) = (layout.buttons[button as usize], (strip.look)(button));
        let mid = top + mid;
        let slots = &library.sprite("hud.slot").frames;
        let state = match look {
            Look::Idle => 0,
            Look::Focused => 1,
            Look::Selected => 2,
            Look::Unavailable | Look::Limit => 3,
        };
        put(to, &slots[state.min(slots.len() - 1)], x, mid);
        let icon = &library.sprite(button.icon()).frames[0];
        if state == 3 {
            let mut art = icon.art.clone();
            art.px
                .iter_mut()
                .filter(|n| **n != 0)
                .for_each(|n| *n = DIM);
            to.draw(&art, x - icon.pivot[0], mid - icon.pivot[1]);
        } else {
            put(to, icon, x, mid);
        }
        if look == Look::Limit {
            put(to, &library.sprite("hud.limit").frames[0], x + 13, mid + 11);
        }
    }
    let [x, mid] = layout.message;
    let mid = top + mid;
    panel(to, x, mid - 13, MESSAGE_WIDTH, 26);
    if let Some(sign) = sprite(strip.sign) {
        put(to, &library.sprite(sign).frames[0], x + 12, mid);
    }
    if strip.slow {
        let [x, y] = layout.slow();
        write(to, library, "hud.typeface", SLOW, x, top + y);
    }
    let lines = wrap(strip.text, MESSAGE_LENGTH);
    let first = if lines.len() < 2 { mid - 4 } else { mid - 10 };
    for (i, line) in lines.iter().take(MESSAGE_LINES).enumerate() {
        let y = first + i as i32 * (LINE + 1);
        write(to, library, "hud.typeface", line, x + 26, y);
    }
}

/// Breaks a text that is too long for a line between two words, or inside a word that is longer
/// than a line, such as a path.
pub(crate) fn wrap(text: &str, length: usize) -> Vec<String> {
    if text.chars().count() <= length {
        return vec![text.into()];
    }
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let letters: Vec<char> = word.chars().collect();
        for part in letters.chunks(length.max(1)) {
            let used = lines.last().map_or(0, |line| line.chars().count());
            if used > 0 && used + 1 + part.len() > length {
                lines.push(String::new());
            }
            if let Some(line) = lines.last_mut() {
                if !line.is_empty() {
                    line.push(' ');
                }
                line.extend(part);
            }
        }
    }
    lines
}

pub(crate) fn panel(to: &mut Image, x: i32, y: i32, w: i32, h: i32) {
    to.fill(x, y, w, h, DARK);
    to.fill(x + 1, y + 1, w - 2, h - 2, PANEL);
}

/// A panel with lines of text in the middle of the view.
pub struct Page {
    /// Left border, upper border, width and height, with the frame.
    area: [i32; 4],
    lines: Vec<String>,
}

impl Page {
    /// `size` is that of the whole picture.
    pub fn new(library: &Library, lines: &[String], [width, height]: [i32; 2]) -> Self {
        let cell = library.sprite("hud.typeface").cell();
        let most = ((width - 26) / cell[0]).max(1) as usize;
        let lines: Vec<String> = lines.iter().flat_map(|line| wrap(line, most)).collect();
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
        let (w, h) = (longest * cell[0] + 26, lines.len() as i32 * (LINE + 4) + 22);
        let view = height - Layout::new(width).height();
        let area = [(width - w) / 2, (view - h).max(0) / 2, w, h];
        Self { area, lines }
    }

    /// Whether a picture of this size shows all of it.
    #[cfg(test)]
    pub fn is_inside(&self, size: [i32; 2]) -> bool {
        let [x, y, w, h] = self.area;
        x >= 0 && y >= 0 && x + w <= size[0] && y + h <= size[1]
    }

    pub fn holds(&self, place: [i32; 2]) -> bool {
        let [x, y, w, h] = self.area;
        (x..x + w).contains(&place[0]) && (y..y + h).contains(&place[1])
    }

    pub fn draw(&self, to: &mut Image, library: &Library) {
        let [x, y, w, h] = self.area;
        to.fill(x, y, w, h, ACCENT);
        panel(to, x + 1, y + 1, w - 2, h - 2);
        for (i, line) in self.lines.iter().enumerate() {
            let y = y + 13 + i as i32 * (LINE + 4);
            write(to, library, "hud.typeface", line, x + 13, y);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// What a player can read in a picture. The tests compare it with what the game knows.
    pub struct Seen<'a>(pub &'a Image, pub &'a Library);

    impl Seen<'_> {
        /// Whether a sprite is there, with its pivot at this place and nothing before it.
        pub fn sprite(&self, name: &str, frame: usize, at: [i32; 2]) -> bool {
            self.share(name, frame, at) == 1.0
        }

        /// The share of a sprite's pixels that the picture shows.
        fn share(&self, name: &str, frame: usize, [x, y]: [i32; 2]) -> f32 {
            let frame = &self.1.sprite(name).frames[frame];
            let (w, h) = (frame.art.w as i32, frame.art.h as i32);
            let pixels = (0..h).flat_map(|b| (0..w).map(move |a| (a, b)));
            let drawn: Vec<bool> = pixels
                .filter(|(a, b)| frame.art.get(*a, *b) != 0)
                .map(|(a, b)| {
                    let place = [x + a - frame.pivot[0], y + b - frame.pivot[1]];
                    self.pixel(place) == Some(frame.art.get(a, b))
                })
                .collect();
            drawn.iter().filter(|d| **d).count() as f32 / drawn.len() as f32
        }

        fn pixel(&self, [x, y]: [i32; 2]) -> Option<u8> {
            let inside = (0..self.0.w as i32).contains(&x) && (0..self.0.h as i32).contains(&y);
            inside.then(|| self.0.get(x, y))
        }

        /// Reads one line of text.
        pub fn line(&self, font: &str, [x, y]: [i32; 2], length: usize) -> String {
            let font = self.1.sprite(font);
            let text = (0..length as i32).map(|i| {
                let left = x + i * font.cell()[0];
                let same = |c: &char| {
                    let letter = font.letter(*c).unwrap();
                    (0..letter.h as i32).all(|b| {
                        (0..letter.w as i32).all(|a| {
                            let lit = self.pixel([left + a, y + b]) == Some(TEXT);
                            lit == (letter.get(a, b) != 0)
                        })
                    })
                };
                let known = (' '..='~').filter(|c| font.letter(*c).is_some());
                known.into_iter().find(same).unwrap_or('#')
            });
            text.collect::<String>().trim_end().into()
        }

        fn origin(&self) -> (Layout, i32) {
            let layout = Layout::new(self.0.w as i32);
            let top = self.0.h as i32 - layout.height();
            (layout, top)
        }

        pub fn message(&self) -> String {
            let (layout, top) = self.origin();
            let [x, mid] = [layout.message[0] + 26, layout.message[1] + top];
            let line = |y| self.line("hud.typeface", [x, y], MESSAGE_LENGTH);
            let one = line(mid - 4);
            if one.contains('#') || one.is_empty() {
                format!("{} {}", line(mid - 10), line(mid - 10 + LINE + 1))
            } else {
                one
            }
        }

        /// The words that stand above the message.
        pub fn slow(&self) -> String {
            let (layout, top) = self.origin();
            let [x, y] = layout.slow();
            let read = self.line("hud.typeface", [x, y + top], SLOW.len());
            if read.contains('#') {
                String::new()
            } else {
                read
            }
        }

        /// The sign before the message.
        pub fn sign(&self) -> Sign {
            let (layout, top) = self.origin();
            let at = [layout.message[0] + 12, layout.message[1] + top];
            match () {
                () if self.sprite("hud.refused", 0, at) => Sign::Refused,
                () if self.sprite("hud.limit", 0, at) => Sign::Limit,
                () => Sign::None,
            }
        }

        /// Active, rescued and lost walkers.
        pub fn counts(&self) -> [String; 3] {
            let (layout, top) = self.origin();
            [0, 1, 2].map(|i| {
                let [x, mid] = layout.counts[i];
                let y = top + mid - if i == 2 { 2 } else { 7 };
                self.line("hud.digits", [x + 34, y], 3)
            })
        }

        /// How a button looks, told from its ring, and whether it has the mark of a limit.
        pub fn button(&self, button: Button) -> (Look, bool) {
            let [x, y] = button.place([self.0.w as i32, self.0.h as i32]);
            let looks = [Look::Idle, Look::Focused, Look::Selected, Look::Unavailable];
            let share = |i: usize| self.share("hud.slot", i, [x, y]);
            let best = (0..4).max_by(|a, b| share(*a).total_cmp(&share(*b)));
            let marked = self.sprite("hud.limit", 0, [x + 13, y + 11]);
            (looks[best.unwrap()], marked)
        }
    }

    /// Whether the message panel shows the whole text.
    pub fn fits(text: &str) -> bool {
        wrap(text, MESSAGE_LENGTH).len() <= MESSAGE_LINES
    }

    #[test]
    fn long_messages_take_two_lines() {
        assert_eq!(wrap("Pause: Space", MESSAGE_LENGTH), ["Pause: Space"]);
        let text = "This replay is for a level that this game does not have.";
        assert_eq!(
            wrap(text, MESSAGE_LENGTH),
            [
                "This replay is for a level that this",
                "game does not have."
            ]
        );
        assert!(fits(text));
        assert!(!fits(&"longer ".repeat(12)));
        assert_eq!(wrap("in /a/long/path", 7), ["in", "/a/long", "/path"]);
        for button in Button::ALL {
            assert_eq!(wrap(button.label(), MESSAGE_LENGTH).len(), 1, "{button:?}");
        }
    }

    /// Nothing in the strip overlaps or is cut off, at every width that a window can have.
    #[test]
    fn strip_holds_everything_at_every_width() {
        for width in LEAST_WIDTH as i32..=3440 {
            let layout = Layout::new(width);
            let mut areas = vec![];
            for [x, mid] in layout.counts {
                areas.push([x, x + 80, mid - 18, mid + 18]);
            }
            for button in Button::ALL {
                let [x, mid] = button.place([width, layout.height()]);
                areas.push([x - 20, x + 20, mid - 20, mid + 20]);
                assert_eq!(Button::at([x, mid], [width, layout.height()]), Some(button));
            }
            let [x, mid] = layout.message;
            areas.push([x, x + MESSAGE_WIDTH, mid - 13, mid + 13]);
            let [x, y] = layout.slow();
            areas.push([x, x + SLOW.len() as i32 * 6, y, y + LINE]);
            for (i, [left, right, top, bottom]) in areas.iter().enumerate() {
                assert!(*left >= 0 && *right <= width, "{width}: {i}");
                assert!(*top >= 0 && *bottom <= layout.height(), "{width}: {i}");
                for [l, r, t, b] in &areas[..i] {
                    let apart = left >= r || l >= right || top >= b || t >= bottom;
                    assert!(apart, "{width}: {i}");
                }
            }
            assert_eq!(layout.rows == 1, width >= 1210, "{width}");
        }
        assert_eq!(Layout::new(960).rows, 2); // 1920 × 1080
    }
}
