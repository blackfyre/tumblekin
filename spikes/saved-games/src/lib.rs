//! The shipped simulation, unchanged, with a trial of saved games on top. See `build.rs`.

include!(concat!(env!("OUT_DIR"), "/modules.rs"));

pub mod save;
