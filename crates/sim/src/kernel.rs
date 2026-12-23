//! The smoothing kernel of the liquid, and how solid matter near a particle adds to its density.
//!
//! Density and gradient come from one kernel, so the pressure forces are the exact gradient of
//! the density constraint. That makes buoyancy come out right.

use rapier2d::prelude::Vector;

/// Distance at which two particles stop affecting each other, in cells.
pub const H: f32 = 4.5;
/// Area that one particle stands for, in cells². A particle has a radius of 1 cell.
pub const PARTICLE_AREA: f32 = 4.0;

const NORM: f32 = 10.0 / (std::f32::consts::PI * H * H);

/// Kernel value at distance `r`.
#[inline]
pub fn w(r: f32) -> f32 {
    let q = (1.0 - r / H).max(0.0);
    NORM * q * q * q
}

/// Derivative of the kernel by distance, at distance `r`. Never positive.
#[inline]
pub fn dw(r: f32) -> f32 {
    let q = (1.0 - r / H).max(0.0);
    -3.0 * NORM / H * q * q
}

/// Kernel sum of a particle inside a perfect hexagonal packing.
pub fn rest_density() -> f32 {
    // The area of one point in the packing is a² · √3 / 2.
    let a = (PARTICLE_AREA * 2.0 / 3f32.sqrt()).sqrt();
    let row = a * 3f32.sqrt() / 2.0;
    let mut sum = 0.0;
    for j in -4i32..=4 {
        for i in -4i32..=4 {
            let offset = if j % 2 != 0 { 0.5 } else { 0.0 };
            sum += w(Vector::new(a * (i as f32 + offset), row * j as f32).length());
        }
    }
    sum
}

const ENTRIES: usize = 129;

/// Density that a solid half-plane adds, by signed distance from its surface.
///
/// Bodies use it, because their sides are longer than the kernel. Corners are overestimated.
pub struct HalfPlane([f32; ENTRIES]);

impl HalfPlane {
    const STEP: f32 = 2.0 * H / (ENTRIES - 1) as f32;

    pub fn new() -> Self {
        // Midpoint rule over the part of the kernel's disc that lies beyond each distance.
        const N: i32 = 90;
        let width = 2.0 * H / N as f32;
        let middle = |k: i32| -H + (k as f32 + 0.5) * width;
        Self(std::array::from_fn(|entry| {
            let surface = -H + Self::STEP * entry as f32;
            let mut sum = 0.0;
            for depth in (0..N).map(middle).filter(|depth| *depth >= surface) {
                for along in (0..N).map(middle) {
                    sum += w(Vector::new(depth, along).length());
                }
            }
            sum * width * width / PARTICLE_AREA
        }))
    }

    /// Value and derivative at signed distance `s`, which is positive outside the solid.
    #[inline]
    pub fn sample(&self, s: f32) -> (f32, f32) {
        let t = ((s + H) / Self::STEP).clamp(0.0, (ENTRIES - 1) as f32 - 1e-3);
        let entry = t as usize;
        let rise = self.0[entry + 1] - self.0[entry];
        (self.0[entry] + rise * (t - entry as f32), rise / Self::STEP)
    }
}
