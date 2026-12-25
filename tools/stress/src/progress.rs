//! How far a part is, for the screen of the device.

use crate::ms;
use std::ffi::OsString;
use std::process::Command;
use std::time::{Duration, Instant};

/// Calls the program that `SCREEN` names, which `packaging/trimui/screen.rs` describes. It waits
/// for it, and is only used between two measured things.
pub struct Progress {
    program: Option<OsString>,
    every: Duration,
    last: Option<Instant>,
    changes: u32,
    cost: Duration,
}

impl Progress {
    pub fn new(seconds: u64) -> Self {
        Self {
            program: std::env::var_os("SCREEN"),
            every: Duration::from_secs(seconds),
            last: None,
            changes: 0,
            cost: Duration::ZERO,
        }
    }

    /// Changes the line if the last one is old enough. `done` is a share from 0 to 1.
    pub fn show(&mut self, line: impl FnOnce() -> String, done: f64) {
        let Some(program) = &self.program else {
            return;
        };
        if self.last.is_some_and(|last| last.elapsed() < self.every) {
            return;
        }
        let start = Instant::now();
        let percent = ((done * 100.0) as usize).min(100).to_string();
        let shown = Command::new(program)
            .args(["line", &line(), &percent])
            .status();
        if !shown.is_ok_and(|status| status.success()) {
            // It has said why in its own words, and it is not asked again.
            self.program = None;
        }
        self.changes += 1;
        self.cost += start.elapsed();
        self.last = Some(Instant::now());
    }

    pub fn report(&self) {
        if self.changes > 0 {
            println!(
                "The screen changed {} times, {:.0} ms each, never during a measurement.",
                self.changes,
                ms(self.cost) / f64::from(self.changes),
            );
        }
    }
}
