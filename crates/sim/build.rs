//! Gives the program an identity, because a recording belongs to one build.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn output(program: &str, arguments: &[&str]) -> Option<String> {
    let result = Command::new(program).args(arguments).output().ok()?;
    let text = String::from_utf8(result.stdout).ok()?;
    (result.status.success() && !text.trim().is_empty()).then(|| text.trim().to_owned())
}

/// FNV-1a. It only has to tell builds apart, not resist an attacker.
fn hash(bytes: &[u8], start: u64) -> u64 {
    let mix = |h: u64, byte: &u8| (h ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
    bytes.iter().fold(start, mix)
}

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("reading the sources").flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else {
            found.push(path);
        }
    }
}

fn main() {
    const START: u64 = 0xcbf2_9ce4_8422_2325;
    let lockfile = Path::new("../../Cargo.lock");
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=Cargo.toml");
    println!("cargo::rerun-if-changed=../../Cargo.toml");
    println!("cargo::rerun-if-changed={}", lockfile.display());
    // This log changes with every commit and checkout.
    if let Some(log) = output("git", &["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo::rerun-if-changed={log}");
    }

    let commit = output("git", &["rev-parse", "--short=12", "HEAD"]);
    let lock = fs::read(lockfile).map_or(0, |bytes| hash(&bytes, START));
    // The commit does not show changes that are not committed yet.
    let mut files = vec![];
    sources(Path::new("src"), &mut files);
    files.push("Cargo.toml".into());
    files.push("../../Cargo.toml".into());
    files.sort();
    let source = files.iter().fold(START, |h, path| {
        let bytes = fs::read(path).expect("reading a source file");
        hash(&bytes, hash(path.to_string_lossy().as_bytes(), h))
    });
    // Cargo runs this script again when the flags change.
    let flags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let source = hash(flags.as_bytes(), source);
    let compiler = std::env::var("RUSTC").ok();
    let compiler = compiler.and_then(|rustc| output(&rustc, &["--version"]));
    let profile = std::env::var("PROFILE").unwrap_or_default();
    let words = |text: Option<String>| text.unwrap_or("unknown".into()).replace(' ', "_");
    println!(
        "cargo::rustc-env=BUILD_ID={}/{lock:016x}/{source:016x}/{}/{profile}",
        words(commit),
        words(compiler),
    );
}
