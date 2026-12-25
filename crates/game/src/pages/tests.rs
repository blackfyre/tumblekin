//! "Pages without the packed files" of `game-status`. The packed library only reads the pages here.

use super::*;
use crate::play::tests::library;
use crate::strip::PANEL;
use crate::strip::tests::Seen;

const LOAD: Page = Page::Loading {
    step: Step::Level,
    seconds: 40,
};
const DAMAGED: Page =
    Page::Problem("assets/build/lantern-falls/atlas.json: No such file or directory (os error 2)");

fn draw(page: Page, size: [usize; 2]) -> Image {
    let mut picture = Image::new(size[0], size[1]);
    page.draw(&mut picture, None);
    picture
}

/// The program's letters are those of the packed typeface.
#[test]
fn letters_are_the_packed_ones() {
    let library = library(None);
    let font = library.sprite("hud.typeface");
    assert_eq!(font.cell(), CELL);
    for c in ' '..='~' {
        let packed = font.letter(c).expect("in the typeface");
        let own = lettered(&c.to_string());
        let same = own.px.iter().zip(&packed.px);
        assert!(same.into_iter().all(|(a, b)| (*a != 0) == (*b != 0)), "{c}");
    }
    assert!(lettered("é") == lettered("?"));
}

/// "Three sizes": all text can be read, inside the page and apart from everything else.
#[test]
fn pages_are_complete_at_every_size() {
    let library = library(None);
    let long = "assets/build/x: ".to_owned() + &"word ".repeat(400);
    for window in [
        [1280, 400],
        [1280, 720],
        [1920, 1080],
        [3440, 1440],
        [1280, 1024],
    ] {
        let (size, _) = fit(window);
        for page in [LOAD, DAMAGED, Page::Problem(&long)] {
            let picture = draw(page, size);
            let places = page.places(size.map(|v| v as i32));
            let [x, y, w, h] = places.area;
            assert!(x >= 0 && y >= 0, "{window:?}");
            assert!(
                x + w <= size[0] as i32 && y + h <= size[1] as i32,
                "{window:?}"
            );
            let mut areas = vec![];
            for line in &places.lines {
                let zoom = if line.large { 2 } else { 1 };
                let length = line.text.chars().count();
                let mut small = Image::new(length * 6, 10);
                for b in 0..10 {
                    for a in 0..length as i32 * 6 {
                        small.set(
                            a,
                            b,
                            picture.get(line.at[0] + a * zoom, line.at[1] + b * zoom),
                        );
                    }
                }
                let read = Seen(&small, &library).line("hud.typeface", [0, 0], length);
                assert_eq!(read, line.text.trim_end(), "{window:?}");
                areas.push([
                    line.at[0],
                    line.at[1],
                    width(&line.text) * zoom,
                    LINE * zoom,
                ]);
            }
            for (i, [left, top, wide, high]) in areas.iter().enumerate() {
                let inside = *left > x && left + wide < x + w && *top > y && top + high < y + h;
                assert!(inside, "{window:?}: {i}");
                for [l, t, a, b] in &areas[..i] {
                    let apart = *left >= l + a || *l >= left + wide || *top >= t + b;
                    assert!(apart || *t >= top + high, "{window:?}: {i}");
                }
            }
            let [_, _, w, h] = places.entry;
            assert!(w >= 24 && h >= 24);
        }
    }
}

/// Grey: light alone tells the text from what lies below it, and the entry has a frame.
#[test]
fn pages_can_be_read_in_grey() {
    let colours = colours();
    let light = |n: u8| palette::luminance(colours[usize::from(n)]) + 0.05;
    for below in [PANEL, DARK] {
        assert!(light(TEXT) / light(below) >= 4.5, "{below}");
    }
    for frame in [TEXT, ACCENT] {
        assert!(light(frame) / light(PANEL) >= 3.0);
    }
    let used = |page| {
        let mut used = draw(page, [860, 540]).px;
        used.sort_unstable();
        used.dedup();
        used
    };
    assert!(
        used(LOAD)
            .iter()
            .chain(&used(DAMAGED))
            .all(|n| { [DARK, PANEL, TEXT, ACCENT].contains(n) })
    );
}

#[test]
fn texts_are_those_of_the_design() {
    let texts = |page: Page| -> Vec<String> {
        let lines = page.places([1280, 720]).lines;
        lines.into_iter().map(|line| line.text).collect()
    };
    let seconds = |seconds| Page::Loading {
        step: Step::Sound,
        seconds,
    };
    assert_eq!(
        texts(seconds(0)),
        ["Loading the sound", "", "Quit (Ctrl+Q)"]
    );
    assert_eq!(texts(seconds(1))[1], "1 second");
    assert_eq!(texts(seconds(40))[1], "40 seconds");
    let problem = texts(DAMAGED).join(" ");
    for text in [
        CANNOT_START,
        REASON,
        WHAT_TO_DO,
        "Detail: assets/build/lantern-falls/",
        "Quit",
    ] {
        assert!(problem.contains(text), "{text}");
    }
    assert!(!problem.contains("cargo"));
}

#[test]
fn the_pointer_and_the_entry() {
    for page in [LOAD, DAMAGED] {
        let size = [860, 540];
        let [x, y, w, h] = page.places(size).entry;
        assert!(page.is_quit([x + w / 2, y + h / 2], size));
        for beside in [[x - 1, y], [x, y - 1], [x + w, y], [x, y + h]] {
            assert!(!page.is_quit(beside, size));
        }
        let plain = draw(page, [860, 540]);
        let mut pointed = Image::new(860, 540);
        page.draw(&mut pointed, Some([100, 90]));
        let changed = pointed
            .px
            .iter()
            .zip(&plain.px)
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed > 30);
        assert_eq!(pointed.get(101, 92), TEXT);
        // At the edge of the picture only a part of it is there.
        page.draw(&mut pointed, Some([859, 539]));
    }
}
