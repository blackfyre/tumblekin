use assets::{check, model, pack, preview, sound};
use std::{path::Path, process::ExitCode, time::Instant};

const USAGE: &str = "usage: assets build|check|preview [folder of the library, default `assets`]";

fn run(command: &str, root: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    if command == "preview" {
        return Ok(vec![format!(
            "previews are in {}",
            preview::write_all(root)?.display()
        )]);
    }
    let library = model::load(root, &mut problems)?;
    problems.extend(check::sources(&library));
    let mut notes = Vec::new();
    if command == "check" && problems.is_empty() {
        let report = check::art(&library);
        problems.extend(report.problems);
        notes = report.notes;
        let report = sound::check(&library);
        problems.extend(report.problems);
        notes.extend(report.notes);
        problems.extend(check::generated_list(&library));
    }
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    if command == "build" {
        notes.push(format!("output is in {}", pack::build(&library)?.display()));
    }
    Ok(notes)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, root) = match args.as_slice() {
        [c] => (c.as_str(), "assets"),
        [c, root] => (c.as_str(), root.as_str()),
        _ => ("", ""),
    };
    if !["build", "check", "preview"].contains(&command) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let start = Instant::now();
    match run(command, Path::new(root)) {
        Ok(notes) => {
            for note in notes {
                println!("{note}");
            }
            println!("{command}: ok in {:.1} s", start.elapsed().as_secs_f32());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}\n{command}: failed");
            ExitCode::FAILURE
        }
    }
}
