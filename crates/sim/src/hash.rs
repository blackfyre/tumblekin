//! A hash that is the same in every process, unlike the standard library's default.

use rapier2d::prelude::Vector;

/// FNV-1a over 64-bit words. The extra mix spreads the high bits, which plain FNV does poorly.
pub struct Hasher(u64);

impl Hasher {
    pub fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    pub fn word(&mut self, value: u64) {
        self.0 = (self.0 ^ value).wrapping_mul(0x0000_0100_0000_01b3);
        self.0 ^= self.0 >> 32;
    }

    pub fn float(&mut self, value: f32) {
        self.word(u64::from(value.to_bits()));
    }

    pub fn vector(&mut self, v: Vector) {
        self.word(u64::from(v.x.to_bits()) << 32 | u64::from(v.y.to_bits()));
    }

    pub fn bytes(&mut self, bytes: &[u8]) {
        self.word(bytes.len() as u64);
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.word(u64::from_le_bytes(word));
        }
    }

    pub fn finish(&self) -> u64 {
        self.0
    }
}
