//! Tests of keeping the journey: it goes through a world file and comes back the same, a file
//! from before the journey loads with nothing unlocked, a world on a server keeps the journey
//! in a file of this machine, and loading a world reads the right one.

use std::fs;
use std::path::PathBuf;

use bevy::prelude::*;

use super::deed::Deed;
use super::keep::{Recount, load, settle, store};
use super::progress::Progress;
use super::save::{kept, read, remote_path, saved, write};
use crate::saves::{ActiveWorld, SAVE_VERSION, SaveDir, Unsaved, WorldEntry, WorldSave};
use crate::universe::Universe;

/// Returns a journey with achievements, a skipped step, counts and worlds walked on.
fn journey() -> Progress {
    let mut progress = Progress::default();
    progress.done.extend(["awake", "journey"].map(String::from));
    progress.skipped.insert("hold_tool".to_string());
    progress.raise(Deed::Cuts, 7);
    progress.raise(Deed::Stone, 3);
    let home = Universe::new(3).home();
    progress.walk(home, home);
    progress.walk(crate::universe::BodyId { moon: 1, ..home }, home);
    progress
}

/// Returns an empty unique folder for the worlds of one test.
fn scratch(tag: &str) -> PathBuf {
    let name = format!("abstractions-journey-{tag}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    dir.join("worlds")
}

/// Returns an app that loads and keeps the journey of the world `save`.
fn app(save: WorldSave) -> App {
    let mut app = App::new();
    let entry = WorldEntry {
        id: "isle".to_string(),
        save,
    };
    app.init_resource::<Progress>()
        .init_resource::<Recount>()
        .insert_resource(ActiveWorld(entry))
        .add_systems(
            Update,
            (
                load.run_if(resource_added::<ActiveWorld>),
                store.run_if(resource_changed::<Progress>),
                settle,
            )
                .chain(),
        );
    app
}

/// A journey written into a world file and read back from its text is the same journey, and
/// the version of the file did not move.
#[test]
fn a_journey_survives_a_world_file() {
    let save = WorldSave {
        journey: kept(&journey()),
        ..WorldSave::default()
    };
    let text = toml::to_string(&save).expect("the world writes");
    let back: WorldSave = toml::from_str(&text).expect("the world reads");
    assert_eq!(saved(&back), Some(journey()));
    assert_eq!(back.version, SAVE_VERSION);
    assert_eq!(SAVE_VERSION, 3);
}

/// A world file from before the journey has no journey table: it loads, and its journey is
/// empty.
#[test]
fn an_old_world_file_loads_without_a_journey() {
    let text = toml::to_string(&WorldSave::default()).expect("the world writes");
    assert!(!text.contains("journey"), "an empty journey is not written");
    let old: WorldSave = toml::from_str(&text).expect("an old world reads");
    assert_eq!(saved(&old), None);
    let mut app = app(old);
    app.update();
    assert_eq!(*app.world().resource::<Progress>(), Progress::default());
}

/// A journey table that does not read is dropped and never stops the world from loading.
#[test]
fn a_broken_journey_does_not_stop_a_load() {
    let text = "name = \"Isle\"\nseed = 3\njourney = \"what\"\n";
    let odd: WorldSave = toml::from_str(text).expect("the world reads");
    assert_eq!(saved(&odd), None);
    let unknown = "[journey]\ndone = [\"awake\", \"gone_node\"]\nlater = 4\n";
    let newer: WorldSave = toml::from_str(unknown).expect("the world reads");
    let progress = saved(&newer).expect("a journey with an unknown field reads");
    assert!(progress.is_done("awake") && progress.is_done("gone_node"));
}

/// Loading a world reads its journey and asks for one recount; a change of the journey is
/// written back into the world, ready for the next save.
#[test]
fn loading_reads_and_changes_are_kept() {
    let save = WorldSave {
        journey: kept(&journey()),
        ..WorldSave::default()
    };
    let mut app = app(save);
    app.update();
    assert_eq!(*app.world().resource::<Progress>(), journey());
    assert!(
        !app.world().resource::<Recount>().0,
        "the recount lasts a frame"
    );
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress.done.insert("first_stone".to_string());
    app.update();
    let world = app.world().resource::<ActiveWorld>();
    let stored = saved(&world.0.save).expect("the journey is in the world");
    assert!(stored.is_done("first_stone") && stored.is_done("journey"));
}

/// The journey of a world on a server is written beside the worlds, by seed, and never into
/// the world; joining the same server again reads it back.
#[test]
fn a_server_world_keeps_the_journey_on_this_machine() {
    let dir = scratch("remote");
    let save = WorldSave {
        seed: 41,
        ..WorldSave::default()
    };
    let path = remote_path(&dir, &save);
    let folder = path.parent().expect("a folder");
    assert!(folder.ends_with("journeys") && !path.starts_with(&dir));
    assert_eq!(read(&path), None, "a server never visited has no journey");
    write(&path, &journey()).expect("the journey writes");
    assert_eq!(read(&path), Some(journey()));
    let mut app = app(save);
    app.insert_resource(Unsaved)
        .insert_resource(SaveDir(dir.clone()));
    app.update();
    assert_eq!(*app.world().resource::<Progress>(), journey());
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress.raise(Deed::Boss, 1);
    app.update();
    assert_eq!(read(&path).map(|kept| kept.level(Deed::Boss)), Some(1));
    assert_eq!(app.world().resource::<ActiveWorld>().0.save.journey, None);
    let _ = fs::remove_dir_all(dir.parent().expect("a folder"));
}
