//! Reads and writes index images as PNG files.

pub use draw::Image;
use palette::Colour;
use std::{
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
};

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
