//! The rule of the interface library, held on the sources: outside `src/ui` no file makes a
//! text by hand, sets a font size or a line height, or aligns a row on a baseline. A screen
//! makes text with `ui::text` and `ui::label`, from a role, and puts things side by side with
//! `ui::line`. The test reads every source of the game that is not a test.

use std::fs;
use std::path::{Path, PathBuf};

/// The words a screen must not write, each with what to write instead.
const BANNED: [(&str, &str); 11] = [
    ("TextFont", "ui::text sets the font from a role"),
    ("LineHeight", "a role sets the line height"),
    ("font_size", "a role sets the size"),
    ("FONT_TITLE", "Role::Title"),
    ("FONT_HEADING", "Role::Heading"),
    ("FONT_BODY", "Role::Body"),
    ("FONT_SMALL", "Role::Small"),
    ("Text::new(", "ui::text or ui::label"),
    ("Text::default(", "ui::text or ui::label"),
    ("AlignItems::Baseline", "ui::line"),
    ("AlignSelf::Baseline", "ui::line"),
];

/// The files that may write a banned word, by the end of their path, each with its reason.
/// They are pooled nodes of the HUD that change size while the game runs, which no builder of
/// `ui` does. Nothing else is on the list: the map picture and the 3D world draw no text of
/// the interface by hand.
const ALLOWED: [(&str, &str); 3] = [
    (
        "menus/hud/onscreen/pool.rs",
        "queries the font of a marker over the world, whose picture is resized each frame",
    ),
    (
        "menus/hud/onscreen/draw.rs",
        "resizes the picture of a marker over the world with its distance",
    ),
    (
        "menus/hud/toasts/view.rs",
        "pooled chips: the title of a toast changes size with its weight while it shows",
    ),
];

/// Collects into `out` the Rust sources under `folder` that are not tests or test rigs, the
/// library itself left out.
fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(folder).expect("a source folder");
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.to_string_lossy().replace('\\', "/");
        let rig = ["tests", "rig.rs", "stage.rs"];
        if path.is_dir() && !name.ends_with("src/ui") {
            sources(&path, out);
        } else if name.ends_with(".rs") && !rig.iter().any(|part| name.contains(part)) {
            out.push(path);
        }
    }
}

/// Returns the banned words that `source` writes outside its comments. A word that is the end
/// of a longer name, as `Text::new(` in `RichText::new(`, is not that word.
fn written(source: &str) -> Vec<&'static str> {
    let code: Vec<&str> = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    let code = code.join("\n");
    let whole = |word: &str| {
        code.match_indices(word).any(|(at, _)| {
            let before = code[..at].chars().next_back();
            !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
    };
    let found = BANNED.iter().filter(|(word, _)| whole(word));
    found.map(|(word, _)| *word).collect()
}

/// Returns the reason `path` may write a banned word, if it is on the list.
fn allowed(path: &Path) -> Option<&'static str> {
    let name = path.to_string_lossy().replace('\\', "/");
    let entry = ALLOWED.iter().find(|(end, _)| name.ends_with(end));
    entry.map(|(_, reason)| *reason)
}

/// The rule finds what it is meant to find and lets pass what it must: a font made by hand, a
/// size token and a baseline row are found, a comment and a longer name are not.
#[test]
fn the_rule_tells_a_text_made_by_hand() {
    let by_hand = "let font = TextFont::from_font_size(theme::FONT_SMALL);";
    assert_eq!(written(by_hand), ["TextFont", "FONT_SMALL"]);
    assert_eq!(
        written("font.font_size = FontSize::Px(side);"),
        ["font_size"]
    );
    assert_eq!(written("    Text::new(\"Go\"),"), ["Text::new("]);
    assert_eq!(written("align_items: AlignItems::Baseline,").len(), 1);
    for fine in [
        "/// A text of TextFont size FONT_SMALL.",
        "let tip = TipText::default();",
        "ui::label(\"Go\", Role::Body, Tone::Plain)",
        "let high = Role::Small.line();",
    ] {
        assert!(written(fine).is_empty(), "{fine}");
    }
}

/// No source outside `src/ui` makes a text by hand, sets a font size or a line height, or
/// aligns a row on a baseline, but the files of the list.
#[test]
fn no_screen_makes_text_by_hand() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 500, "only {} sources read", files.len());
    let mut broken = Vec::new();
    for path in files.iter().filter(|path| allowed(path).is_none()) {
        let source = fs::read_to_string(path).expect("a readable source");
        for word in written(&source) {
            let instead = BANNED.iter().find(|(banned, _)| *banned == word);
            let instead = instead.map_or("", |(_, instead)| *instead);
            broken.push(format!("{}: {word}, use {instead}", path.display()));
        }
    }
    assert!(broken.is_empty(), "{broken:#?}");
}

/// Every file of the list still needs its place on it, and says why it has one.
#[test]
fn the_list_of_exceptions_is_short_and_true() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (end, reason) in ALLOWED {
        let source = fs::read_to_string(root.join(end)).expect("a file of the list");
        assert!(!written(&source).is_empty(), "{end} needs no exception");
        assert!(reason.len() > 20, "{end} has no reason");
    }
}
