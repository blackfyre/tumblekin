//! Which part of the level is in view. Everything is in art pixels, and y grows downwards.
//!
//! The simulation never reads the camera.

use crate::library::SCALE;
use crate::screen::MAX_ZOOM;
use sim::Vector;

/// Height of the tool strip below the view.
pub const STRIP: i32 = 48;
/// A pointer that rests this close to an edge of the view scrolls.
const EDGE: i32 = 8;
/// Seconds that the pointer has to rest there first, so that crossing the edge does nothing.
const REST: f64 = 0.2;
/// Art pixels for each second.
const SPEED: f64 = 720.0;
/// Height of the whole picture in art pixels that the zoom aims at.
const HEIGHT: u32 = 720;

pub struct Camera {
    /// The level's pixel in the left top corner of the view.
    pub at: [i32; 2],
    /// Width and height of the view.
    pub size: [i32; 2],
    level: [i32; 2],
    /// Parts of a pixel that the camera still has to move.
    rest: [f64; 2],
    /// Seconds that the pointer has been at an edge.
    waited: f64,
}

impl Camera {
    /// `level` is the size of the level in cells.
    pub fn new(level: [i32; 2]) -> Self {
        Self {
            at: [0, 0],
            size: [1, 1],
            level: level.map(|v| v * SCALE),
            rest: [0.0; 2],
            waited: 0.0,
        }
    }

    /// Fits the view to a window, given in screen pixels. Returns the size of the picture with
    /// the strip, and the screen pixels for each art pixel. The view is never larger than the
    /// level, so it never shows anything outside.
    pub fn fit(&mut self, window: [u32; 2]) -> ([usize; 2], u32) {
        let [w, h] = window.map(|v| v.max(1));
        let [level_w, level_h] = self.level.map(|v| v as u32);
        let least = w.div_ceil(level_w).max(h.div_ceil(level_h + STRIP as u32));
        let zoom = (h / HEIGHT).max(least).clamp(1, MAX_ZOOM);
        let size = [w, h].map(|v| v.div_ceil(zoom) as i32);
        self.size = [size[0], (size[1] - STRIP).max(1)];
        self.go(self.at);
        (size.map(|v| v as usize), zoom)
    }

    fn go(&mut self, to: [i32; 2]) {
        self.at = [0, 1].map(|i| to[i].min(self.level[i] - self.size[i]).max(0));
    }

    /// Scrolls for a frame of this length. `keys` is -1, 0 or 1 in each direction. `pointer` is
    /// the pointer's place in the picture, if it is there.
    pub fn scroll(&mut self, keys: [i32; 2], pointer: Option<[i32; 2]>, seconds: f64) {
        let inside = |p: &[i32; 2]| (0..2).all(|i| (0..self.size[i]).contains(&p[i]));
        let edge = pointer.filter(inside).map_or([0, 0], |p| {
            [0, 1].map(|i| i32::from(p[i] >= self.size[i] - EDGE) - i32::from(p[i] < EDGE))
        });
        self.waited = if edge == [0, 0] {
            0.0
        } else {
            self.waited + seconds
        };
        for i in 0..2 {
            let edge = if self.waited > REST { edge[i] } else { 0 };
            let way = (keys[i] + edge).signum();
            if way == 0 {
                self.rest[i] = 0.0;
            }
            self.rest[i] += f64::from(way) * SPEED * seconds.min(0.1);
        }
        let whole = self.rest.map(f64::trunc);
        self.rest = [0, 1].map(|i| self.rest[i] - whole[i]);
        self.go([0, 1].map(|i| self.at[i] + whole[i] as i32));
    }

    /// Moves just far enough that a place of the level keeps this distance from the edges.
    pub fn show(&mut self, place: [i32; 2], margin: i32) {
        self.go([0, 1].map(|i| {
            let margin = margin.min(self.size[i] / 2);
            let most = place[i] - margin;
            let least = place[i] + margin - self.size[i];
            self.at[i].clamp(least.min(most), most)
        }));
    }

    /// The level's pixel under a place in the picture, unless the strip is there.
    pub fn level_pixel(&self, place: [i32; 2]) -> Option<[i32; 2]> {
        let inside = (0..2).all(|i| (0..self.size[i]).contains(&place[i]));
        inside.then(|| [0, 1].map(|i| place[i] + self.at[i]))
    }

    /// The position in the level, in cells with y growing upwards.
    pub fn position(&self, pixel: [i32; 2]) -> Vector {
        let scale = SCALE as f32;
        let up = self.level[1] - pixel[1];
        Vector::new(pixel[0] as f32 / scale, up as f32 / scale)
    }

    /// The level's pixel at a position.
    pub fn pixel(&self, at: Vector) -> [i32; 2] {
        let scale = SCALE as f32;
        let down = self.level[1] as f32 - at.y * scale;
        [(at.x * scale).round() as i32, down.round() as i32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: [i32; 2] = [1024, 512];

    fn camera() -> Camera {
        let mut camera = Camera::new(LEVEL);
        assert_eq!(camera.fit([3440, 1440]), ([1720, 720], 2));
        assert_eq!(camera.size, [1720, 672]);
        camera
    }

    /// "Keyboard only" and "Edge of the level": all four corners, and no pixel further.
    #[test]
    fn keys_reach_every_corner() {
        let mut camera = camera();
        for (keys, corner) in [
            ([1, 0], [328, 0]),
            ([0, 1], [328, 352]),
            ([-1, 0], [0, 352]),
            ([0, -1], [0, 0]),
            ([1, 1], [328, 352]),
            ([-1, -1], [0, 0]),
        ] {
            for _ in 0..120 {
                camera.scroll(keys, None, 1.0 / 60.0);
                assert!((0..=328).contains(&camera.at[0]) && (0..=352).contains(&camera.at[1]));
            }
            assert_eq!(camera.at, corner);
        }
    }

    /// The pointer scrolls when it rests within 8 pixels of an edge of the view.
    #[test]
    fn pointer_reaches_every_corner() {
        let mut camera = camera();
        let rest = |camera: &mut Camera, pointer| {
            for _ in 0..120 {
                camera.scroll([0, 0], Some(pointer), 1.0 / 60.0);
            }
            camera.at
        };
        assert_eq!(rest(&mut camera, [1719, 671]), [328, 352]);
        assert_eq!(rest(&mut camera, [7, 300]), [0, 352]);
        assert_eq!(rest(&mut camera, [300, 0]), [0, 0]);
        assert_eq!(rest(&mut camera, [1712, 0]), [328, 0]);
        // Farther from the edge, and on the strip, nothing moves.
        for still in [[8, 300], [1711, 300], [300, 663], [300, 700], [0, 700]] {
            assert_eq!(rest(&mut camera, still), [328, 0], "{still:?}");
        }
        // Crossing the edge for a moment does nothing.
        camera.scroll([0, 0], Some([0, 300]), 0.1);
        assert_eq!(camera.at, [328, 0]);
    }

    /// No window shows anything outside the level.
    #[test]
    fn view_fits_the_level() {
        for w in (320..8000).step_by(61) {
            for h in [240, 720, 1080, 1440, 2160, 4320] {
                let mut camera = Camera::new(LEVEL);
                camera.at = [2048, 1024];
                let ([pw, ph], zoom) = camera.fit([w, h]);
                assert!((1..=6).contains(&zoom));
                assert!(pw as u32 * zoom >= w && ph as u32 * zoom >= h);
                for i in 0..2 {
                    assert!(
                        camera.at[i] + camera.size[i] <= camera.level[i],
                        "{w} × {h}"
                    );
                }
            }
        }
    }

    /// A place in the picture and its position in the level belong together.
    #[test]
    fn positions() {
        let mut camera = camera();
        camera.show([2000, 1000], 100);
        assert_eq!(camera.at, [328, 352]);
        let pixel = camera.level_pixel([10, 20]).unwrap();
        assert_eq!(pixel, [338, 372]);
        let at = camera.position(pixel);
        assert_eq!((at.x, at.y), (169.0, 326.0));
        assert_eq!(camera.pixel(at), pixel);
        assert_eq!(camera.level_pixel([10, 672]), None);
        camera.show([1000, 500], 100);
        assert_eq!(camera.at, [328, 352], "it is in view already");
    }
}
