//! Question 6: files as an older version would have written them.

use crate::Outcome;
use crate::session::{Session, solution};
use crate::settle::{counts, watch};
use serde_json::Value;
use sim::save::File;
use sim::{Level, Material, Simulation, sandbox};
use std::fs;

fn check(what: &str, holds: bool) -> Outcome {
    println!("  {what}: {}", if holds { "yes" } else { "NO" });
    if holds { Ok(()) } else { Err(what.into()) }
}

/// The file with a changed lasting part.
fn changed(file: &File, change: impl Fn(&mut Value)) -> Outcome<File> {
    let mut value: Value = serde_json::from_slice(&file.lasting)?;
    change(&mut value);
    Ok(File {
        build: "an older version".into(),
        lasting: serde_json::to_vec(&value)?,
        recording: file.recording.clone(),
        exact: file.exact.clone(),
    })
}

fn each_walker(value: &mut Value, change: impl Fn(&mut serde_json::Map<String, Value>)) {
    for walker in value["walkers"].as_array_mut().expect("walkers") {
        change(walker.as_object_mut().expect("a walker"));
    }
}

pub fn old(session: &Session, tick: u32) -> Outcome {
    let file = File::parse(&fs::read(session.file(tick, "b"))?)?;
    let (present, _) = file.load_lasting(4)?;
    let swimmers = |sim: &Simulation| sim.walkers().iter().filter(|w| w.can_swim()).count();

    println!(
        "A field is missing: no walker of {} tick {tick} has `swim` or `tired`",
        session.name()
    );
    let older = changed(&file, |value| {
        each_walker(value, |walker| {
            walker.remove("swim").expect("it was there");
            walker.remove("tired").expect("it was there");
        });
    })?;
    let (mut sim, _) = older.load_lasting(4)?;
    println!(
        "  walkers that can swim: {} before, {} now",
        swimmers(&present),
        swimmers(&sim)
    );
    check(
        "nobody can swim",
        swimmers(&sim) == 0 && swimmers(&present) > 0,
    )?;
    check(
        "nobody is tired",
        sim.walkers().iter().all(|w| w.tired == 0),
    )?;
    check("the same counts", counts(&sim) == counts(&present))?;
    check("it goes on", watch(&mut sim, "missing field"))?;

    println!("An older number: format 1 says how long a state has lasted, not when it began");
    let older = changed(&file, |value| {
        value["format"] = 1.into();
        let tick = value["tick"].as_u64().expect("a tick");
        each_walker(value, |walker| {
            let since = walker.remove("since").and_then(|v| v.as_u64());
            walker.insert("lasted".into(), (tick - since.expect("a tick")).into());
        });
    })?;
    let (sim, _) = older.load_lasting(4)?;
    check(
        "the same state hash as from format 2",
        sim.hash() == present.hash(),
    )?;
    let newer = changed(&file, |value| value["format"] = 3.into())?;
    check("format 3 is refused", newer.load_lasting(4).is_err())?;

    println!("The ground of the level has changed since");
    // The older level had a hill in the meadow and a deeper hollow after it.
    let mut level = Level::sandbox();
    level.ground.push((300..340, 212..230, Material::Earth));
    level.ground.push((360..400, 200..214, Material::Empty));
    let mut sim = Simulation::new(&level, 0, 4);
    let solution = solution()?;
    for tick in 0..1500 {
        sim.step(&solution.at(tick).collect::<Vec<_>>());
    }
    let mut file = File::save(&sim, level.name, String::new(), &[])?;
    file.build = "an older version".into();
    let file = File::parse(&file.to_bytes())?;
    let (mut loaded, _) = file.load_lasting(4)?;
    let again = Simulation::new(&sandbox::level(), 0, 4);
    check(
        "the ground is the file's",
        loaded.terrain().cells() == sim.terrain().cells(),
    )?;
    check(
        "it is not that of the present level",
        loaded.terrain().material(320, 225) != again.terrain().material(320, 225),
    )?;
    check("the same counts", counts(&loaded) == counts(&sim))?;
    check("it goes on", watch(&mut loaded, "older ground"))
}

/// Reads files that another build wrote, for example one with another physics library.
pub fn foreign(session: &Session, moments: &[u32]) -> Outcome {
    for &tick in moments {
        let file = File::parse(&fs::read(session.file(tick, "b"))?)?;
        println!("{} tick {tick}, written by {}", session.name(), file.build);
        check("the exact part is refused", file.load(4).is_err())?;
        let lasting = file.lasting()?;
        let (mut sim, _) = file.load_lasting(4)?;

        let kept = [
            lasting.walkers.len(),
            lasting.rescued as usize,
            lasting.lost as usize,
            lasting.crates.len(),
            lasting.liquid.len(),
        ];
        check("the same counts", counts(&sim) == kept)?;
        let again = serde_json::to_vec(&sim.lasting(&lasting.level, &[]))?;
        let mut same = serde_json::from_slice::<Value>(&again)?;
        let mut old = serde_json::from_slice::<Value>(&file.lasting)?;
        same["waiting"] = Value::Null;
        old["waiting"] = Value::Null;
        check("every position and state is the file's", same == old)?;
        check("it goes on", watch(&mut sim, "60 ticks"))?;
    }
    Ok(())
}
