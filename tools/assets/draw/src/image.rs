//! Index images: one byte for each pixel, which is a palette number.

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

    /// The pixel of a strip that repeats only from left to right.
    pub fn get_across(&self, x: i32, y: i32) -> u8 {
        self.get(x.rem_euclid(self.w as i32), y)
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
        // The part of `from` that lies inside, along one side.
        let inside = |at: i32, len: usize, room: usize| {
            let first = at.min(0).unsigned_abs() as usize;
            let end = (room as i64 - i64::from(at)).clamp(0, len as i64) as usize;
            first..end.max(first)
        };
        let columns = inside(x, from.w, self.w);
        if columns.is_empty() {
            return;
        }
        for j in inside(y, from.h, self.h) {
            let left = (y + j as i32) as usize * self.w + (x + columns.start as i32) as usize;
            let row = &from.px[j * from.w..][columns.clone()];
            for (to, n) in self.px[left..].iter_mut().zip(row) {
                *to = if *n == 0 { *to } else { *n };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Drawing over every border gives what drawing pixel by pixel gives.
    #[test]
    fn draw_clips_at_every_border() {
        let mut from = Image::new(4, 3);
        for (i, n) in from.px.iter_mut().enumerate() {
            *n = (i % 5) as u8;
        }
        for x in -5..8 {
            for y in -4..7 {
                let (mut quick, mut plain) = (Image::new(6, 5), Image::new(6, 5));
                quick.px.fill(9);
                plain.px.fill(9);
                quick.draw(&from, x, y);
                for (i, n) in from.px.iter().enumerate().filter(|(_, n)| **n != 0) {
                    plain.set(x + (i % 4) as i32, y + (i / 4) as i32, *n);
                }
                assert_eq!(quick, plain, "at {x}, {y}");
            }
        }
    }
}
