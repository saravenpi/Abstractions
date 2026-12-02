//! Test that no key is typed into a string of the pack, the workshop, the chest or the HUD: a
//! capital letter that stands alone as a word in a string is a key written by hand, which
//! ignores the keyboard layout of the player. A key is shown through `ui::KeyLine` or the
//! labels of the settings. The test reads the sources.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders whose strings the player reads on these screens.
const ROOTS: [&str; 3] = ["src/craft/ui", "src/craft/chest", "src/menus/hud"];

/// Letters that are not keys, each with the end of the path of the file that writes it: north,
/// on the compass and on the minimap.
const KEPT: [(&str, &str); 2] = [("compass/north.rs", "N"), ("minimap/widget.rs", "N")];

/// Collects into `out` the Rust sources under `folder` that are not tests.
fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(folder).expect("a source folder");
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.to_string_lossy().into_owned();
        if path.is_dir() {
            sources(&path, out);
        } else if name.ends_with(".rs") && !name.contains("tests") {
            out.push(path);
        }
    }
}

/// Returns the string literals of `source`, its comments and its quote characters left out.
fn literals(source: &str) -> Vec<String> {
    let code = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
        .replace("\\\"", "")
        .replace("'\"'", "");
    let inside = code.split('"').skip(1).step_by(2);
    inside.map(str::to_string).collect()
}

/// Returns `word` without the punctuation around it.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| ".,:;()".contains(c))
}

/// Returns the capital letter that stands alone as a word in `literal`, if one does. The article
/// and the pronoun of a sentence are words, and a letter after a number or a value is its unit.
fn lone(literal: &str) -> Option<&str> {
    let words: Vec<&str> = literal.split_whitespace().collect();
    let alone = |at: usize| {
        let word = bare(words[at]);
        let letter = word.len() == 1 && word.chars().all(|c| c.is_ascii_uppercase());
        let unit = at > 0 && words[at - 1].ends_with(|c: char| c == '}' || c.is_ascii_digit());
        letter && !unit && !["A", "I"].contains(&word)
    };
    let at = (0..words.len()).find(|at| alone(*at))?;
    Some(bare(words[at]))
}

/// The rule holds for what it is meant to catch and lets pass what it must: a key in a sentence
/// and a key alone are caught, a unit, an article and a word are not.
#[test]
fn the_rule_tells_a_key_from_a_word() {
    assert_eq!(lone("Open chest, H breaks it"), Some("H"));
    assert_eq!(lone("Press R with pistol or rifle held to load"), Some("R"));
    assert_eq!(lone("Ore: flint (Click / O to cycle)"), Some("O"));
    assert_eq!(lone("X"), Some("X"));
    for fine in [
        "{now} / {most} J",
        "460 J",
        "A cut",
        "Shift click",
        "Needs 2 flint",
        "",
    ] {
        assert_eq!(lone(fine), None, "{fine}");
    }
}

/// No string of the pack, the workshop, the chest or the HUD holds a key typed by hand.
#[test]
fn no_key_is_typed_into_a_string() {
    let mut files = Vec::new();
    for root in ROOTS {
        sources(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join(root),
            &mut files,
        );
    }
    assert!(files.len() > 50, "the sources were not found");
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        let source = fs::read_to_string(&file).expect("a readable source");
        let here = |(end, _): &&(&str, &str)| name.ends_with(end);
        let kept: Vec<&str> = KEPT
            .iter()
            .filter(here)
            .map(|(_, letter)| *letter)
            .collect();
        for literal in literals(&source) {
            let found = lone(&literal).filter(|letter| !kept.contains(letter));
            assert_eq!(found, None, "{name}: a key is typed in \"{literal}\"");
        }
    }
}
