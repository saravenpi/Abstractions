//! The keycap rule, held on the sources: a key shown to the player is a keycap, never a word of
//! plain text. In the menus, the HUD, the journey, the map, the computer, the field guide and the
//! interface library, no text writes a key in brackets, names a key in plain words ("press
//! Esc", "right-click the ground"), or prints the label of a key without marking it for a
//! keycap. The files of the list are the keycap itself and the few places that still write keys
//! as text, each with its reason.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders under `src` whose texts are read.
const FOLDERS: [&str; 7] = [
    "menus",
    "journey",
    "map",
    "computer",
    "fauna/guide",
    "ui",
    "craft",
];

/// The files or folders, by the start of their path under `src`, that may write a key as text,
/// each with its reason.
const ALLOWED: [(&str, &str); 8] = [
    (
        "craft/",
        "for the lead: four tracks change src/craft/ui and src/craft/chest now; move their keys to \
         keycaps once they are merged, then take this line out",
    ),
    (
        "ui/keycap/",
        "the keycap itself: it marks and lays out the names of keys",
    ),
    (
        "ui/key_line.rs",
        "fills the labels of keys into the templates of key lines",
    ),
    (
        "menus/hud/prompt.rs",
        "writes the label of a key into the keycap of the prompt",
    ),
    (
        "menus/hud/prompt/cue.rs",
        "names the key of a hint of the prompt: its words go into the keycap of the prompt",
    ),
    (
        "menus/options/format.rs",
        "the value of a key row of the settings: the control that rebinds the key",
    ),
    (
        "menus/hud/toasts/",
        "a toast chip is a pooled text that fades as one; its detail cannot hold a keycap yet",
    ),
    (
        "journey/judge.rs",
        "the next step is told in the detail of a toast, which cannot hold a keycap yet",
    ),
];

/// The names of keys that a sentence must not spell out after "press".
const NAMES: [&str; 10] = [
    "Esc",
    "Enter",
    "Tab",
    "Space",
    "Shift",
    "Ctrl",
    "Alt",
    "Backspace",
    "Delete",
    "Del",
];

/// The calls that print the label of a key as plain text, unless the line marks it.
const LOOKUPS: [&str; 4] = ["labels.label(", ".get().label(", "labels.fill(", ".words(&"];

/// Returns the string literals of `line`.
fn literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut open: Option<String> = None;
    let mut escaped = false;
    for c in line.chars() {
        match open.as_mut() {
            None if c == '"' => open = Some(String::new()),
            None => {}
            Some(_) if c == '"' && !escaped => out.extend(open.take()),
            Some(text) => text.push(c),
        }
        escaped = c == '\\' && !escaped;
    }
    out
}

/// Whether `literal` writes a key between brackets, as "[H]" or "[{}]".
fn bracketed(literal: &str) -> bool {
    literal.match_indices('[').any(|(at, _)| {
        let rest = &literal[at + 1..];
        let inside = rest.split(']').next().unwrap_or_default();
        let short = (1..=12).contains(&inside.chars().count());
        let keyish = inside
            .chars()
            .all(|c| c.is_alphanumeric() || " {}+-".contains(c));
        rest.contains(']') && short && keyish
    })
}

/// Whether `literal` names a key in the plain words of a sentence: "press" and the name of a key
/// or a capital letter, or a click of a side of the mouse.
fn spoken(literal: &str) -> bool {
    let lower = literal.to_lowercase();
    let clicks = ["right-click", "right click", "left-click", "left click"];
    let sentence = literal.split_whitespace().count() > 2;
    let mouse = sentence && clicks.iter().any(|click| lower.contains(click));
    let pressed = literal.match_indices("ress ").any(|(at, _)| {
        let next = literal[at + 5..].split(|c: char| !c.is_alphanumeric());
        let next = next.into_iter().next().unwrap_or_default();
        let letter = next.len() == 1 && next.chars().all(|c| c.is_ascii_uppercase());
        NAMES.contains(&next) || letter
    });
    mouse || pressed
}

/// Returns each line of `source` that shows a key as plain text, with what it does.
fn broken(source: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (at, line) in source.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        let said = literals(line);
        if said.iter().any(|literal| bracketed(literal)) {
            found.push((at + 1, "a key in brackets"));
        }
        if said.iter().any(|literal| spoken(literal)) {
            found.push((at + 1, "a key named in plain words"));
        }
        let looked = LOOKUPS.iter().any(|call| line.contains(call));
        if looked && !line.contains("mark(") {
            found.push((at + 1, "the label of a key printed as plain text"));
        }
    }
    found
}

/// Collects into `out` the Rust sources under `folder` that are not tests or test rigs.
fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.to_string_lossy().replace('\\', "/");
        let rig = ["tests", "rig.rs", "stage.rs"];
        if path.is_dir() {
            sources(&path, out);
        } else if name.ends_with(".rs") && !rig.iter().any(|part| name.contains(part)) {
            out.push(path);
        }
    }
}

/// The rule finds a key in brackets, a key spelled out after "press", a right click in a
/// sentence and a label printed bare, and lets pass a template, a marked label, a key line of a
/// legend and a sentence with no key.
#[test]
fn the_rule_tells_a_key_written_as_text() {
    let (brackets, spoken, bare) = (
        "a key in brackets",
        "a key named in plain words",
        "the label of a key printed as plain text",
    );
    for (line, what) in [
        ("let said = \"Dig ground [H]\";", brackets),
        ("format!(\"press [{}]\", key)", brackets),
        ("\"Press Esc to clear the search.\"", spoken),
        ("\"Then press E to board.\"", spoken),
        ("\"Press N or right-click the ground\"", spoken),
        ("    go: labels.label(map.engage),", bare),
    ] {
        assert_eq!(broken(line), [(1, what)], "{line}");
    }
    for fine in [
        "KeyLine::new(\"Press {} to open your journey\", [slot])",
        "    go: mark(&labels.label(map.engage)),",
        "const HINTS: [(&str, &str); 2] = [(\"Choose\", \"Up Down\"), (\"Close\", \"K or Esc\")];",
        "text(\"Press any key to skip\", Role::Small, theme::TEXT_2)",
        "Named(\"Right click\")",
        "/// Press Esc to close [H].",
    ] {
        assert!(broken(fine).is_empty(), "{fine}");
    }
}

/// No text of the interface writes a key as plain text, but the files of the list.
#[test]
fn every_key_is_a_keycap() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for folder in FOLDERS {
        sources(&root.join(folder), &mut files);
    }
    assert!(files.len() > 200, "only {} sources read", files.len());
    let mut found = Vec::new();
    for path in files {
        let name = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if ALLOWED.iter().any(|(start, _)| name.starts_with(start)) {
            continue;
        }
        let source = fs::read_to_string(&path).expect("a readable source");
        for (line, what) in broken(&source) {
            found.push(format!(
                "{name}:{line}: {what}, use ui::key_cap, ui::key_words or ui::mark"
            ));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// Every entry of the list names a path that is there and says why it is on the list.
#[test]
fn the_list_of_exceptions_is_short_and_true() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (start, reason) in ALLOWED {
        assert!(root.join(start).exists(), "{start} is gone");
        assert!(reason.len() > 20, "{start} has no reason");
    }
    assert!(
        ALLOWED.len() <= 8,
        "the list grows: move those keys to keycaps"
    );
}
