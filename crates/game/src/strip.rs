//! The tool strip along the lower border, and all text.

use crate::camera::STRIP;
use crate::library::{Library, Sprite};
use draw::Image;
use sim::{Item, Offer, Skill, Supply};

pub(crate) const DARK: u8 = 13;
pub(crate) const PANEL: u8 = 14;
pub(crate) const TEXT: u8 = 16;
pub(crate) const ACCENT: u8 = 18;
const WARN: u8 = 20;

/// What the strip says while play does not keep up with the clock.
pub(crate) const SLOW: &str = "Running slow";
/// Stands above the number of the lost count.
const STOPPED: &str = "Stopped";
pub(crate) const LINE: i32 = 10;
/// Narrowest picture that shows the whole strip.
pub const LEAST_WIDTH: u32 = 288;

/// Free art pixels at both borders of the strip.
const BORDER: i32 = 10;
/// Height of the first row where one row is not enough, and of each row below the second. Those
/// have room for the lamps of the row under them.
const LOW: i32 = 48;
const LOWER: i32 = 56;
/// Width of the card of the counts, and its height in a high and in a low row.
const CARD: [i32; 3] = [164, 54, 36];
/// Space between two groups, if there is enough, and otherwise.
const GAPS: [i32; 2] = [16, 7];
/// Space that sets a control apart from the one before it.
const APART: i32 = 4;
/// Width of the border around a control on which the pointer rests.
const RING: i32 = 2;
/// How far a selected control is raised in its picture, and in a low row.
const RAISED: i32 = 6;
const RAISED_LOW: i32 = 3;
/// Rows of the upper end of a tag, which a low row has no room for.
const CUT: i32 = 10;
/// Free pixels at the left and above a ground, for its shadow, its border, and its string or lamp.
const AROUND: [i32; 2] = [4, 20];
/// Free pixels between the text of a slip and its border, and the place that a sign takes.
const MARGIN: i32 = 6;
const SIGN: i32 = 16;
/// The digits of what is left. They are larger and bolder than the key beside them.
const LEFT_FONT: &str = "hud.supply-digits";
/// Upper border of these digits, from the lower border of the ground. The icon ends above it.
const LEFT_TOP: i32 = 11;

/// What a control is for. Each kind has a ground of its own shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Skill,
    Tool,
    /// Time and the menu.
    Game,
}

impl Kind {
    fn ground(self) -> &'static str {
        match self {
            Self::Skill => "hud.tag",
            Self::Tool => "hud.block",
            Self::Game => "hud.plate",
        }
    }

    /// Width and height of the ground.
    fn size(self, low: bool) -> [i32; 2] {
        match self {
            Self::Skill => [36, if low { 50 - CUT } else { 50 }],
            Self::Tool => [36, 42],
            Self::Game => [28, 28],
        }
    }

    /// Free pixels between two of them.
    fn space(self) -> i32 {
        match self {
            Self::Skill | Self::Tool => 2,
            Self::Game => 3,
        }
    }

    /// Middle of the icon, from the upper border of the ground.
    fn icon(self, low: bool) -> i32 {
        match self {
            Self::Skill => 25 - if low { CUT } else { 0 },
            Self::Tool => 18,
            Self::Game => 14,
        }
    }

    /// Upper border of the ground, from the upper border of its row.
    fn top(self, low: bool) -> i32 {
        match (self, low) {
            (Self::Skill, false) => 23,
            (Self::Tool, false) => 31,
            (Self::Game, false) => 38,
            (Self::Skill, true) => 6,
            (Self::Tool, true) => 4,
            (Self::Game, true) => 11,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Dig,
    Bridge,
    Block,
    Swim,
    SoftLanding,
    Tunnel,
    Spawn,
    Crate,
    Pour,
    Remove,
    Fire,
    Clear,
    Pause,
    Resume,
    Step,
    Reset,
    Menu,
}

impl Button {
    /// In the order of the strip.
    pub const ALL: [Self; 17] = [
        Self::Dig,
        Self::Bridge,
        Self::Block,
        Self::Swim,
        Self::SoftLanding,
        Self::Tunnel,
        Self::Spawn,
        Self::Crate,
        Self::Pour,
        Self::Remove,
        Self::Fire,
        Self::Clear,
        Self::Pause,
        Self::Resume,
        Self::Step,
        Self::Reset,
        Self::Menu,
    ];

    fn kind(self) -> Kind {
        match self {
            Self::Dig
            | Self::Bridge
            | Self::Block
            | Self::Swim
            | Self::SoftLanding
            | Self::Tunnel => Kind::Skill,
            Self::Spawn | Self::Crate | Self::Pour | Self::Remove | Self::Fire | Self::Clear => {
                Kind::Tool
            }
            Self::Pause | Self::Resume | Self::Step | Self::Reset | Self::Menu => Kind::Game,
        }
    }

    /// The key that its ground shows. Plates have no room for the words Space and Esc.
    fn key(self) -> &'static str {
        match self {
            Self::Dig => "1",
            Self::Bridge => "2",
            Self::Block => "3",
            Self::Swim => "9",
            Self::SoftLanding => "0",
            Self::Tunnel => "G",
            Self::Spawn => "4",
            Self::Crate => "5",
            Self::Pour => "6",
            Self::Remove => "7",
            Self::Fire => "8",
            Self::Clear => "X",
            _ => "",
        }
    }

    pub fn control(self, look: Look, focused: bool) -> Control<'static> {
        Control {
            kind: self.kind(),
            icon: Some(self.icon()),
            key: self.key(),
            left: None,
            apart: self.is_apart(),
            look,
            focused,
        }
    }

    /// Whether a wider space keeps the hand from it. Clear all ends the level.
    fn is_apart(self) -> bool {
        self == Self::Clear
    }

    /// What it uses up. The others are always there, without a number.
    pub fn item(self) -> Option<Item> {
        match self {
            Self::Dig => Some(Item::Skill(Skill::Dig)),
            Self::Bridge => Some(Item::Skill(Skill::Bridge)),
            Self::Block => Some(Item::Skill(Skill::Block)),
            Self::Swim => Some(Item::Skill(Skill::Swim)),
            Self::SoftLanding => Some(Item::Skill(Skill::SoftLanding)),
            Self::Tunnel => Some(Item::Skill(Skill::Tunnel)),
            Self::Spawn => Some(Item::Spawn),
            Self::Crate => Some(Item::Crate),
            Self::Pour => Some(Item::Pour),
            Self::Remove => Some(Item::Remove),
            Self::Fire => Some(Item::Fire),
            Self::Clear | Self::Pause | Self::Resume | Self::Step | Self::Reset | Self::Menu => {
                None
            }
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Dig => "icon.skill-dig",
            Self::Bridge => "icon.skill-bridge",
            Self::Block => "icon.skill-block",
            Self::Swim => "icon.skill-swim",
            Self::SoftLanding => "icon.skill-soft-landing",
            Self::Tunnel => "icon.skill-tunnel",
            Self::Spawn => "icon.tool-spawn",
            Self::Crate => "icon.tool-crate",
            Self::Pour => "icon.tool-pour",
            Self::Remove => "icon.tool-remove",
            Self::Fire => "icon.tool-fire",
            Self::Clear => "icon.tool-clear",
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
            Self::SoftLanding => "Soft landing, kept once learnt: key 0",
            Self::Tunnel => "Tunnel through a wall ahead: key G",
            Self::Spawn => "Spawn a walker: key 4",
            Self::Crate => "Crate: key 5, again for the other",
            Self::Pour => "Pour water: key 6",
            Self::Remove => "Remove ground: key 7",
            Self::Fire => "Fire the catapult: key 8",
            Self::Clear => "Clear all, if used twice: key X",
            Self::Pause => "Pause: Space",
            Self::Resume => "Go on: Space",
            Self::Step => "One tick while paused: N",
            Self::Reset => "Start again: R",
            Self::Menu => "Menu: Esc",
        }
    }

    /// Its middle in a picture of this size, in a level that offers everything.
    pub fn place(self, size: [i32; 2]) -> [i32; 2] {
        let place = Buttons::all().place(self, size);
        place.expect("this strip has every button")
    }
}

/// The name that messages use.
impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::SoftLanding => f.write_str("Soft landing"),
            _ => write!(f, "{self:?}"),
        }
    }
}

/// The buttons that a level has in its strip, in their order. What it does not offer is not there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buttons(Vec<Button>);

impl Buttons {
    pub fn all() -> Self {
        Self(Button::ALL.to_vec())
    }

    pub fn of(supply: &Supply) -> Self {
        let offered = |b: &Button| b.item().is_none_or(|i| supply.offer(i) != Offer::Missing);
        Self(Button::ALL.into_iter().filter(offered).collect())
    }

    pub fn iter(&self) -> impl Iterator<Item = Button> {
        self.0.iter().copied()
    }

    pub fn layout(&self, width: i32) -> Layout {
        let controls: Vec<_> = self.iter().map(|b| (b.kind(), b.is_apart())).collect();
        Layout::of(width, &controls)
    }

    /// The middle of a button in a picture of this size.
    pub fn place(&self, button: Button, [width, height]: [i32; 2]) -> Option<[i32; 2]> {
        let layout = self.layout(width);
        let [x, y] = layout.controls[self.iter().position(|b| b == button)?];
        let [w, h] = button.kind().size(layout.low);
        Some([x + w / 2, y + h / 2 + height - layout.height])
    }

    /// The button at a place in a picture of this size.
    pub fn at(&self, [x, y]: [i32; 2], [width, height]: [i32; 2]) -> Option<Button> {
        let layout = self.layout(width);
        let y = y - height + layout.height;
        let hit = |(button, [left, top]): &(Button, [i32; 2])| {
            let [w, h] = button.kind().size(layout.low);
            (*left..left + w).contains(&x) && (*top..top + h).contains(&y)
        };
        let places = layout.controls.iter().copied();
        let found = self.iter().zip(places).find(hit);
        found.map(|(button, _)| button)
    }
}

/// A row that is being filled.
struct Row {
    /// Where the next ground stands, or where the last one ends.
    x: i32,
    /// Upper border of the row.
    top: i32,
    low: bool,
}

impl Row {
    /// Places controls from here on, with a gap between two kinds. What does not fit into the
    /// width goes into another row. Returns the last row and its end too.
    fn fill(mut self, controls: &[(Kind, bool)], gap: i32, width: i32) -> (Vec<[i32; 2]>, Self) {
        let first = self.x;
        let mut before: Option<Kind> = None;
        let mut places = vec![];
        for (kind, apart) in controls {
            if let Some(before) = before {
                self.x += match before {
                    _ if before != *kind => gap,
                    _ if *apart => before.space() + APART,
                    _ => before.space(),
                };
            }
            let [w, _] = kind.size(self.low);
            if self.x + w + RING > width {
                (self.x, self.top) = (first, self.top + LOWER);
            }
            places.push([self.x, self.top + kind.top(self.low)]);
            self.x += w;
            before = Some(*kind);
        }
        (places, self)
    }
}

/// Where everything stands in a strip of some width. Measured from its left top corner.
pub struct Layout {
    /// Whether one high row was not enough.
    low: bool,
    height: i32,
    /// Left top corner of the card with the counts, and of the ground of each control.
    card: [i32; 2],
    controls: Vec<[i32; 2]>,
}

impl Layout {
    /// The strip of a level that offers everything. No level of the game has a higher one.
    pub fn new(width: i32) -> Self {
        Buttons::all().layout(width)
    }

    /// One high row where the width allows it. Otherwise time and the menu stand beside the card,
    /// and skills and tools take as many low rows below it as they need. The second value of each
    /// control says whether it stands apart from the one before it.
    pub fn of(width: i32, controls: &[(Kind, bool)]) -> Self {
        let beside_card = BORDER + CARD[0];
        for gap in GAPS {
            let row = Row {
                x: beside_card + gap,
                top: 0,
                low: false,
            };
            let (places, end) = row.fill(controls, gap, i32::MAX);
            if end.x + BORDER / 2 <= width {
                return Self {
                    low: false,
                    height: STRIP,
                    card: [BORDER, 19],
                    controls: places,
                };
            }
        }
        let gap = GAPS[1];
        let row = Row {
            x: beside_card + gap,
            top: 0,
            low: true,
        };
        let (game, others): (Vec<_>, Vec<_>) = controls.iter().partition(|c| c.0 == Kind::Game);
        let (beside, end) = row.fill(&game, gap, i32::MAX);
        let fits = end.x + BORDER / 2 <= width;
        let below = if fits { others } else { controls.to_vec() };
        let row = Row {
            x: BORDER,
            top: LOW,
            low: true,
        };
        let (below, end) = row.fill(&below, gap, width);
        let (mut beside, mut below) = (beside.into_iter(), below.into_iter());
        let next = |(kind, _): &(Kind, bool)| match kind {
            Kind::Game if fits => beside.next(),
            _ => below.next(),
        };
        Self {
            low: true,
            height: end.top + LOW,
            card: [BORDER, 3],
            controls: controls.iter().filter_map(next).collect(),
        }
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    /// Left top corner of the ground of each control, from the left top corner of the strip.
    pub fn controls(&self) -> &[[i32; 2]] {
        &self.controls
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Idle,
    Selected,
    Unavailable,
    /// Unavailable, because a limit is reached.
    Limit,
}

/// What the strip shows of a control.
#[derive(Clone, Copy)]
pub struct Control<'a> {
    pub kind: Kind,
    /// A control without a picture yet shows only its ground.
    pub icon: Option<&'a str>,
    /// Stands in the lower left corner, if it is not empty.
    pub key: &'a str,
    /// How often it can still be used, for the lower right corner.
    pub left: Option<u32>,
    /// Whether there is a wider space before it.
    pub apart: bool,
    pub look: Look,
    /// Whether the pointer is on it.
    pub focused: bool,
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
    pub controls: &'a [Control<'a>],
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

/// Writes text in one colour, with its left top corner at the place. The lettering has only the
/// characters of ASCII, so others become question marks.
pub(crate) fn write(
    to: &mut Image,
    library: &Library,
    font: &str,
    text: &str,
    [x, y]: [i32; 2],
    colour: u8,
) {
    let font = library.sprite(font);
    let mut at = x;
    for c in text.chars() {
        if let Some(mut letter) = font.letter(c).or_else(|| font.letter('?')) {
            letter
                .px
                .iter_mut()
                .filter(|n| **n != 0)
                .for_each(|n| *n = colour);
            to.draw(&letter, at, y);
        }
        at += font.cell()[0];
    }
}

pub fn draw(to: &mut Image, library: &Library, strip: &Strip) {
    let kinds: Vec<_> = strip.controls.iter().map(|c| (c.kind, c.apart)).collect();
    let layout = Layout::of(to.w as i32, &kinds);
    let top = to.h as i32 - layout.height;
    board(to, library, &layout, top);
    let [x, y] = layout.card;
    counts(to, library, strip.counts, [x, top + y], layout.low);
    for (control, [x, y]) in strip.controls.iter().zip(&layout.controls) {
        draw_control(to, library, control, [*x, top + y], layout.low);
    }
    let (width, slow) = (to.w as i32, slip_size(SLOW.len(), 1, Sign::None));
    if strip.slow {
        let at = [width - BORDER - slow[0], top - slow[1]];
        slip(to, library, at, &[SLOW.into()], Sign::None);
    }
    if !strip.text.is_empty() {
        let lines = wrap(strip.text, line_length(width));
        let [_, h] = slip_size(0, lines.len(), strip.sign);
        slip(to, library, [BORDER, top - h], &lines, strip.sign);
    }
}

/// The wood behind everything. Only the first row has the rail.
fn board(to: &mut Image, library: &Library, layout: &Layout, top: i32) {
    let art = &library.sprite("hud.strip").frames[0].art;
    let across = |to: &mut Image, art: &Image, y: i32| {
        for i in 0..to.w.div_ceil(art.w) {
            to.draw(art, (i * art.w) as i32, top + y);
        }
    };
    across(to, art, 0);
    let more = art.crop(0, STRIP - LOWER, art.w, LOWER as usize);
    for y in (LOW..layout.height).step_by(LOWER as usize) {
        across(to, &more, y);
    }
}

/// The colour of the card, on which text is written.
fn paper(library: &Library) -> u8 {
    let art = &library.sprite("hud.counter").frames[0].art;
    art.get(CARD[0] / 2, CARD[1] / 2)
}

/// A picture without some of its rows.
fn without_rows(art: &Image, from: i32, count: i32) -> Image {
    let mut short = Image::new(art.w, art.h - count as usize);
    let below = from + count;
    short.draw(&art.crop(0, 0, art.w, from as usize), 0, 0);
    let rest = art.crop(0, below, art.w, art.h - below as usize);
    short.draw(&rest, 0, from);
    short
}

/// Active, rescued and lost walkers, each on its part of the card.
fn counts(to: &mut Image, library: &Library, counts: [u32; 3], [x, y]: [i32; 2], low: bool) {
    let card = &library.sprite("hud.counter").frames[0].art;
    let less = CARD[1] - CARD[2];
    if low {
        // The middle of the card is plain, so nothing is missing from the short one.
        to.draw(&without_rows(card, less, less), x, y);
    } else {
        to.draw(card, x, y);
    }
    let signs = ["hud.count-active", "hud.count-rescued", "hud.count-lost"];
    for (i, (sign, count)) in signs.iter().zip(counts).enumerate() {
        let number = format!("{:03}", count.min(9999));
        let place = CountPlace::new(i, number.len(), low);
        if i == 2 {
            let at = [x + place.word[0], y + place.word[1]];
            write(to, library, "hud.typeface", STOPPED, at, DARK);
        }
        let sign = &library.sprite(sign).frames[0];
        put(to, sign, x + place.sign[0], y + place.sign[1]);
        let at = [x + place.number[0], y + place.number[1]];
        write(to, library, "hud.digits", &number, at, DARK);
    }
}

/// Where the pieces of a count stand, from the left top corner of the card.
struct CountPlace {
    /// Left top corner of the word above the lost count.
    word: [i32; 2],
    /// Middle of the sign.
    sign: [i32; 2],
    /// Left top corner of the number.
    number: [i32; 2],
}

impl CountPlace {
    fn new(count: usize, digits: usize, low: bool) -> Self {
        let middle = [25, 77, 134][count];
        let width = digits as i32 * 10;
        let word = [middle - STOPPED.len() as i32 * 3, if low { 3 } else { 4 }];
        if !low {
            return Self {
                word,
                sign: [middle, 23],
                number: [middle - width / 2, 34],
            };
        }
        // The sign, 12 pixels wide, stands before the number.
        let left = middle - (width + 13) / 2;
        let y = if count == 2 { 24 } else { 18 };
        Self {
            word,
            sign: [left + 6, y],
            number: [left + 13, y - 7],
        }
    }
}

/// One control, with the left top corner of its ground.
fn draw_control(to: &mut Image, library: &Library, c: &Control, [x, y]: [i32; 2], low: bool) {
    let frames = &library.sprite(c.kind.ground()).frames;
    let state = match c.look {
        Look::Idle => 0,
        Look::Selected => 2,
        Look::Unavailable | Look::Limit => 3,
    };
    let selected = c.look == Look::Selected;
    // The picture of the selected state is raised by `RAISED`, too much for a low row.
    let sink = if selected && low {
        RAISED - RAISED_LOW
    } else {
        0
    };
    let raised = if selected { RAISED } else { 0 };
    let short = low && c.kind == Kind::Skill;
    let picture = |frame: usize, raised: i32| {
        // The library has cut off the empty borders of each frame.
        let [w, h] = c.kind.size(false);
        let [left, top] = AROUND;
        let mut art = Image::new((w + 2 * left) as usize, (h + top + 6) as usize);
        put(&mut art, &frames[frame], left, top);
        if short { short_tag(&art, raised) } else { art }
    };
    let [left, top] = [x - AROUND[0], y - AROUND[1] + sink];
    let ground = picture(state, raised);
    to.draw(&ground, left, top);
    if c.focused {
        // The border is all that the focused picture has besides the idle one.
        let (idle, mut ring) = (picture(0, 0), picture(1, 0));
        for (n, below) in ring.px.iter_mut().zip(&idle.px) {
            *n = if n == below { 0 } else { *n };
        }
        to.draw(&ring, left, top - raised);
    }
    let y = y - raised + sink;
    let [w, h] = c.kind.size(low);
    if let Some(icon) = c.icon {
        let icon = &library.sprite(icon).frames[0];
        put(to, icon, x + w / 2, y + c.kind.icon(low));
    }
    if state == 3 {
        // The bar lies over the icon.
        let mut bar = ground;
        bar.px
            .iter_mut()
            .filter(|n| **n != WARN)
            .for_each(|n| *n = 0);
        to.draw(&bar, left, top);
    }
    // Wood is too dark for small text, so it stands on a piece of paper.
    let on_wood = c.kind != Kind::Skill;
    if !c.key.is_empty() {
        let x = x + 5;
        if on_wood {
            let width = c.key.len() as i32 * 6 + 3;
            to.fill(x - 2, y + h - 11, width, 9, paper(library));
        }
        write(to, library, "hud.typeface", c.key, [x, y + h - 11], DARK);
    }
    if let Some(left) = c.left {
        let text = left.min(99).to_string();
        let width = text.len() as i32 * library.sprite(LEFT_FONT).cell()[0];
        let x = x + w - 2 - width;
        let y = y + h - LEFT_TOP + i32::from(on_wood);
        if on_wood {
            // This one lies over the lower border of the wood.
            to.fill(x - 1, y - 1, width + 1, LEFT_TOP, paper(library));
        }
        write(to, library, LEFT_FONT, &text, [x, y], DARK);
    }
    if c.look == Look::Limit {
        put(to, &library.sprite("hud.limit").frames[0], x + 8, y + 9);
    }
}

/// A tag without its upper end and without its string.
fn short_tag(art: &Image, raised: i32) -> Image {
    let [left, top] = [AROUND[0], AROUND[1] - raised];
    let mut short = without_rows(art, top, CUT);
    if raised == 0 {
        // Only the lamp of a selected one stands above.
        short.fill(0, 0, art.w as i32, top, 0);
    }
    let [w, _] = Kind::Skill.size(true);
    // The hole for the string ends in the first of these rows.
    for x in left..left + w {
        short.set(x, top, DARK);
    }
    let ring = short.get(left - RING, top + CUT);
    if ring != 0 {
        short.fill(left - RING, top - RING, w + 2 * RING, RING, ring);
    }
    short
}

/// Characters in a line of a message. The words for slow play keep their place beside it.
fn line_length(width: i32) -> usize {
    let [slow, _] = slip_size(SLOW.len(), 1, Sign::None);
    let free = width - 3 * BORDER - slow - 2 * MARGIN - SIGN;
    (free / 6).max(1) as usize
}

fn slip_size(length: usize, lines: usize, sign: Sign) -> [i32; 2] {
    let sign = if sign == Sign::None { 0 } else { SIGN };
    let width = length as i32 * 6 + 2 * MARGIN + sign;
    [width, lines as i32 * (LINE + 1) + 7]
}

/// A slip of paper with text, and a sign before it.
fn slip(to: &mut Image, library: &Library, [x, y]: [i32; 2], lines: &[String], sign: Sign) {
    let longest = lines.iter().map(|line| line.chars().count()).max();
    let [w, h] = slip_size(longest.unwrap_or(0), lines.len(), sign);
    to.fill(x, y, w, h, DARK);
    to.fill(x + 1, y + 1, w - 2, h - 2, paper(library));
    let mut text = x + MARGIN;
    if let Some(sign) = sprite(sign) {
        put(to, &library.sprite(sign).frames[0], text + 6, y + 9);
        text += SIGN;
    }
    for (i, line) in lines.iter().enumerate() {
        let at = [text, y + 5 + i as i32 * (LINE + 1)];
        write(to, library, "hud.typeface", line, at, DARK);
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
            write(to, library, "hud.typeface", line, [x + 13, y], TEXT);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// What a player can read in a picture. The tests compare it with what the game knows.
    pub struct Seen<'a>(pub &'a Image, pub &'a Library);

    /// What a control of the strip shows.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Shown {
        pub look: Look,
        /// Whether it has the mark of a limit.
        pub marked: bool,
        pub key: String,
        pub left: String,
    }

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

        /// Reads one line of light text.
        pub fn line(&self, font: &str, at: [i32; 2], length: usize) -> String {
            self.read(font, at, length, TEXT)
        }

        fn read(&self, font: &str, [x, y]: [i32; 2], length: usize, colour: u8) -> String {
            let font = self.1.sprite(font);
            let text = (0..length as i32).map(|i| {
                let left = x + i * font.cell()[0];
                let same = |c: &char| {
                    let letter = font.letter(*c).unwrap();
                    (0..letter.h as i32).all(|b| {
                        (0..letter.w as i32).all(|a| {
                            let lit = self.pixel([left + a, y + b]) == Some(colour);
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
            let top = self.0.h as i32 - layout.height;
            (layout, top)
        }

        /// Reads ink on a slip from the bottom up, until its border ends the lines.
        fn slip(&self, x: i32) -> String {
            let (_, top) = self.origin();
            let length = line_length(self.0.w as i32) + 1;
            let mut lines = vec![];
            for i in 1..8 {
                let at = [x, top - 2 - i * (LINE + 1)];
                // Behind the last letter comes the border of the slip.
                let line = self.read("hud.typeface", at, length, DARK);
                let line = line.split('#').next().unwrap_or("").trim_end();
                if line.is_empty() {
                    break;
                }
                lines.insert(0, line.to_owned());
            }
            lines.join(" ")
        }

        pub fn message(&self) -> String {
            let sign = if self.sign() == Sign::None { 0 } else { SIGN };
            self.slip(BORDER + MARGIN + sign)
        }

        /// The words on the slip at the right end.
        pub fn slow(&self) -> String {
            let [w, _] = slip_size(SLOW.len(), 1, Sign::None);
            self.slip(self.0.w as i32 - BORDER - w + MARGIN)
        }

        /// The sign before the message, beside its first line.
        pub fn sign(&self) -> Sign {
            let (_, top) = self.origin();
            let at = |lines| {
                let [_, h] = slip_size(0, lines, Sign::None);
                [BORDER + MARGIN + 6, top - h + 9]
            };
            let shows = |name: &str| (1..8).any(|lines| self.sprite(name, 0, at(lines)));
            match () {
                () if shows("hud.refused") => Sign::Refused,
                () if shows("hud.limit") => Sign::Limit,
                () => Sign::None,
            }
        }

        /// Active, rescued and lost walkers.
        pub fn counts(&self) -> [String; 3] {
            let (layout, top) = self.origin();
            [0, 1, 2].map(|i| {
                let [x, y] = CountPlace::new(i, 3, layout.low).number;
                let at = [layout.card[0] + x, top + layout.card[1] + y];
                self.read("hud.digits", at, 3, DARK)
            })
        }

        /// How a button looks, told from its ground, and whether it has the mark of a limit.
        pub fn button(&self, button: Button) -> (Look, bool) {
            let shown = self.button_of(&Buttons::all(), button);
            (shown.look, shown.marked)
        }

        /// The same in the strip of a level with these buttons. Its key and its number are read
        /// from the picture too.
        pub fn button_of(&self, buttons: &Buttons, button: Button) -> Shown {
            let layout = buttons.layout(self.0.w as i32);
            let top = self.0.h as i32 - layout.height;
            assert!(
                !layout.low || button.kind() != Kind::Skill,
                "its tag is cut"
            );
            let place = buttons.iter().position(|b| b == button);
            let [x, y] = layout.controls[place.expect("the strip has the button")];
            let looks = [Look::Idle, Look::Selected, Look::Unavailable];
            let share = |i: usize| self.share(button.kind().ground(), i, [x, top + y]);
            let best = [0, 2, 3].map(share);
            let best = (0..3).max_by(|a, b| best[*a].total_cmp(&best[*b]));
            let marked = self.sprite("hud.limit", 0, [x + 8, top + y + 9]);
            let look = looks[best.unwrap()];
            let raised = match (look, layout.low) {
                (Look::Selected, false) => RAISED,
                (Look::Selected, true) => RAISED_LOW,
                _ => 0,
            };
            let [w, h] = button.kind().size(layout.low);
            let row = top + y - raised + h - 11;
            let key = self.read("hud.typeface", [x + 5, row], 1, DARK);
            let row = row + i32::from(button.kind() != Kind::Skill);
            let read = |x, length| self.read(LEFT_FONT, [x, row], length, DARK);
            // One digit stands at the right border. The other is missing or belongs to it.
            let right = x + w - 2;
            let (one, two) = (read(right - 8, 1), read(right - 16, 2));
            let number = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
            let left = [two, one].into_iter().find(|text| number(text));
            Shown {
                look,
                marked,
                key,
                left: left.unwrap_or_default(),
            }
        }
    }

    /// Whether one line shows the whole text in the narrowest picture that the game promises.
    pub fn fits(text: &str) -> bool {
        text.chars().count() <= line_length(640)
    }

    #[test]
    fn long_messages_take_more_lines() {
        let length = line_length(LEAST_WIDTH as i32);
        assert_eq!(wrap("Pause: Space", length), ["Pause: Space"]);
        let text = "This replay is for a level that this game does not have.";
        assert_eq!(
            wrap(text, 39),
            [
                "This replay is for a level that this",
                "game does not have."
            ]
        );
        assert!(fits(text) && !fits(&"longer ".repeat(12)));
        assert_eq!(wrap("in /a/long/path", 7), ["in", "/a/long", "/path"]);
        assert!(line_length(640) >= 78);
        for button in Button::ALL {
            assert!(fits(button.label()), "{button:?}");
        }
    }

    /// The 17 controls of the game, and the 21 that are planned: ten skills, six tools of which the
    /// last stands apart, and five for time and the menu.
    fn planned() -> [Vec<(Kind, bool)>; 2] {
        let all = |skills, tools| {
            let mut all = vec![(Kind::Skill, false); skills];
            all.extend(vec![(Kind::Tool, false); tools]);
            all.extend([(Kind::Game, false); 5]);
            all
        };
        let mut more = all(10, 6);
        more[15].1 = true;
        let mut now = all(6, 6);
        now[11].1 = true;
        [now, more]
    }

    /// Left, right, upper and lower border of the card and of every control, with the border
    /// around a focused one, and of the lamp of a selected one.
    fn areas(layout: &Layout, controls: &[(Kind, bool)]) -> Vec<[i32; 4]> {
        let [x, y] = layout.card;
        let high = CARD[if layout.low { 2 } else { 1 }];
        let mut areas = vec![[x, x + CARD[0], y, y + high]];
        for ([x, y], (kind, _)) in layout.controls.iter().zip(controls) {
            let [w, h] = kind.size(layout.low);
            let raised = if layout.low { RAISED_LOW } else { RAISED };
            // The borders of neighbours may share pixels, their grounds may not.
            areas.push([*x, x + w, y - RING, y + h + RING]);
            areas.push([x + w / 2 - 5, x + w / 2 + 5, y - raised - 8, y - RING]);
        }
        areas
    }

    /// Nothing in the strip overlaps or is cut off, at every width that a window can have.
    #[test]
    fn strip_holds_everything_at_every_width() {
        for controls in planned() {
            for width in LEAST_WIDTH as i32..=3440 {
                let layout = Layout::of(width, &controls);
                assert_eq!(layout.controls.len(), controls.len());
                let areas = areas(&layout, &controls);
                for (i, [left, right, top, bottom]) in areas.iter().enumerate() {
                    assert!(*left >= RING && right + RING <= width, "{width}: {i}");
                    assert!(*top >= 0 && *bottom <= layout.height, "{width}: {i}");
                    for (j, [l, r, t, b]) in areas[..i].iter().enumerate() {
                        let apart = left >= r || l >= right || top >= b || t >= bottom;
                        assert!(apart, "{width}: {i} and {j}");
                    }
                }
            }
        }
        for width in LEAST_WIDTH as i32..=3440 {
            let size = [width, Layout::new(width).height];
            for button in Button::ALL {
                assert_eq!(Buttons::all().at(button.place(size), size), Some(button));
            }
        }
    }

    /// "Room for new tools" and "Four skills", and the widths that `design.md` of
    /// `repaint-quiet-valley` names.
    #[test]
    fn rows_of_the_strip() {
        let [now, planned] = planned();
        let height = |width, controls: &[_]| Layout::of(width, controls).height;
        assert_eq!(
            [640, 860, 960, 1720].map(|w| height(w, &now)),
            [96, 76, 76, 76]
        );
        assert_eq!(
            [640, 860, 960, 1720].map(|w| height(w, &planned)),
            [96, 96, 76, 76]
        );
        for width in 640..3440 {
            // At most two rows, and one from 960 on.
            for controls in [&now, &planned] {
                let high = if width < 960 { 2 * LOW } else { STRIP };
                assert!(height(width, controls) <= high, "{width}");
            }
        }
        // Tools follow the skills without an empty place, and free wood is at the right end.
        let layout = Layout::of(960, &now);
        let between = |a: usize| layout.controls[a + 1][0] - layout.controls[a][0] - 36;
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6].map(between),
            [2, 2, 2, 2, 2, GAPS[0], 2]
        );
        // Clear all stands apart from the tool before it.
        let layout = Layout::of(1720, &planned);
        let left = |i: usize| layout.controls[i][0];
        assert_eq!((left(14) - left(13), left(15) - left(14)), (38, 38 + APART));
    }

    fn library() -> Library {
        crate::play::tests::library(None)
    }

    /// The picture of one control of a kind in a strip of this width.
    fn drawn(library: &Library, width: usize, change: &Control) -> (Image, [i32; 2]) {
        let controls = [*change];
        let kinds = [(change.kind, false)];
        let layout = Layout::of(width as i32, &kinds);
        let mut to = Image::new(width, layout.height as usize);
        let strip = Strip {
            counts: [0; 3],
            controls: &controls,
            sign: Sign::None,
            text: "",
            slow: false,
        };
        draw(&mut to, library, &strip);
        (to, layout.controls[0])
    }

    /// "Pointer on the selected control" and "None left", in high and in low rows: the border
    /// comes with every state, key and number can be read, and the bar lies over the icon alone.
    #[test]
    fn states_of_controls() {
        let library = library();
        for button in [Button::Dig, Button::Fire] {
            // 360 is so narrow that the rows are low.
            for (width, low) in [(960, false), (288, true)] {
                for look in [Look::Idle, Look::Selected, Look::Unavailable, Look::Limit] {
                    let mut control = button.control(look, false);
                    control.left = Some(0);
                    let layout = Layout::of(width, &[(control.kind, false)]);
                    if layout.low != low {
                        continue;
                    }
                    let (plain, [x, y]) = drawn(&library, width as usize, &control);
                    control.focused = true;
                    let (focused, _) = drawn(&library, width as usize, &control);
                    let raised = match (look, low) {
                        (Look::Selected, false) => RAISED,
                        (Look::Selected, true) => RAISED_LOW,
                        _ => 0,
                    };
                    let [w, h] = control.kind.size(low);
                    let y = y - raised;
                    for picture in [&plain, &focused] {
                        let seen = Seen(picture, &library);
                        let row = y + h - 11;
                        let key = seen.read("hud.typeface", [x + 5, row], 1, DARK);
                        assert_eq!(key, control.key, "{look:?}");
                        let row = row + i32::from(control.kind != Kind::Skill);
                        let left = seen.read(LEFT_FONT, [x + w - 10, row], 1, DARK);
                        assert_eq!(left, "0", "{look:?}");
                    }
                    let changed = (plain.px.iter().zip(&focused.px)).enumerate();
                    let changed: Vec<_> = changed.filter(|(_, (a, b))| a != b).collect();
                    assert!(
                        changed.len() > 200,
                        "{button:?} {look:?}: {}",
                        changed.len()
                    );
                    let ring = changed[0].1.1;
                    for (i, (_, n)) in changed {
                        let (i, j) = (i as i32 % width, i as i32 / width);
                        assert_eq!(n, ring);
                        let inside =
                            (x + 1..x + w - 1).contains(&i) && (y + 9..y + h - 1).contains(&j);
                        assert!(!inside, "the border covers the control");
                    }
                    let bar = plain.px.iter().filter(|n| **n == WARN).count();
                    assert_eq!(bar > 60, matches!(look, Look::Unavailable | Look::Limit));
                }
            }
        }
    }

    /// "Kinds in grey": the grounds of the three kinds have three shapes.
    #[test]
    fn kinds_have_shapes_of_their_own() {
        let library = library();
        let shape = |kind: Kind| {
            let art = &library.sprite(kind.ground()).frames[0].art;
            (0..art.h)
                .map(|y| {
                    art.px[y * art.w..][..art.w]
                        .iter()
                        .filter(|n| **n != 0)
                        .count()
                })
                .collect::<Vec<_>>()
        };
        let [a, b, c] = [Kind::Skill, Kind::Tool, Kind::Game].map(shape);
        assert!(a != b && b != c && a != c);
    }

    /// "No message": nothing is drawn above the strip.
    #[test]
    fn no_slip_without_a_message() {
        let library = library();
        let mut to = Image::new(960, 200);
        let mut strip = Strip {
            counts: [1, 2, 3],
            controls: &Button::ALL.map(|b| b.control(Look::Idle, false)),
            sign: Sign::None,
            text: "",
            slow: false,
        };
        draw(&mut to, &library, &strip);
        let above = 960 * (200 - STRIP as usize);
        assert!(to.px[..above].iter().all(|n| *n == 0));
        strip.text = "Pause: Space";
        draw(&mut to, &library, &strip);
        assert!(to.px[..above].iter().any(|n| *n != 0));
        assert_eq!(Seen(&to, &library).message(), "Pause: Space");
    }
}
