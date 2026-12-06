//! Unit tests for the rebindable actions and the conflicts between them.

use bevy::prelude::KeyCode;

use super::binds::{Bind, conflicted, conflicts};
use super::field::{Field, set_key};
use super::hint::conflict_line;
use super::rig::display;
use crate::settings::{KeyLabels, Settings, ShipKeys};

/// The default bindings have no conflict, although walking and flying share keys.
#[test]
fn default_bindings_do_not_conflict() {
    let keys = Settings::default().controls.keys;
    assert_eq!(keys.forward, keys.ship.pitch_down);
    assert_eq!(conflicts(&keys), Vec::new());
    assert_eq!(conflict_line(&keys, &KeyLabels::default()), "");
}

/// Two actions on foot with one key conflict, and so do two actions in the ship.
#[test]
fn a_shared_key_inside_one_group_is_a_conflict() {
    let mut s = Settings::default();
    set_key(&mut s, Bind::Jump, KeyCode::KeyW);
    let keys = s.controls.keys;
    assert_eq!(conflicts(&keys), vec![(Bind::Forward, Bind::Jump)]);
    assert!(conflicted(&keys, Bind::Forward) && conflicted(&keys, Bind::Jump));
    assert!(!conflicted(&keys, Bind::Thrust) && !conflicted(&keys, Bind::Back));
    assert_eq!(
        conflict_line(&keys, &KeyLabels::default()),
        "\u{27E6}W\u{27E7} is bound to both \"Forward\" and \"Jump\""
    );
    set_key(&mut s, Bind::Engage, KeyCode::KeyJ);
    let found = conflicts(&s.controls.keys);
    assert_eq!(
        found,
        vec![(Bind::Forward, Bind::Jump), (Bind::Warp, Bind::Engage)]
    );
    assert!(conflict_line(&s.controls.keys, &KeyLabels::default()).ends_with(", and 1 more"));
}

/// The view key is used on foot and in the ship, so it conflicts with both groups.
#[test]
fn the_view_key_conflicts_with_both_groups() {
    let mut s = Settings::default();
    set_key(&mut s, Bind::View, KeyCode::Space);
    let found = conflicts(&s.controls.keys);
    assert_eq!(
        found,
        vec![(Bind::Jump, Bind::View), (Bind::Up, Bind::View)]
    );
    set_key(&mut s, Bind::View, KeyCode::Tab);
    assert_eq!(
        conflicts(&s.controls.keys),
        vec![(Bind::View, Bind::Computer)]
    );
}

/// No row binds a key to use things: the right mouse button uses them, as in Minecraft, so the
/// controls show no dead binding for it. A file that still binds the old interact key loads, and
/// keeps its other ship keys.
#[test]
fn no_row_binds_a_use_key() {
    let all: Vec<Bind> = Bind::FOOT.into_iter().chain(Bind::SHIP).collect();
    let named = |bind: &Bind| {
        let label = bind.label().to_lowercase();
        label.contains("interact") || label.contains("board,")
    };
    assert!(!all.iter().any(named));
    let toml = toml::to_string(&ShipKeys::default()).unwrap();
    assert!(!toml.contains("board"), "{toml}");
    let old = "[controls.keys.ship]\nboard = \"KeyF\"\nwarp = \"KeyK\"\n";
    let keys = toml::from_str::<Settings>(old).unwrap().controls.keys;
    assert_eq!(keys.ship.warp, KeyCode::KeyK);
}

/// Every action reads and writes its own key, and the 15 ship keys all have a row.
#[test]
fn every_action_has_its_own_key() {
    let all: Vec<Bind> = Bind::FOOT.into_iter().chain(Bind::SHIP).collect();
    let mut s = Settings::default();
    for (index, bind) in all.iter().enumerate() {
        let key = [KeyCode::F1, KeyCode::F2, KeyCode::F3][index % 3];
        set_key(&mut s, *bind, key);
        assert_eq!(bind.key(&s.controls.keys), key, "{bind:?}");
        assert_eq!(
            display(&s, Field::Key(*bind)),
            super::names::short(&KeyLabels::default().label(key))
        );
        set_key(&mut s, *bind, KeyCode::F12);
    }
    let ship = s.controls.keys.ship;
    let twelve = ShipKeys {
        throttle_up: KeyCode::F12,
        ..ship
    };
    assert_eq!(ship, twelve);
    assert_eq!(toml::to_string(&ship).unwrap().matches("F12").count(), 15);
    assert_eq!(
        (s.controls.keys.computer, s.controls.keys.engage),
        (KeyCode::F12, KeyCode::F12)
    );
    assert_eq!(KeyLabels::default().label(KeyCode::ShiftLeft), "Left Shift");
}

/// The map and waypoint keys are rows on foot and in the ship, and clash with keys of both. The
/// turn keys also turn the wingsuit, so a map key on Q clashes with them in both groups, and on
/// foot with the drop, which is on Q too.
#[test]
fn the_map_and_waypoint_keys_conflict_in_both_groups() {
    assert!(Bind::FOOT.contains(&Bind::Map) && Bind::SHIP.contains(&Bind::Waypoint));
    let mut s = Settings::default();
    set_key(&mut s, Bind::Waypoint, KeyCode::KeyM);
    assert_eq!(
        conflicts(&s.controls.keys),
        vec![(Bind::Map, Bind::Waypoint), (Bind::Map, Bind::Waypoint)]
    );
    set_key(&mut s, Bind::Map, KeyCode::KeyQ);
    assert_eq!(
        conflicts(&s.controls.keys),
        vec![
            (Bind::YawLeft, Bind::Map),
            (Bind::Map, Bind::Drop),
            (Bind::YawLeft, Bind::Map)
        ]
    );
}

/// The field guide key is a row on foot only, on K by default and in files written before it
/// existed, and it clashes with another key on foot but never with a key of the ship.
#[test]
fn the_field_guide_key_conflicts_on_foot_only() {
    assert!(Bind::FOOT.contains(&Bind::Guide) && !Bind::SHIP.contains(&Bind::Guide));
    let old = "[controls.keys]\nmap = \"KeyM\"\nwaypoint = \"KeyB\"\n";
    let keys = toml::from_str::<Settings>(old).unwrap().controls.keys;
    assert_eq!(keys.guide, KeyCode::KeyK);
    let mut s = Settings::default();
    set_key(&mut s, Bind::Guide, KeyCode::KeyM);
    assert_eq!(conflicts(&s.controls.keys), vec![(Bind::Map, Bind::Guide)]);
    set_key(&mut s, Bind::Guide, KeyCode::KeyZ);
    assert_eq!(conflicts(&s.controls.keys), Vec::new());
}
