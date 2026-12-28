//! What a person with a TrimUI Smart Pro sees while a test runs.
//!
//! - `screen picture <page> <png>` turns a page of text into a picture for NextUI's `show2.elf`.
//! - `screen page <page> <line> <percent>` puts a page straight on the framebuffer.
//! - `screen line <line> <percent>` changes the line below the page, and the bar.
//! - `screen wait <line> <seconds>` keeps the page until a button is pressed, or for that time.
//!
//! `common.sh` starts `show2.elf`, which draws all the time. So that it does not disturb a
//! measurement, `line` freezes it again after each change, and the measuring programs call `line`
//! only between two measured things. Without `show2.elf`, the page goes to the framebuffer.
//!
//! `common.sh` states in the environment: `SCREEN_SHOW2`, the process of `show2.elf`;
//! `SCREEN_PAGE`, the page; `SCREEN_PART`, the text before each line; `SCREEN_FROM` and
//! `SCREEN_TO`, the part of the bar that is for this part; `SCREEN_BEGAN`, the system's uptime at
//! the start; `SCREEN_MINUTES`, the expected time. `SCREEN_ROOT` names another folder for `/dev`,
//! `/sys` and `/tmp`, for a trial on a computer.
//!
//! It needs only the standard library: `rustc` alone builds it. `tools/stress` also builds and
//! tests it.

use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Colour = [u8; 3];

/// Time for `show2.elf` to read the text and draw it several times.
const DRAWING: Duration = Duration::from_millis(100);
/// How long `show2.elf` may take to listen again after it was frozen.
const LISTENING: Duration = Duration::from_millis(300);
/// Linux's number for "do not wait", on both processors that this is built for.
const O_NONBLOCK: i32 = 0o4000;
/// Grey letters from space to tilde, side by side, after a short header. Drawn from Liberation Mono.
const LETTERS: &[u8] = include_bytes!("letters.pgm");
/// Width and height of a letter in that picture. Titles have this size, other text half of it.
const LETTER: [usize; 2] = [28, 60];
const KINDS: usize = 95;
/// Size of a page's picture.
const PAGE: [usize; 2] = [1000, 400];

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let root = root();
    match words[..] {
        ["picture", page, png] => Ok(fs::write(png, draw(&fs::read_to_string(page)?).png())?),
        ["page", page, line, percent] => frame(&root, page, line, percent.parse()?),
        ["line", line, percent] => {
            let percent = overall(
                percent.parse()?,
                variable("SCREEN_FROM").parse().unwrap_or(0),
                variable("SCREEN_TO").parse().unwrap_or(100),
            );
            show(&root, &with_time(line), percent)
        }
        ["wait", line, seconds] => wait(&root, line, seconds.parse()?),
        _ => Err("usage: screen picture <page> <png> | page <page> <line> <percent> | line <line> <percent> | wait <line> <seconds>".into()),
    }
}

fn root() -> PathBuf {
    // The slash makes the paths begin at "/" when no folder is named.
    PathBuf::from(variable("SCREEN_ROOT") + "/")
}

fn variable(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

fn overall(percent: usize, from: usize, to: usize) -> usize {
    from + percent.min(100) * to.saturating_sub(from) / 100
}

/// The part before the line, and the time behind it.
fn with_time(line: &str) -> String {
    let uptime = fs::read_to_string("/proc/uptime").unwrap_or_default();
    let seconds = |text: &str| text.split('.').next()?.trim().parse::<u64>().ok();
    let time = seconds(&uptime).zip(seconds(&variable("SCREEN_BEGAN")));
    let time = time.map_or(String::new(), |(now, began)| {
        let passed = now.saturating_sub(began);
        let expected = variable("SCREEN_MINUTES");
        format!(
            " Time {}:{:02} of about {expected} minutes",
            passed / 60,
            passed % 60
        )
    });
    format!("{} {line}{time}", variable("SCREEN_PART"))
        .trim()
        .into()
}

/// Shows the line with `show2.elf`, or else with the framebuffer.
fn show(root: &Path, line: &str, percent: usize) -> Result<()> {
    let pid = variable("SCREEN_SHOW2");
    // Without a number, `kill` could reach something else.
    if pid.parse::<u32>().is_ok_and(|pid| pid > 1) {
        match tell(root, &pid, line, percent) {
            Ok(()) => return Ok(()),
            Err(reason) => eprintln!("screen: show2.elf does not answer: {reason}"),
        }
    }
    frame(root, &variable("SCREEN_PAGE"), line, percent)
        .map_err(|reason| format!("NOTHING CAN BE SHOWN. The framebuffer: {reason}").into())
}

/// Wakes `show2.elf`, gives it the line, and freezes it again when it has drawn it.
fn tell(root: &Path, pid: &str, line: &str, percent: usize) -> Result<()> {
    signal(pid, "CONT")?;
    let mut options = OpenOptions::new();
    options.write(true).custom_flags(O_NONBLOCK);
    let start = Instant::now();
    let mut pipe = loop {
        match options.open(root.join("tmp/show2.fifo")) {
            Ok(pipe) => break pipe,
            Err(reason) if start.elapsed() > LISTENING => return Err(reason.into()),
            Err(_) => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    pipe.write_all(format!("TEXT:{line}\nPROGRESS:{percent}\n").as_bytes())?;
    drop(pipe);
    std::thread::sleep(DRAWING);
    signal(pid, "STOP")
}

fn signal(pid: &str, name: &str) -> Result<()> {
    // The shell has `kill` built in, so nothing else is needed.
    let kill = ["-c", "kill -\"$1\" \"$2\" 2>/dev/null", "sh", name, pid];
    let done = Command::new("sh").args(kill).status()?.success();
    done.then_some(()).ok_or_else(|| "it has ended".into())
}

/// Keeps the page until a button is pressed, or for some seconds with a countdown.
fn wait(root: &Path, line: &str, seconds: u64) -> Result<()> {
    let mut buttons: Vec<File> = fs::read_dir(root.join("dev/input"))
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            entry
                .file_name()
                .to_str()?
                .starts_with("event")
                .then_some(())?;
            let mut options = OpenOptions::new();
            options
                .read(true)
                .custom_flags(O_NONBLOCK)
                .open(entry.path())
                .ok()
        })
        .collect();
    eprintln!("screen: {} devices for buttons can be read", buttons.len());
    let press = if buttons.is_empty() {
        ""
    } else {
        "Press any button, or wait: "
    };
    let (start, mut shown) = (Instant::now(), u64::MAX);
    loop {
        let left = seconds.saturating_sub(start.elapsed().as_secs());
        if left == 0 {
            eprintln!("screen: nobody pressed a button in {seconds} s");
            return Ok(());
        }
        // In steps, so that something changes every 5 seconds.
        if left.div_ceil(5) != shown {
            shown = left.div_ceil(5);
            let line = format!("{line} {press}the menu returns in {} s.", shown * 5);
            if let Err(reason) = show(root, &line, 100) {
                // Then the menu says more than a blank screen.
                eprintln!("screen: {reason}");
                return Ok(());
            }
        }
        let mut events = [0; 24 * 64];
        for button in &mut buttons {
            let count = button.read(&mut events).unwrap_or(0);
            if pressed(&events[..count]) {
                eprintln!("screen: a button was pressed");
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// An event is a time of 16 bytes, then its type, code and value. Type 1 is a key, and value 1 says
/// that it went down.
fn pressed(events: &[u8]) -> bool {
    let (events, _) = events.as_chunks::<24>();
    events
        .iter()
        .any(|e| e[16..18] == [1, 0] && e[20..24] == [1, 0, 0, 0])
}

// ── Pictures ────────────────────────────────────────────────────────────

struct Picture {
    size: [usize; 2],
    pixels: Vec<Colour>,
}

impl Picture {
    fn new(size: [usize; 2]) -> Self {
        Self {
            size,
            pixels: vec![[0; 3]; size[0] * size[1]],
        }
    }

    /// Nothing happens outside the picture.
    fn set(&mut self, x: usize, y: usize, colour: Colour) {
        if x < self.size[0] && y < self.size[1] {
            self.pixels[y * self.size[0] + x] = colour;
        }
    }

    fn fill(&mut self, [x, y, w, h]: [usize; 4], colour: Colour) {
        for y in y..y + h {
            for x in x..x + w {
                self.set(x, y, colour);
            }
        }
    }

    /// Text in the middle of a row. `small` is 2 for half the size of the letters, or 1.
    fn text(&mut self, text: &str, top: usize, small: usize, colour: Colour) {
        let sheet = &LETTERS[LETTERS.len() - KINDS * LETTER[0] * LETTER[1]..];
        let [w, h] = LETTER.map(|side| side / small);
        let left = self.size[0].saturating_sub(text.chars().count() * w) / 2;
        for (n, letter) in text.chars().enumerate() {
            let kind = if (' '..='~').contains(&letter) {
                letter as usize - 32
            } else {
                31
            };
            for y in 0..h {
                for x in 0..w {
                    let mut sum = 0;
                    for (dx, dy) in (0..small * small).map(|i| (i % small, i / small)) {
                        let column = kind * LETTER[0] + x * small + dx;
                        sum += usize::from(sheet[(y * small + dy) * KINDS * LETTER[0] + column]);
                    }
                    let light = sum / (small * small);
                    if light > 0 {
                        let pixel = colour.map(|c| (usize::from(c) * light / 255) as u8);
                        self.set(left + n * w + x, top + y, pixel);
                    }
                }
            }
        }
    }

    /// Without compression, because it is only for a moment and in memory.
    fn png(&self) -> Vec<u8> {
        let [w, h] = self.size;
        let mut raw = Vec::with_capacity((w * 3 + 1) * h);
        for row in self.pixels.chunks_exact(w) {
            raw.push(0);
            raw.extend(row.as_flattened());
        }
        let mut data = vec![0x78, 0x01];
        let blocks = raw.chunks(65535);
        let last = blocks.len() - 1;
        for (i, block) in blocks.enumerate() {
            let length = block.len() as u16;
            data.push(u8::from(i == last));
            data.extend(length.to_le_bytes());
            data.extend((!length).to_le_bytes());
            data.extend(block);
        }
        let (mut a, mut b) = (1_u32, 0_u32);
        for byte in &raw {
            a = (a + u32::from(*byte)) % 65521;
            b = (b + a) % 65521;
        }
        data.extend((b << 16 | a).to_be_bytes());

        let mut head = vec![];
        head.extend((w as u32).to_be_bytes());
        head.extend((h as u32).to_be_bytes());
        head.extend([8, 2, 0, 0, 0]);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        for (name, body) in [(b"IHDR", head), (b"IDAT", data), (b"IEND", vec![])] {
            png.extend((body.len() as u32).to_be_bytes());
            let start = png.len();
            png.extend(name);
            png.extend(body);
            let mut sum = u32::MAX;
            for byte in &png[start..] {
                sum ^= u32::from(*byte);
                for _ in 0..8 {
                    sum = if sum & 1 == 1 {
                        sum >> 1 ^ 0xEDB8_8320
                    } else {
                        sum >> 1
                    };
                }
            }
            png.extend((!sum).to_be_bytes());
        }
        png
    }
}

/// The first line of a page is its colour, the second its title.
fn draw(page: &str) -> Picture {
    let mut lines = page.lines();
    let colour = match lines.next() {
        Some("green") => [120, 230, 120],
        Some("red") => [255, 120, 100],
        _ => [120, 200, 255],
    };
    let mut picture = Picture::new(PAGE);
    let [w, h] = PAGE;
    picture.fill([0, 0, w, h], colour);
    picture.fill([4, 4, w - 8, h - 8], [0; 3]);
    picture.text(lines.next().unwrap_or_default(), 34, 1, colour);
    for (i, line) in lines.enumerate() {
        picture.text(line, 122 + i * 50, 2, [255; 3]);
    }
    picture
}

/// The whole screen as `show2.elf` composes it: the picture in the middle, the line and the bar.
fn compose(size: [usize; 2], page: &str, line: &str, percent: usize) -> Picture {
    let (mut screen, page) = (Picture::new(size), draw(page));
    let [left, top] = [0, 1].map(|i| size[i].saturating_sub(PAGE[i]) / 2);
    for (i, colour) in page.pixels.iter().enumerate() {
        screen.set(left + i % PAGE[0], top + i / PAGE[0], *colour);
    }
    let [w, h] = size;
    screen.text(line, h * 80 / 100, 2, [255; 3]);
    let bar = w * 3 / 5;
    screen.fill([(w - bar) / 2, h * 90 / 100, bar, 12], [60; 3]);
    screen.fill(
        [
            (w - bar) / 2,
            h * 90 / 100,
            bar * percent.min(100) / 100,
            12,
        ],
        [255; 3],
    );
    screen
}

/// Writes the page into every picture that the framebuffer holds, because only the driver knows
/// which one is on the screen.
fn frame(root: &Path, page: &str, line: &str, percent: usize) -> Result<()> {
    let read = |name: &str| {
        let text = fs::read_to_string(root.join("sys/class/graphics/fb0").join(name));
        text.map(|text| text.trim().to_owned())
            .map_err(|e| format!("{name}: {e}"))
    };
    let virtual_size = read("virtual_size")?;
    let (w, all) = virtual_size.split_once(',').ok_or("it states no size")?;
    let (w, all): (usize, usize) = (w.parse()?, all.parse()?);
    if read("bits_per_pixel")? != "32" {
        return Err("it does not have 32 bits for a pixel".into());
    }
    let stride = read("stride")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(w * 4);
    // Such as `U:1280x720p-60`. Otherwise the shape of the Smart Pro's screen.
    let h = read("modes").ok().and_then(|modes| {
        let after = modes.lines().next()?.split_once('x')?.1.to_owned();
        after
            .split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    });
    let h = h.unwrap_or(w * 9 / 16).min(all);
    if w == 0 || h == 0 || !(w * 4..=65536).contains(&stride) || all > 16384 {
        return Err(format!("its size cannot be used: {virtual_size}, {stride}").into());
    }
    let page = fs::read_to_string(page).map_err(|e| format!("the page {page}: {e}"))?;
    let mut bytes = Vec::with_capacity(stride * h);
    for (i, row) in compose([w, h], &page, line, percent)
        .pixels
        .chunks_exact(w)
        .enumerate()
    {
        bytes.extend(row.iter().flat_map(|[r, g, b]| [*b, *g, *r, 255]));
        bytes.resize(stride * (i + 1), 0);
    }
    let mut buffer = OpenOptions::new().write(true).open(root.join("dev/fb0"))?;
    for _ in 0..all / h {
        buffer.write_all(&bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: [&str; 6] = [
        include_str!("speed.txt"),
        include_str!("stress.txt"),
        include_str!("done.txt"),
        include_str!("error.txt"),
        include_str!("damaged.txt"),
        include_str!("card.txt"),
    ];

    #[test]
    fn pages_fit() {
        for page in PAGES {
            let lines: Vec<&str> = page.lines().collect();
            assert!(["blue", "green", "red"].contains(&lines[0]));
            assert!((3..=7).contains(&lines.len()), "{page}");
            assert!(lines[1].len() * LETTER[0] <= PAGE[0] - 20, "{}", lines[1]);
            for line in &lines[2..] {
                assert!(line.len() * LETTER[0] / 2 <= PAGE[0] - 20, "{line}");
            }
            assert!(page.bytes().all(|b| b == b'\n' || (32..127).contains(&b)));
        }
    }

    #[test]
    fn without_another_folder_the_paths_are_those_of_the_system() {
        for path in ["dev/fb0", "sys/class/graphics/fb0", "tmp/show2.fifo"] {
            assert_eq!(root().join(path), Path::new("/").join(path));
        }
    }

    #[test]
    fn a_decoder_reads_the_picture() {
        let picture = draw(PAGES[0]);
        let png = picture.png();
        let mut reader = png::Decoder::new(std::io::Cursor::new(&png))
            .read_info()
            .unwrap();
        let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut bytes).unwrap();
        assert_eq!(bytes, picture.pixels.as_flattened());
        assert!(picture.pixels.iter().filter(|p| **p == [255; 3]).count() > 1000);
    }

    #[test]
    fn framebuffer_gets_the_page_in_each_of_its_pictures() {
        let root = std::env::temp_dir().join(format!("tumblekin-screen-{}", std::process::id()));
        let about = root.join("sys/class/graphics/fb0");
        fs::create_dir_all(&about).unwrap();
        fs::create_dir_all(root.join("dev")).unwrap();
        fs::write(root.join("dev/fb0"), "").unwrap();
        fs::write(root.join("page.txt"), PAGES[0]).unwrap();
        let page = root.join("page.txt");
        let draw = || frame(&root, page.to_str().unwrap(), "Part 1 of 3", 50);
        assert!(draw().is_err(), "it has no size yet");
        for (name, text) in [
            ("virtual_size", "1280,1440\n"),
            ("bits_per_pixel", "32\n"),
            // Four pixels more than a row.
            ("stride", "5136\n"),
            ("modes", "U:1280x720p-0\n"),
        ] {
            fs::write(about.join(name), text).unwrap();
        }
        draw().unwrap();
        let bytes = fs::read(root.join("dev/fb0")).unwrap();
        let (first, second) = bytes.split_at(5136 * 720);
        assert!(first == second && first.iter().any(|b| *b > 100));
        fs::write(about.join("virtual_size"), "0,0").unwrap();
        assert!(draw().is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn only_a_key_that_goes_down_is_a_press() {
        let event = |kind: u8, value: u8| {
            let mut event = [0; 24];
            (event[16], event[18], event[20]) = (kind, 48, value);
            event
        };
        // A key that comes up, a stick, and the end of a group of events.
        let others = [event(1, 0), event(1, 2), event(3, 1), event(0, 1)];
        assert!(!pressed(others.as_flattened()));
        assert!(pressed([others[0], event(1, 1)].as_flattened()));
        assert!(!pressed(&[1; 23]));
    }

    #[test]
    fn a_part_has_its_share_of_the_bar() {
        assert_eq!(
            [0, 50, 100, 400].map(|p| overall(p, 20, 50)),
            [20, 35, 50, 50]
        );
    }
}
