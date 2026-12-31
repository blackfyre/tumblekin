//! `trial-levels`, "Unknown name": the program itself, which ends before it opens a window.

use std::process::Command;

#[test]
fn unknown_level_lists_the_names() {
    for args in [&["--level", "meadow"][..], &["--level"]] {
        let run = Command::new(env!("CARGO_BIN_EXE_game"))
            .args(args)
            .output()
            .expect("the program starts");
        assert_eq!(run.status.code(), Some(2), "{args:?}");
        let said = String::from_utf8(run.stderr).expect("text");
        assert!(
            said.contains("names: sandbox, trial-swim, trial-soft-landing, trial-tunnel\n"),
            "{said}"
        );
    }
}
