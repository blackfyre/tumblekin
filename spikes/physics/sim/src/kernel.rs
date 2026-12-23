//! The smoothing kernel, and how solid matter near a particle contributes to its density.
//!
//! One kernel serves density and gradient, so that the pressure forces are the exact gradient of
//! the density constraint. That is what makes buoyancy come out right.

use rapier2d::prelude::Vector;

/// Kernel support radius, in cells.
pub const H: f32 = 4.5;
/// Area that one particle stands for, in cells². Particles have a radius of 1 cell.
pub const PARTICLE_AREA: f32 = 4.0;

const NORM: f32 = 10.0 / (std::f32::consts::PI * H * H);

/// Kernel value at distance `r`.
#[inline]
pub fn w(r: f32) -> f32 {
    let q = (1.0 - r / H).max(0.0);
    NORM * q * q * q
}

/// Derivative of the kernel with respect to distance, at distance `r`. Never positive.
#[inline]
pub fn dw(r: f32) -> f32 {
    let q = (1.0 - r / H).max(0.0);
    -3.0 * NORM / H * q * q
}

/// Kernel sum of a particle in a perfect hexagonal packing with one particle per `PARTICLE_AREA`.
pub fn rest_number_density() -> f32 {
    // Hexagonal packing: area per point = a² · √3 / 2.
    let a = (PARTICLE_AREA * 2.0 / 3f32.sqrt()).sqrt();
    let row = a * 3f32.sqrt() / 2.0;
    let mut sum = 0.0;
    for j in -4i32..=4 {
        for i in -4i32..=4 {
            let x = a * (i as f32 + if j % 2 != 0 { 0.5 } else { 0.0 });
            let y = row * j as f32;
            sum += w(Vector::new(x, y).length());
        }
    }
    sum
}

const TABLE: usize = 129;

/// Contribution of a solid half-plane, by signed distance from its surface.
///
/// Used for bodies, whose sides are longer than the kernel radius. Corners are overestimated.
pub struct HalfPlane {
    value: [f32; TABLE],
}

impl Default for HalfPlane {
    fn default() -> Self {
        let mut value = [0.0; TABLE];
        for (i, v) in value.iter_mut().enumerate() {
            let s = -H + 2.0 * H * i as f32 / (TABLE - 1) as f32;
            // Midpoint rule over the part of the kernel disc that lies beyond distance `s`.
            const N: i32 = 90;
            let step = 2.0 * H / N as f32;
            let mut sum = 0.0;
            for a in 0..N {
                let depth = -H + (a as f32 + 0.5) * step;
                if depth < s {
                    continue;
                }
                for b in 0..N {
                    let along = -H + (b as f32 + 0.5) * step;
                    sum += w(Vector::new(depth, along).length());
                }
            }
            *v = sum * step * step / PARTICLE_AREA;
        }
        Self { value }
    }
}

impl HalfPlane {
    /// Value and derivative at signed distance `s` (positive outside the solid).
    #[inline]
    pub fn sample(&self, s: f32) -> (f32, f32) {
        let step = 2.0 * H / (TABLE - 1) as f32;
        let t = ((s + H) / step).clamp(0.0, (TABLE - 1) as f32 - 1e-3);
        let i = t as usize;
        let slope = self.value[i + 1] - self.value[i];
        (self.value[i] + slope * (t - i as f32), slope / step)
    }
}
