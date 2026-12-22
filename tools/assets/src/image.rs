//! Index images: one byte for each pixel, which is a palette number.

use palette::Colour;
use std::{
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Image {
    pub fn new(w: usize, h: usize) -> Image {
        Image {
            w,
            h,
            px: vec![0; w * h],
        }
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        match (usize::try_from(x), usize::try_from(y)) {
            (Ok(x), Ok(y)) if x < self.w && y < self.h => self.px[y * self.w + x],
            _ => 0,
        }
    }

    pub fn set(&mut self, x: i32, y: i32, n: u8) {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
            && x < self.w
            && y < self.h
        {
            self.px[y * self.w + x] = n;
        }
    }

    /// The pixel at a level position of an image that repeats in both directions.
    pub fn tile(&self, x: i32, y: i32) -> u8 {
        let x = x.rem_euclid(self.w as i32) as usize;
        let y = y.rem_euclid(self.h as i32) as usize;
        self.px[y * self.w + x]
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, n: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, n);
            }
        }
    }

    /// Draws `from` with its left top corner at `x`, `y`. Number 0 is not drawn.
    pub fn draw(&mut self, from: &Image, x: i32, y: i32) {
        for j in 0..from.h as i32 {
            for i in 0..from.w as i32 {
                let n = from.get(i, j);
                if n != 0 {
                    self.set(x + i, y + j, n);
                }
            }
        }
    }

    pub fn crop(&self, x: i32, y: i32, w: usize, h: usize) -> Image {
        let mut out = Image::new(w, h);
        for j in 0..h as i32 {
            for i in 0..w as i32 {
                out.set(i, j, self.get(x + i, y + j));
            }
        }
        out
    }

    pub fn mirrored(&self) -> Image {
        let mut out = self.clone();
        for row in out.px.chunks_mut(self.w.max(1)) {
            row.reverse();
        }
        out
    }

    pub fn enlarged(&self, z: usize) -> Image {
        let mut out = Image::new(self.w * z, self.h * z);
        for y in 0..out.h {
            for x in 0..out.w {
                out.px[y * out.w + x] = self.px[(y / z) * self.w + x / z];
            }
        }
        out
    }

    /// Smallest rectangle that holds every drawn pixel: x, y, width, height.
    pub fn bounds(&self) -> Option<(usize, usize, usize, usize)> {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, 0, 0);
        for (i, _) in self.px.iter().enumerate().filter(|(_, n)| **n != 0) {
            let (x, y) = (i % self.w, i / self.w);
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
        }
        (x1 > x0).then(|| (x0, y0, x1 - x0, y1 - y0))
    }
}

/// An indexed PNG with its palette, exactly as stored.
pub struct Indexed {
    pub image: Image,
    pub palette: Vec<Colour>,
    /// Alpha of the first entries. Missing ones are opaque.
    pub alpha: Vec<u8>,
}

fn open(path: &Path) -> Result<png::Reader<BufReader<File>>, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::IDENTITY);
    decoder
        .read_info()
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn pixels(
    path: &Path,
    reader: &mut png::Reader<BufReader<File>>,
) -> Result<(Image, usize), String> {
    let fail = |e: String| format!("{}: {e}", path.display());
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| fail("too large".into()))?;
    let mut raw = vec![0; size];
    let info = reader
        .next_frame(&mut raw)
        .map_err(|e| fail(e.to_string()))?;
    let (w, h) = (info.width as usize, info.height as usize);
    let bits = info.bit_depth as usize;
    let mut image = Image::new(w, h);
    for y in 0..h {
        let row = &raw[y * info.line_size..];
        for x in 0..w {
            let at = x * bits;
            image.px[y * w + x] = match bits {
                8 => row[x],
                // Fewer bits: the leftmost pixel is in the highest bits.
                1 | 2 | 4 => row[at / 8] >> (8 - bits - at % 8) & ((1 << bits) - 1),
                _ => return Err(fail(format!("{bits} bits per pixel are not supported"))),
            };
        }
    }
    Ok((image, bits))
}

fn plain(path: &Path, info: &png::Info) -> Result<(), String> {
    let fail = |e: &str| Err(format!("{}: {e}", path.display()));
    if info.icc_profile.is_some() || info.coding_independent_code_points.is_some() {
        return fail("contains a colour profile");
    }
    if info.animation_control.is_some() {
        return fail("contains an animation");
    }
    Ok(())
}

/// Reads a source. Refuses anything that does not store palette numbers.
pub fn read_indexed(path: &Path) -> Result<Indexed, String> {
    let mut reader = open(path)?;
    let info = reader.info();
    if info.color_type != png::ColorType::Indexed {
        return Err(format!(
            "{}: stores colours, not palette numbers (colour type 3 is required)",
            path.display()
        ));
    }
    plain(path, info)?;
    let palette = info
        .palette
        .as_deref()
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .to_vec();
    let alpha = info.trns.as_deref().unwrap_or_default().to_vec();
    let (image, _) = pixels(path, &mut reader)?;
    Ok(Indexed {
        image,
        palette,
        alpha,
    })
}

/// Reads a greyscale image of 8 bits. Its values are amounts, not palette numbers.
pub fn read_amounts(path: &Path) -> Result<Image, String> {
    let mut reader = open(path)?;
    if reader.info().color_type != png::ColorType::Grayscale {
        return Err(format!("{}: is not greyscale", path.display()));
    }
    plain(path, reader.info())?;
    match pixels(path, &mut reader)? {
        (image, 8) => Ok(image),
        _ => Err(format!("{}: must have 8 bits per pixel", path.display())),
    }
}

/// Writes an image. With a palette it is indexed and number 0 is transparent.
/// Without one it is greyscale.
pub fn write(path: &Path, image: &Image, palette: Option<&[Colour]>) -> Result<(), String> {
    let fail = |e: String| format!("{}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| fail(e.to_string()))?;
    }
    let file = File::create(path).map_err(|e| fail(e.to_string()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), image.w as u32, image.h as u32);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    match palette {
        Some(colours) => {
            encoder.set_color(png::ColorType::Indexed);
            encoder.set_palette(colours.concat());
            encoder.set_trns(vec![0]);
        }
        None => encoder.set_color(png::ColorType::Grayscale),
    }
    // Neighbouring palette numbers are not related, so row filters only cost time.
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().map_err(|e| fail(e.to_string()))?;
    writer
        .write_image_data(&image.px)
        .map_err(|e| fail(e.to_string()))?;
    writer.finish().map_err(|e| fail(e.to_string()))
}

/// Writes a picture in colour, for looking at. Every number becomes its colour.
pub fn write_colours(path: &Path, image: &Image, colours: &[Colour]) -> Result<(), String> {
    let fail = |e: String| format!("{}: {e}", path.display());
    let file = File::create(path).map_err(|e| fail(e.to_string()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), image.w as u32, image.h as u32);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(colours.concat());
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().map_err(|e| fail(e.to_string()))?;
    writer
        .write_image_data(&image.px)
        .map_err(|e| fail(e.to_string()))?;
    writer.finish().map_err(|e| fail(e.to_string()))
}
