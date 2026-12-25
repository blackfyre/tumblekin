//! `game-menu`: the pages by themselves. `play::menu_tests` uses them in a game.

use super::*;
use crate::camera::Camera;
use crate::play::tests::library;
use crate::strip::PANEL;
use crate::strip::tests::Seen;

impl Menu {
    /// The middle of an entry in a picture of this size.
    pub fn middle(&self, entry: Entry, size: [i32; 2]) -> [i32; 2] {
        let i = self.entries.iter().position(|e| *e == entry);
        self.area(Target::Entry(i.expect("it is on this page")), size)
    }

    /// The middle of what makes a volume quieter or louder.
    pub fn volume(&self, setting: Setting, louder: bool, size: [i32; 2]) -> [i32; 2] {
        let i = self.entries.iter().position(|e| *e == Entry::Set(setting));
        let target = if louder { Target::More } else { Target::Less };
        self.area(target(i.expect("it is on this page")), size)
    }

    /// Left border, upper border, width and height of the page.
    pub fn page_area(&self, size: [i32; 2]) -> [i32; 4] {
        self.place(size).area
    }

    fn area(&self, target: Target, size: [i32; 2]) -> [i32; 2] {
        let targets = self.place(size).targets(&self.entries);
        let found = targets.iter().find(|(t, _)| *t == target);
        let [x, y, w, h] = found.expect("it is shown").1;
        // The right end of a row of a volume is its key.
        let x = if matches!(target, Target::Entry(_)) {
            x + 60
        } else {
            x + w / 2
        };
        [x, y + h / 2]
    }
}

/// The picture of a window, in art pixels.
fn picture_of(window: [u32; 2]) -> [i32; 2] {
    let (size, _) = Camera::new([1024, 512]).fit(window);
    size.map(|v| v as i32)
}

fn shown<'a>(settings: &'a Settings, message: Option<(Sign, &'a str)>) -> Shown<'a> {
    Shown {
        no_device: false,
        level: "Practice level",
        open: "sandbox",
        settings,
        colours: "moonlight",
        message,
    }
}

fn draw(menu: &Menu, library: &Library, size: [i32; 2], shown: &Shown) -> Image {
    let mut picture = Image::new(size[0] as usize, size[1] as usize);
    menu.draw(&mut picture, library, shown);
    picture
}

/// Every page, at the start and during a level.
fn pages() -> Vec<Menu> {
    let mut pages = vec![];
    for at_start in [true, false] {
        for page in [Page::First, Page::Levels, Page::Options] {
            let mut menu = Menu::new(at_start);
            menu.open(page);
            pages.push(menu);
        }
    }
    pages
}

/// As long as any page of the plan, with a name of its own for each entry.
fn ten_entries() -> Menu {
    let mut menu = Menu::new(false);
    menu.entries = Setting::ALL.map(Entry::Set).to_vec();
    menu.entries
        .extend([Entry::Levels, Entry::Controls, Entry::Quit, Entry::Back]);
    menu
}

/// Reads what a piece of text looks like in the picture.
fn read(picture: &Image, library: &Library, text: &Text) -> String {
    let length = text.text.chars().count();
    if !text.large {
        return Seen(picture, library).line("hud.typeface", text.at, length);
    }
    let [w, h] = [length * CELL as usize, LINE as usize];
    let large = picture.crop(text.at[0], text.at[1], 2 * w, 2 * h);
    let mut small = Image::new(w, h);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            small.set(x, y, large.get(2 * x, 2 * y));
        }
    }
    assert!(small.enlarged(2) == large, "each pixel is doubled");
    Seen(&small, library).line("hud.typeface", [0, 0], length)
}

/// "Three sizes", and the narrowest picture: every text can be read, and nothing overlaps or
/// leaves the page.
#[test]
fn pages_are_complete_at_every_size() {
    let library = library(None);
    let longest = "Not opened, session not saved: read-only filesystem or storage medium.";
    for window in [[1280, 400], [1920, 1080], [3440, 1440], [1280, 4320]] {
        let size = picture_of(window);
        for menu in pages().iter().chain([&ten_entries()]) {
            for (volume, message) in [(10, None), (0, Some((Sign::Refused, longest)))] {
                let settings = Settings {
                    music: volume,
                    less_motion: true,
                    ..Settings::default()
                };
                let shown = shown(&settings, message);
                let picture = draw(menu, &library, size, &shown);
                let place = menu.place(size);
                assert_eq!(place.end, menu.entries.len(), "{window:?}");
                let [x, y, w, h] = place.area;
                assert!(x >= 0 && y >= 0 && x + w <= size[0] && y + h <= size[1]);
                assert!(place.heading > 0);

                let mut areas = vec![];
                for text in menu.texts(size, &shown) {
                    assert_eq!(read(&picture, &library, &text).trim(), text.text.trim());
                    let scale = if text.large { 2 } else { 1 };
                    let wide = text.text.chars().count() as i32 * CELL * scale;
                    areas.push([text.at[0], text.at[1], wide, LINE * scale]);
                }
                for (i, entry) in place.rows(&menu.entries) {
                    if entry.is_volume() {
                        areas.push(place.bar(i));
                    }
                }
                if message.is_some() {
                    areas.push([x + 7, place.footer(), 12, 12]);
                }
                for (i, [left, top, wide, high]) in areas.iter().enumerate() {
                    let inside = *left > x && left + wide < x + w && *top > y && top + high < y + h;
                    assert!(inside, "{window:?}: {i}");
                    for [l, t, a, b] in &areas[..i] {
                        let apart = left >= &(l + a)
                            || l >= &(left + wide)
                            || top >= &(t + b)
                            || t >= &(top + high);
                        assert!(apart, "{window:?}: {i}");
                    }
                }
            }
        }
    }
}

/// "In grey": the lettering and the frame of the chosen entry differ from what lies below them by
/// their light alone. The marker stands at the chosen entry only, and each value has a word or
/// digits of its own.
#[test]
fn pages_can_be_read_in_grey() {
    let library = library(None);
    let size = picture_of([1920, 1080]);
    for colourway in 0..library.colourways() {
        let colours = library.colours(colourway, 0, 0.0);
        let light = |n: u8| palette::luminance(colours[usize::from(n)]) + 0.05;
        for below in [PANEL, DARK] {
            assert!(light(TEXT) / light(below) >= 4.5, "{below}");
        }
        assert!(light(ACCENT) / light(PANEL) >= 3.0);
    }
    let mut menu = Menu::new(false);
    menu.open(Page::Options);
    let texts = |menu: &Menu, settings: &Settings| {
        let texts = menu.texts(size, &shown(settings, None));
        texts.into_iter().map(|t| t.text).collect::<Vec<_>>()
    };
    let on = Settings::default();
    let off = Settings {
        sound: false,
        music: 3,
        effects: 0,
        full_screen: false,
        cycling: false,
        ..Settings::default()
    };
    let has = |texts: &[String], text: &str| texts.iter().filter(|t| t.trim() == text).count();
    let (on, off) = (texts(&menu, &on), texts(&menu, &off));
    assert_eq!([has(&on, "On"), has(&on, "Off"), has(&on, "10")], [2, 0, 2]);
    assert_eq!([has(&off, "On"), has(&off, "Off")], [0, 2]);
    assert_eq!([has(&off, "3"), has(&off, "0")], [1, 1]);
    assert_eq!([has(&on, "Full screen"), has(&off, "Window")], [1, 1]);
    for chosen in 0..menu.entries.len() {
        menu.chosen = chosen;
        let texts = menu.texts(size, &shown(&Settings::default(), None));
        let marks: Vec<_> = texts.iter().filter(|t| t.text == ">").collect();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].at[1], menu.place(size).row(chosen) + IN_ROW);
    }
}

/// The system's wish for less motion stands on the options page, but not beside a message.
#[test]
fn a_page_tells_one_thing_at_a_time() {
    let settings = Settings {
        less_motion: true,
        ..Settings::default()
    };
    let mut menu = Menu::new(true);
    let words = |menu: &Menu, message| menu.words(&shown(&settings, message));
    let failed = "Setting not saved: no folder for settings is known.";
    let system = "The system asks for less motion: moving colours start off.";
    assert_ne!(words(&menu, None), system);
    menu.open(Page::Options);
    assert_eq!(words(&menu, Some((Sign::Refused, failed))), failed);
    assert_eq!(words(&menu, None), system);
}

/// "Very low window": every entry can be chosen and is complete, by keys and by clicks.
#[test]
fn a_low_picture_moves_the_list() {
    for window in [[3440, 400], [4100, 400]] {
        let size = picture_of(window);
        assert!(size[1] <= 200);
        let complete = |menu: &Menu| {
            let place = menu.place(size);
            let [_, y, _, h] = place.area;
            assert!(y >= 0 && y + h <= size[1], "{window:?}");
            let shown = place.first..place.end;
            assert!(shown.contains(&menu.chosen), "{window:?}");
            assert!(shown.len() < menu.entries.len());
        };
        let mut menu = ten_entries();
        for way in [1, -1] {
            for _ in 0..12 {
                let before = menu.chosen;
                menu.step(way, size);
                let expected = (before as i32 + way).rem_euclid(10);
                assert_eq!(menu.chosen as i32, expected);
                complete(&menu);
            }
        }
        let mut menu = ten_entries();
        let mut reached = [false; 10];
        for further in [Target::Below, Target::Above] {
            loop {
                let place = menu.place(size);
                for (i, entry) in place.rows(&menu.entries.clone()) {
                    let top = menu.top;
                    menu.hover(menu.middle(entry, size), size);
                    assert_eq!((menu.chosen, menu.top), (i, top), "the list stays");
                    reached[i] = true;
                }
                complete(&menu);
                let targets = menu.place(size).targets(&menu.entries);
                if !targets.iter().any(|(target, _)| *target == further) {
                    break;
                }
                assert_eq!(menu.click(menu.area(further, size), size), None);
                complete(&menu);
            }
            assert_eq!(reached, [true; 10]);
            reached = [false; 10];
        }
    }
}

/// "Up and Down go round", and what Enter, Left and Right do to each entry.
#[test]
fn keys_use_the_entries() {
    let size = picture_of([1920, 1080]);
    let mut menu = Menu::new(true);
    assert_eq!(menu.chosen(), Entry::Play);
    menu.step(-1, size);
    assert_eq!(menu.chosen(), Entry::Quit);
    menu.step(1, size);
    assert_eq!(menu.enter(), Some(Wish::Use(Entry::Play)));
    assert_eq!(menu.change(1), None);
    menu.step(1, size);
    menu.step(1, size);
    assert_eq!((menu.enter(), menu.page()), (None, Page::Options));
    for setting in Setting::ALL {
        assert_eq!(menu.chosen(), Entry::Set(setting));
        for way in [1, -1] {
            assert_eq!(menu.change(way), Some(Wish::Change(setting, way)));
        }
        let volume = [Setting::Music, Setting::Effects].contains(&setting);
        let expected = (!volume).then_some(Wish::Change(setting, 1));
        assert_eq!(menu.enter(), expected);
        menu.step(1, size);
    }
    assert_eq!((menu.enter(), menu.page()), (None, Page::First));
    assert_eq!(menu.chosen(), Entry::Options);
    assert!(!menu.back());
}

/// A volume has a target for each direction, large enough at a zoom of 1. A click beside the
/// entries does nothing.
#[test]
fn clicks_use_the_entries() {
    let size = picture_of([1280, 400]);
    let mut menu = Menu::new(false);
    menu.open(Page::Options);
    for (_, [_, _, w, h]) in menu.place(size).targets(&menu.entries) {
        assert!(w >= 24 && h >= 24);
    }
    for setting in [Setting::Music, Setting::Effects] {
        for (louder, way) in [(false, -1), (true, 1)] {
            let at = menu.volume(setting, louder, size);
            assert_eq!(menu.click(at, size), Some(Wish::Change(setting, way)));
            assert_eq!(menu.chosen(), Entry::Set(setting));
        }
        assert_eq!(
            menu.click(menu.middle(Entry::Set(setting), size), size),
            None
        );
    }
    let [x, y, w, h] = menu.place(size).area;
    for at in [
        [0, 0],
        [x + w / 2, y + 3],
        [x + w / 2, y + h - 3],
        [x - 1, y + h / 2],
    ] {
        assert_eq!(menu.click(at, size), None);
        assert_eq!(menu.chosen(), Entry::Set(Setting::Effects));
    }
    assert_eq!(menu.click(menu.middle(Entry::Back, size), size), None);
    assert_eq!(menu.page(), Page::First);
}

/// "Calm pages": time changes no colour that a page uses.
#[test]
fn pages_use_colours_that_stand_still() {
    let library = library(None);
    let size = picture_of([1920, 1080]);
    let settings = Settings::default();
    for menu in pages() {
        let message = Some((Sign::Refused, "There is no saved replay."));
        let picture = draw(&menu, &library, size, &shown(&settings, message));
        let [x, y, w, h] = menu.place(size).area;
        let page = picture.crop(x, y, w as usize, h as usize).px;
        for colourway in 0..library.colourways() {
            let first = library.colours(colourway, 0, 0.0);
            for step in 1..200 {
                let now = library.colours(colourway, step * 50_000_000, 1.0);
                let still = |n: &u8| *n != 0 && now[usize::from(*n)] == first[usize::from(*n)];
                assert!(page.iter().all(still));
            }
        }
    }
}
