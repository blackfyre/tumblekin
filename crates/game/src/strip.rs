//! The tool strip along the lower border, and all text.

use crate::camera::STRIP;
use crate::library::{Library, Sprite};
use draw::Image;

const DARK: u8 = 13;
const PANEL: u8 = 14;
const DIM: u8 = 15;
const TEXT: u8 = 16;
const ACCENT: u8 = 18;

/// Characters that fit into one line of the message panel. It has two.
const MESSAGE_LENGTH: usize = 39;
const LINE: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Dig,
    Bridge,
    Block,
    Spawn,
    Crate,
    Pour,
    Remove,
    Fire,
    Pause,
    Resume,
    Step,
    Reset,
    Save,
    Open,
}

impl Button {
    pub const ALL: [Self; 14] = [
        Self::Dig,
        Self::Bridge,
        Self::Block,
        Self::Spawn,
        Self::Crate,
        Self::Pour,
        Self::Remove,
        Self::Fire,
        Self::Pause,
        Self::Resume,
        Self::Step,
        Self::Reset,
        Self::Save,
        Self::Open,
    ];

    fn icon(self) -> &'static str {
        match self {
            Self::Dig => "icon.skill-dig",
            Self::Bridge => "icon.skill-bridge",
            Self::Block => "icon.skill-block",
            Self::Spawn => "icon.tool-spawn",
            Self::Crate => "icon.tool-crate",
            Self::Pour => "icon.tool-pour",
            Self::Remove => "icon.tool-remove",
            Self::Fire => "icon.tool-fire",
            Self::Pause => "icon.time-pause",
            Self::Resume => "icon.time-resume",
            Self::Step => "icon.time-step",
            Self::Reset => "icon.time-reset",
            Self::Save => "icon.replay-save",
            Self::Open => "icon.replay-open",
        }
    }

    /// Its name and its key.
    pub fn label(self) -> &'static str {
        match self {
            Self::Dig => "Dig: key 1",
            Self::Bridge => "Bridge: key 2",
            Self::Block => "Block, or end blocking: key 3",
            Self::Spawn => "Spawn a walker: key 4",
            Self::Crate => "Crate: key 5, again for the other",
            Self::Pour => "Pour water: key 6",
            Self::Remove => "Remove ground: key 7",
            Self::Fire => "Fire the catapult: key 8",
            Self::Pause => "Pause: Space",
            Self::Resume => "Go on: Space",
            Self::Step => "One tick while paused: N",
            Self::Reset => "Start again: R",
            Self::Save => "Save a replay: F5",
            Self::Open => "Play the newest replay: F9",
        }
    }

    /// Distance of its middle from the left border.
    pub fn x(self) -> i32 {
        let i = self as i32;
        let gaps = [3, 8, 12].iter().filter(|first| i >= **first).count() as i32;
        312 + 42 * i + 18 * gaps
    }

    /// The button at a place in a picture of this height.
    pub fn at([x, y]: [i32; 2], height: i32) -> Option<Self> {
        let middle = middle(height);
        let hit = |b: &Self| (x - b.x()).abs() <= 18 && (y - middle).abs() <= 18;
        Self::ALL.into_iter().find(hit)
    }
}

fn middle(height: i32) -> i32 {
    height - STRIP + 27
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
}

fn put(to: &mut Image, sprite: &Sprite, x: i32, y: i32) {
    to.draw(&sprite.art, x - sprite.pivot[0], y - sprite.pivot[1]);
}

/// Writes text in one colour, with its left top corner at `x`, `y`. The lettering has only the
/// characters of ASCII, so others become question marks.
fn write(to: &mut Image, library: &Library, font: &str, text: &str, x: i32, y: i32) {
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
    let height = to.h as i32;
    let (top, mid) = (height - STRIP, middle(height));
    let art = &library.sprite("hud.strip").frames[0].art;
    for i in 0..to.w.div_ceil(art.w) {
        to.draw(art, (i * art.w) as i32, top);
    }
    let signs = ["hud.count-active", "hud.count-rescued", "hud.count-lost"];
    for (i, (sign, count)) in signs.iter().zip(strip.counts).enumerate() {
        let x = 10 + i as i32 * 88;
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
        let (x, look) = (button.x(), (strip.look)(button));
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
    let x = Button::Open.x() + 48;
    panel(to, x, mid - 13, 268, 26);
    let sign = match strip.sign {
        Sign::None => None,
        Sign::Refused => Some("hud.refused"),
        Sign::Limit => Some("hud.limit"),
    };
    if let Some(sign) = sign {
        put(to, &library.sprite(sign).frames[0], x + 12, mid);
    }
    let [first, second] = two_lines(strip.text);
    let y = if second.is_empty() { mid - 4 } else { mid - 10 };
    write(to, library, "hud.typeface", &first, x + 26, y);
    write(to, library, "hud.typeface", &second, x + 26, y + LINE + 1);
}

/// Breaks a message between two words. What does not fit into two lines is left out.
fn two_lines(text: &str) -> [String; 2] {
    let mut lines = [String::new(), String::new()];
    let mut line = 0;
    for word in text.split_whitespace() {
        let used = lines[line].chars().count();
        if used > 0 && used + 1 + word.chars().count() > MESSAGE_LENGTH && line == 0 {
            line = 1;
        }
        if !lines[line].is_empty() {
            lines[line].push(' ');
        }
        lines[line].push_str(word);
    }
    lines.map(|l| l.chars().take(MESSAGE_LENGTH).collect())
}

fn panel(to: &mut Image, x: i32, y: i32, w: i32, h: i32) {
    to.fill(x, y, w, h, DARK);
    to.fill(x + 1, y + 1, w - 2, h - 2, PANEL);
}

/// A panel with lines of text in the middle of the view.
pub fn page(to: &mut Image, library: &Library, lines: &[String]) {
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    let cell = library.sprite("hud.typeface").cell();
    let (w, h) = (longest * cell[0] + 24, lines.len() as i32 * (LINE + 4) + 20);
    let x = (to.w as i32 - w) / 2;
    let y = (to.h as i32 - STRIP - h).max(0) / 2;
    to.fill(x - 1, y - 1, w + 2, h + 2, ACCENT);
    panel(to, x, y, w, h);
    for (i, line) in lines.iter().enumerate() {
        let y = y + 12 + i as i32 * (LINE + 4);
        write(to, library, "hud.typeface", line, x + 12, y);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Whether the message panel shows the whole text.
    pub fn fits(text: &str) -> bool {
        two_lines(text).join(" ").trim_end() == text
    }

    #[test]
    fn long_messages_take_two_lines() {
        assert_eq!(two_lines("Pause: Space"), ["Pause: Space", ""]);
        let text = "This replay is for a level that this game does not have.";
        assert_eq!(
            two_lines(text),
            [
                "This replay is for a level that this",
                "game does not have."
            ]
        );
        assert!(fits(text));
        assert!(!fits(&"longer ".repeat(12)));
        for button in Button::ALL {
            assert!(two_lines(button.label())[1].is_empty(), "{button:?}");
        }
    }

    /// The controls lie beside each other, and none is hidden at the smallest window.
    #[test]
    fn buttons_do_not_overlap() {
        for x in 0..1280 {
            let hits = Button::ALL.iter().filter(|b| (x - b.x()).abs() <= 18);
            assert!(hits.count() <= 1, "{x}");
        }
        for button in Button::ALL {
            assert_eq!(Button::at([button.x(), 700], 720), Some(button));
            assert_eq!(Button::at([button.x(), 660], 720), None);
        }
    }
}
