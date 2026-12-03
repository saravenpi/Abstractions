//! The rule of the cursor, held on the sources: only `screens/cursor.rs` touches
//! `CursorOptions`, so no two systems ever fight over the grab. A screen that needs the pointer
//! frees it by being part of `screens::in_control`, not by writing the window.

use std::fs;
use std::path::{Path, PathBuf};

/// The one file that may name `CursorOptions` outside the tests.
const OWNER: &str = "screens/cursor.rs";

/// Collects into `out` the Rust sources under `folder` that are not tests or test rigs.
fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(folder).expect("a source folder");
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.to_string_lossy().replace('\\', "/");
        let test = ["tests", "rig.rs", "stage.rs"];
        if path.is_dir() {
            sources(&path, out);
        } else if name.ends_with(".rs") && !test.iter().any(|part| name.contains(part)) {
            out.push(path);
        }
    }
}

/// Returns whether `source` names `CursorOptions` outside its comments.
fn names_cursor(source: &str) -> bool {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .any(|line| line.contains("CursorOptions"))
}

/// The rule tells a file that reaches the cursor from one that only talks about it.
#[test]
fn the_rule_tells_a_cursor_write() {
    assert!(names_cursor("fn free(c: Single<&mut CursorOptions>) {}"));
    assert!(!names_cursor("/// The grab lives in `CursorOptions`."));
}

/// No file but the cursor owner reaches `CursorOptions`.
#[test]
fn only_the_cursor_owner_writes_the_grab() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let owner = files.iter().any(|path| path.ends_with(OWNER));
    assert!(owner, "{OWNER} is missing");
    let others: Vec<String> = files
        .iter()
        .filter(|path| !path.to_string_lossy().replace('\\', "/").ends_with(OWNER))
        .filter(|path| names_cursor(&fs::read_to_string(path).expect("a source")))
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        others.is_empty(),
        "these files touch CursorOptions: {others:?}"
    );
}
