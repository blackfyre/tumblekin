//! Copies the shipped simulation and adds the trial's access to its private state.
//!
//! No shipped line changes. Each file of `src/access` becomes a module `access` at the end of the
//! shipped file with the same name, because only a module inside can see private fields.

use std::path::Path;
use std::{env, fs};

/// FNV-1a. It only has to tell builds apart.
fn hash(bytes: &[u8], start: u64) -> u64 {
    let mix = |h: u64, byte: &u8| (h ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
    bytes.iter().fold(start, mix)
}

fn main() {
    let package = env::var("CARGO_MANIFEST_DIR").expect("set by cargo");
    let trial = Path::new(&package)
        .ancestors()
        .find(|folder| folder.join("src/access").is_dir())
        .expect("the folder of the trial");
    let shipped = trial.join("../../crates/sim/src");
    let out = env::var("OUT_DIR").expect("set by cargo");
    println!("cargo::rerun-if-changed={}", shipped.display());
    println!("cargo::rerun-if-changed={}", trial.join("src").display());
    println!(
        "cargo::rerun-if-changed={}",
        trial.join("build.rs").display()
    );

    let lock = Path::new(&package).join("Cargo.lock");
    println!("cargo::rerun-if-changed={}", lock.display());
    let mut identity = fs::read(lock).map_or(0, |bytes| hash(&bytes, 0xcbf2_9ce4_8422_2325));

    let mut files: Vec<_> = fs::read_dir(&shipped)
        .expect("reading the shipped simulation")
        .map(|entry| entry.expect("reading an entry").path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    let mut modules = String::new();
    for path in files {
        let name = path.file_name().expect("a file").to_string_lossy();
        let mut text = fs::read_to_string(&path).expect("reading a shipped file");
        if name == "lib.rs" {
            // Its tests stay behind, and its modules get full paths.
            for line in text.lines().filter(|line| !line.starts_with("//!")) {
                if line == "#[cfg(test)]" || line == "mod tests;" {
                    continue;
                }
                let module = line.strip_suffix(';').and_then(|l| l.split_once("mod "));
                if let Some((_, module)) = module {
                    modules += &format!("#[path = \"{out}/{module}.rs\"]\n");
                }
                modules += line;
                modules += "\n";
            }
            continue;
        }
        if name == "simulation.rs" && package.ends_with("older-physics") {
            // The only call that the older physics library answers in another form.
            let (new, old) = (".is_ok_and(|hit| hit.intersecting)", ".unwrap_or(false)");
            assert!(
                text.contains(new),
                "the shipped code no longer has this call"
            );
            text = text.replace(new, old);
        }
        if let Ok(access) = fs::read_to_string(trial.join("src/access").join(&*name)) {
            text += &format!("\nmod access {{\n{access}\n}}\n");
        }
        identity = hash(text.as_bytes(), identity);
        fs::write(Path::new(&out).join(&*name), text).expect("writing a copy");
    }
    let save = fs::read(trial.join("src/save.rs")).expect("reading the format");
    identity = hash(&save, identity);
    fs::write(Path::new(&out).join("modules.rs"), modules).expect("writing the modules");
    let profile = env::var("PROFILE").unwrap_or_default();
    println!("cargo::rustc-env=BUILD_ID=trial/{identity:016x}/{profile}");
}
