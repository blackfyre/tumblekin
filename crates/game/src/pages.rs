//! The pages that need no packed file: the one while the game loads, and the one when it cannot
//! start. Their letters are part of the program, and their colours and their pointer are their own.

use crate::camera::Camera;
use crate::strip::{ACCENT, DARK, LINE, TEXT, panel, wrap};
use draw::Image;
use palette::Colour;
use std::sync::OnceLock;

/// The source of the lettering in the packed files.
static LETTERS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/shared/hud/typeface/00.png"
));
/// Width and height of a character, and how many stand in a row, from the space onwards.
const CELL: [i32; 2] = [6, 10];
const COLUMNS: i32 = 16;

/// The size of the practice level in cells, so that the pages are as large as the menu after them.
const LEVEL: [i32; 2] = [1024, 512];

/// Free pixels between the frame and what stands in it.
const BORDER: i32 = 14;
/// Widths of the two pages, unless the picture is narrower.
const LOADING: i32 = 300;
const PROBLEM: i32 = 460;
/// Height of the entry. A target should have at least 24 screen pixels.
const ENTRY: i32 = 24;

const CANNOT_START: &str = "The game cannot start";
const REASON: &str = "Some of its files are missing or damaged.";
const WHAT_TO_DO: &str = "Unpack the whole download again into a new folder, and start the game \
                          from there. Your settings and replays are kept.";

/// What the game loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Art,
    Sound,
    Level,
}

impl Step {
    fn text(self) -> &'static str {
        match self {
            Self::Art => "Loading the art",
            Self::Sound => "Loading the sound",
            Self::Level => "Loading the level",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page<'a> {
    Loading {
        step: Step,
        /// Full seconds since loading began.
        seconds: u64,
    },
    /// The game cannot start. The text names the file and the reason.
    Problem(&'a str),
}

/// Size of the picture for a window, and the screen pixels for each of its pixels.
pub fn fit(window: [u32; 2]) -> ([usize; 2], u32) {
    Camera::new(LEVEL).fit(window)
}

/// The colours of the pages. The numbers are those of the interface in every packed palette.
pub fn colours() -> Vec<Colour> {
    let mut colours = vec![[12, 10, 24]; 256];
    colours[usize::from(crate::strip::PANEL)] = [44, 42, 80];
    colours[usize::from(TEXT)] = [255, 240, 160];
    colours[usize::from(ACCENT)] = [255, 184, 64];
    colours
}

struct Line {
    text: String,
    at: [i32; 2],
    large: bool,
}

/// Where everything stands. Areas are left border, upper border, width and height.
struct Places {
    area: [i32; 4],
    lines: Vec<Line>,
    /// Upper border of the line above the detail.
    rule: Option<i32>,
    entry: [i32; 4],
}

impl Page<'_> {
    /// Whether a place in a picture of this size is on the entry that ends the game.
    pub fn is_quit(&self, [x, y]: [i32; 2], size: [i32; 2]) -> bool {
        let [left, top, w, h] = self.places(size).entry;
        (left..left + w).contains(&x) && (top..top + h).contains(&y)
    }

    pub fn draw(&self, to: &mut Image, pointer: Option<[i32; 2]>) {
        let places = self.places([to.w as i32, to.h as i32]);
        to.px.fill(DARK);
        let [x, y, w, h] = places.area;
        to.fill(x, y, w, h, ACCENT);
        panel(to, x + 1, y + 1, w - 2, h - 2);
        if let Some(y) = places.rule {
            to.fill(x + BORDER, y, w - 2 * BORDER, 1, DARK);
        }
        // As the menu shows the entry that Enter uses. While the game loads, Enter does nothing.
        let chosen = matches!(self, Self::Problem(_));
        let [x, y, w, h] = places.entry;
        to.fill(x, y, w, h, if chosen { ACCENT } else { TEXT });
        to.fill(x + 1, y + 1, w - 2, h - 2, DARK);
        for line in &places.lines {
            let text = lettered(&line.text);
            let text = if line.large { text.enlarged(2) } else { text };
            to.draw(&text, line.at[0], line.at[1]);
        }
        if let Some([x, y]) = pointer {
            draw_pointer(to, x, y);
        }
    }

    fn places(&self, size: [i32; 2]) -> Places {
        match self {
            Self::Loading { step, seconds } => loading(*step, *seconds, size),
            Self::Problem(detail) => problem(detail, size),
        }
    }
}

fn width(text: &str) -> i32 {
    text.chars().count() as i32 * CELL[0]
}

/// The left upper corner of a page in the middle of the picture.
fn corner([width, height]: [i32; 2], w: i32, h: i32) -> [i32; 2] {
    [(width - w) / 2, (height - h).max(0) / 2]
}

fn loading(step: Step, seconds: u64, size: [i32; 2]) -> Places {
    let w = LOADING.min(size[0]);
    let h = BORDER + 2 * LINE + 8 + LINE + 12 + ENTRY + BORDER;
    let [x, y] = corner(size, w, h);
    let counted = match seconds {
        0 => String::new(),
        1 => "1 second".into(),
        more => format!("{more} seconds"),
    };
    let quit = "Quit (Ctrl+Q)";
    let entry = [x + (w - 120) / 2, y + h - BORDER - ENTRY, 120, ENTRY];
    let line = |text: &str, y: i32, large: bool| Line {
        text: text.into(),
        at: [x + (w - width(text) * if large { 2 } else { 1 }) / 2, y],
        large,
    };
    Places {
        area: [x, y, w, h],
        lines: vec![
            line(step.text(), y + BORDER, true),
            line(&counted, y + BORDER + 2 * LINE + 8, false),
            line(quit, entry[1] + (ENTRY - LINE) / 2, false),
        ],
        rule: None,
        entry,
    }
}

fn problem(detail: &str, size: [i32; 2]) -> Places {
    let w = PROBLEM.min(size[0]);
    let length = ((w - 2 * BORDER) / CELL[0]).max(1) as usize;
    let large = 2 * width(CANNOT_START) <= w - 2 * BORDER;
    let heading = if large { 2 * LINE } else { LINE };
    let step = LINE + 3;
    let mut plain = vec![REASON.to_owned()];
    plain.extend(wrap(WHAT_TO_DO, length));
    let mut detail = wrap(&format!("Detail: {detail}"), length);
    let height = |plain: usize, detail: usize| {
        let lines = (plain + detail) as i32 * step;
        BORDER + heading + 8 + lines + 9 + 8 + ENTRY + BORDER
    };
    // A reason can be longer than any picture. The terminal has all of it.
    let room = (size[1] - height(plain.len(), 0)) / step;
    let room = room.max(1) as usize;
    if detail.len() > room {
        detail.truncate(room);
        if let Some(last) = detail.last_mut() {
            let kept = last.chars().take(length.saturating_sub(4));
            *last = kept.chain(" ...".chars()).collect();
        }
    }
    let h = height(plain.len(), detail.len());
    let [x, y] = corner(size, w, h);
    let left = x + BORDER;
    let mut lines = vec![Line {
        text: CANNOT_START.into(),
        at: [left, y + BORDER],
        large,
    }];
    let mut at = y + BORDER + heading + 8;
    let mut add = |all: Vec<String>, at: &mut i32| {
        for text in all {
            lines.push(Line {
                text,
                at: [left, *at],
                large: false,
            });
            *at += step;
        }
    };
    add(plain, &mut at);
    let rule = at + 2;
    at += 9;
    add(detail, &mut at);
    let entry = [left, at + 8, w - 2 * BORDER, ENTRY];
    let row = entry[1] + (ENTRY - LINE) / 2;
    for (text, x) in [
        (">", left + 8),
        ("Quit", left + 20),
        ("Enter", left + entry[2] - 9 - width("Enter")),
    ] {
        lines.push(Line {
            text: text.into(),
            at: [x, row],
            large: false,
        });
    }
    Places {
        area: [x, y, w, h],
        lines,
        rule: Some(rule),
        entry,
    }
}

// ── Letters and pointer ─────────────────────────────────────────────────

/// The sheet with all letters. Everything that is not 0 is part of a letter.
fn sheet() -> &'static Image {
    static SHEET: OnceLock<Image> = OnceLock::new();
    SHEET.get_or_init(|| {
        // The file is part of the program, and a test reads all of it.
        let decoder = png::Decoder::new(std::io::Cursor::new(LETTERS));
        let mut reader = decoder.read_info().expect("a picture");
        let info = reader.info();
        let mut sheet = Image::new(info.width as usize, info.height as usize);
        reader.next_frame(&mut sheet.px).expect("8 bits a pixel");
        sheet
    })
}

/// One line of text. Characters that the sheet does not have become question marks.
fn lettered(text: &str) -> Image {
    let [w, h] = CELL;
    let mut line = Image::new((width(text) as usize).max(1), h as usize);
    for (i, c) in text.chars().enumerate() {
        let c = if (' '..='~').contains(&c) { c } else { '?' };
        let n = c as i32 - ' ' as i32;
        let (x, y) = (n % COLUMNS * w, n / COLUMNS * h);
        let mut letter = sheet().crop(x, y, w as usize, h as usize);
        let lit = letter.px.iter_mut().filter(|n| **n != 0);
        lit.for_each(|n| *n = TEXT);
        line.draw(&letter, i as i32 * w, 0);
    }
    line
}

/// A plain arrow, because the pointer of the game is packed art. Its tip is the place.
const POINTER: [&str; 13] = [
    "o",
    "oo",
    "o#o",
    "o##o",
    "o###o",
    "o####o",
    "o#####o",
    "o######o",
    "o####oooo",
    "o##o#o",
    "oo o##o",
    "o   o#o",
    "     oo",
];

fn draw_pointer(to: &mut Image, x: i32, y: i32) {
    for (b, row) in POINTER.iter().enumerate() {
        for (a, c) in row.chars().enumerate() {
            let number = match c {
                'o' => DARK,
                '#' => TEXT,
                _ => continue,
            };
            to.fill(x + a as i32, y + b as i32, 1, 1, number);
        }
    }
}

#[cfg(test)]
mod tests;
