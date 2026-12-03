//! Tests of who carries a strip and of the mark of the lock-on: only the animal aimed at, fought or
//! locked on to is named, never a boss, and the mark shows while an animal is locked and hides
//! once the lock lets go.

use bevy::prelude::*;

use super::lock_mark::{LockMark, Marker, put, spot};
use super::pick::named;
use super::{clear, layer};

/// Returns the entity of index `n`.
fn animal(n: u32) -> Entity {
    Entity::from_raw_u32(n + 1).expect("a valid index")
}

/// The animal aimed at, the one fought and the one locked on to carry a strip; any other animal
/// in view does not, and a boss does not even while it is fought or locked.
#[test]
fn labels_show_only_for_the_animal_aimed_at_or_fought() {
    let (aimed, fought, locked, other) = (animal(0), animal(1), animal(2), animal(3));
    let aims = [Some(aimed), Some(fought), Some(locked)];
    assert!(named(aimed, false, aims));
    assert!(named(fought, false, aims));
    assert!(named(locked, false, aims));
    assert!(!named(other, false, aims));
    assert!(!named(other, false, [None; 3]));
    assert!(
        !named(fought, true, aims),
        "a boss is named once, at the top"
    );
}

/// The place the mark of the lock-on is written to, this frame.
#[derive(Resource, Default)]
struct At(Option<(f32, f32)>);

/// Writes the mark from [`At`], as the strips do.
fn mark(at: Res<At>, mut marker: Marker) {
    put(&mut marker, at.0);
}

/// Returns the display of the mark after a frame with the mark at `at`.
fn shown_at(app: &mut App, at: Option<(f32, f32)>) -> Display {
    app.world_mut().resource_mut::<At>().0 = at;
    app.update();
    let world = app.world_mut();
    let mut nodes = world.query_filtered::<&Node, With<LockMark>>();
    let mut displays = nodes.iter(world).map(|node| node.display);
    let display = displays.next().expect("one mark of the lock-on");
    assert!(displays.next().is_none(), "one mark only");
    display
}

/// The layer holds one mark, shown over the locked animal while it is locked, and hidden once
/// nothing is locked.
#[test]
fn the_lock_mark_shows_while_locked() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<At>()
        .add_systems(Update, mark);
    app.world_mut().spawn(layer());
    let screen = Vec2::new(1280.0, 720.0);
    let at = spot(Vec2::new(900.0, 300.0), screen, clear(1.0));
    assert_eq!(shown_at(&mut app, Some(at)), Display::Flex);
    assert_eq!(shown_at(&mut app, None), Display::None);
}
