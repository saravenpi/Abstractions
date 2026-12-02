//! Tests of crediting a world saved before the journey: what its file proves is counted, a new
//! world proves nothing, and a world on a server credits only what is the player's own.

use abstractions_net::chest::{Chests, PlaceableKind, PlacedProp};
use bevy::prelude::*;

use super::credit::{credit, recount};
use super::rig::{app, home, level, moon, neighbour};
use crate::computer::Atlas;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::saves::{ActiveWorld, Pin, WorldEntry, WorldSave};
use crate::universe::Universe;

/// Returns a prop of `kind` on the home planet.
fn prop(id: u64, kind: PlaceableKind) -> PlacedProp {
    PlacedProp {
        id,
        body: home(),
        dir: [0.0, 1.0, 0.0],
        yaw: 0.0,
        kind,
        slots: Vec::new(),
    }
}

/// Returns a world played for an hour before the journey: the player walked on the home
/// planet, its moon and a neighbour planet, built a workbench and a torch, and dropped a pin.
fn old() -> WorldSave {
    let mut atlas = Atlas::new(&Universe::new(3));
    atlas.walked.extend([moon(), neighbour()]);
    atlas.bodies.extend([moon(), neighbour()]);
    WorldSave {
        seed: 3,
        play_seconds: 3600.0,
        atlas: Some(atlas),
        marks: vec![Pin::default()],
        chests: Chests::new(vec![
            prop(1, PlaceableKind::Workbench),
            prop(2, PlaceableKind::Torch),
        ]),
        ..WorldSave::default()
    }
}

/// Returns the journey `save` is credited with, on this machine or on a server.
fn credited(save: &WorldSave, remote: bool) -> Progress {
    let mut progress = Progress::default();
    credit(save, remote, &mut progress);
    progress
}

/// A world that was never played proves nothing.
#[test]
fn a_new_world_proves_nothing() {
    let new = WorldSave {
        atlas: Some(Atlas::new(&Universe::new(3))),
        ..WorldSave::default()
    };
    let progress = credited(&new, false);
    assert!(progress.counts.values().all(|level| *level <= 1));
    assert_eq!(progress.level(Deed::Woke), 0);
    assert_eq!(progress.level(Deed::Liftoff), 0);
    assert_eq!(progress.level(Deed::Worlds), 1);
}

/// An old world is credited with its travels, its props and its pin.
#[test]
fn an_old_world_is_credited_with_what_it_proves() {
    let progress = credited(&old(), false);
    for deed in [Deed::Woke, Deed::Pin, Deed::Bench, Deed::Torch] {
        assert_eq!(progress.level(deed), 1, "{deed:?}");
    }
    for deed in [Deed::Boarded, Deed::Liftoff, Deed::Space, Deed::Moon] {
        assert_eq!(progress.level(deed), 1, "{deed:?}");
    }
    assert_eq!(progress.level(Deed::Planet), 1);
    assert_eq!(progress.level(Deed::Worlds), 3);
    assert_eq!(progress.level(Deed::Chest), 0);
    assert_eq!(progress.level(Deed::Star), 0);
    assert!(progress.done.is_empty(), "crediting raises deeds only");
}

/// A second star in the atlas proves the warp and the star.
#[test]
fn another_star_proves_the_warp() {
    let mut save = old();
    let mut far = home().star;
    far.sector += IVec3::X;
    save.atlas.as_mut().expect("an atlas").systems.push(far);
    let progress = credited(&save, false);
    assert_eq!(
        (progress.level(Deed::Warp), progress.level(Deed::Star)),
        (1, 1)
    );
}

/// On a server the atlas and the props are everyone's: only the pins and the time played,
/// which are the player's own, are credited.
#[test]
fn a_server_world_credits_only_what_is_the_players() {
    let progress = credited(&old(), true);
    assert_eq!(
        (progress.level(Deed::Woke), progress.level(Deed::Pin)),
        (1, 1)
    );
    assert_eq!(progress.level(Deed::Bench), 0);
    assert_eq!(progress.level(Deed::Worlds), 0);
    assert_eq!(progress.level(Deed::Liftoff), 0);
}

/// The system credits a world whose file holds no journey, and leaves alone one that has one.
#[test]
fn only_a_world_without_a_journey_is_credited() {
    let entry = |save: WorldSave| WorldEntry {
        id: "old".to_string(),
        save,
    };
    let mut app = app();
    app.insert_resource(ActiveWorld(entry(old())))
        .add_systems(Update, recount);
    app.update();
    assert_eq!(level(&app, Deed::Worlds), 3);
    let kept = WorldSave {
        journey: crate::journey::save::kept(&Progress::default()),
        ..old()
    };
    let mut app = self::app();
    app.insert_resource(ActiveWorld(entry(kept)))
        .add_systems(Update, recount);
    app.update();
    assert_eq!(level(&app, Deed::Worlds), 0);
}
