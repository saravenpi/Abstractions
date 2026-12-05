//! Tests of the keys under the map: every control names its key, and each level shows
//! the controls it has.

use super::{MORE, ROAM, controls};
use crate::map::screen::measure::{INNER, REFERENCE, measure};
use crate::settings::{KeyLabels, Keymap};
use crate::ui::Role;

/// The name and the keys of one control, in words.
type Said = (&'static str, String);

/// Returns the name and the keys of each control of a surface or of a chart, in words.
fn said(surface: bool) -> Vec<Said> {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    let list = controls(surface).into_iter();
    list.map(|(words, key)| (words, key.words(&map, &labels)))
        .collect()
}

/// Returns the keys of the control called `name` in `list`, or nothing when it is not there.
fn keys_of(list: &[Said], name: &str) -> Option<String> {
    let found = list.iter().find(|(words, _)| *words == name);
    found.map(|(_, keys)| keys.clone())
}

/// Every control has a name and a key, on both kinds of level.
#[test]
fn every_control_names_its_key() {
    for surface in [true, false] {
        let list = said(surface);
        assert!((6..=7).contains(&list.len()));
        let named = |(words, key): &Said| !words.is_empty() && !key.is_empty();
        assert!(list.iter().all(named));
    }
}

/// A surface says how to drop a pin and a chart does not. A chart goes back on a right click,
/// which on a surface drops the pin. Both close and both select with the arrows.
#[test]
fn each_level_shows_its_own_controls() {
    let (surface, chart) = (said(true), said(false));
    assert!(keys_of(&surface, "Pin there").is_some());
    assert!(keys_of(&surface, "Open").is_some() && keys_of(&chart, "Go").is_some());
    assert!(keys_of(&chart, "Pin there").is_none());
    assert!(keys_of(&chart, "Back").unwrap().contains("Right click"));
    assert!(!keys_of(&surface, "Back").unwrap().contains("Right click"));
    assert!(keys_of(&surface, "Close").is_some());
    assert!(keys_of(&chart, "Select").is_some());
}

/// The line of the keys that move the map fits under the map at the reference window, and the
/// line of the page keys fits the detail panel. Each names its keys.
#[test]
fn the_quiet_lines_fit_and_name_their_keys() {
    let wide = |words: &str| words.chars().count() as f32 * Role::Small.glyph();
    assert!(wide(ROAM) <= measure(REFERENCE).map);
    assert!(wide(MORE) <= INNER);
    assert!(["WASD", "wheel", "0"].iter().all(|key| ROAM.contains(key)));
    assert!(MORE.contains("Page Up") && MORE.contains("Page Down"));
}
