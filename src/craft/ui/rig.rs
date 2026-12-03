//! The rig of the tests of the pointer on the pack screen: a pack with 40 planks and 10 logs,
//! the systems that read the mouse on its cells, and the clicks and readings the tests share,
//! the cells of a screen and the pictures they show among them.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bench::{Bench, Held};
use super::drag::{Over, Pointed, Spot};
use super::point::pointed;
use super::render3d::Preview3d;
use super::send::let_go;
use crate::audio::AudioCue;
use crate::craft::ground::Shed;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::craft::stage::in_grid;

/// The first grid slot, with 40 planks.
pub const PLANKS: usize = BAR_SLOTS;

/// The second grid slot, with 10 logs.
pub const LOGS: usize = BAR_SLOTS + 1;

/// An empty grid slot.
pub const FREE: usize = BAR_SLOTS + 5;

/// Returns an app whose pack holds 40 planks and 10 logs, with what the pointer of the pack
/// screen reads.
pub fn app() -> App {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 10);
    in_grid(&mut pack);
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(pack)
        .init_resource::<Bench>()
        .init_resource::<Shed>()
        .init_resource::<Over>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<Pointed>()
        .add_message::<AudioCue>()
        .add_systems(Update, (let_go, pointed).chain());
    app
}

/// Clicks slot `at` of the pack with the left or the `right` button, over that slot.
pub fn click(app: &mut App, at: usize, right: bool) {
    app.world_mut().resource_mut::<Over>().0 = Some(Spot::Pack(at));
    let at = Spot::Pack(at);
    app.world_mut().write_message(Pointed::Click { at, right });
    app.update();
}

/// Returns how many units slot `at` of the pack holds, or 0.
pub fn units(app: &App, at: usize) -> u16 {
    let pack = app.world().resource::<Pack>();
    pack.grid[at].map_or(0, |entry| entry.units())
}

/// Returns what the pointer holds.
pub fn held(app: &App) -> Option<Held> {
    app.world().resource::<Bench>().held
}

/// Returns the slots of the pack.
pub fn grid(app: &App) -> Vec<Option<SlotEntry>> {
    app.world().resource::<Pack>().grid.clone()
}

/// Returns every cell of the screens, its entity and its spot, in a fixed order.
pub fn cells(app: &mut App) -> Vec<(Entity, Spot)> {
    let world = app.world_mut();
    let mut found: Vec<_> = world
        .query::<(Entity, &Spot)>()
        .iter(world)
        .map(|(e, s)| (e, *s))
        .collect();
    found.sort_by_key(|(entity, _)| *entity);
    found
}

/// Returns how many pictures the cells show, and whether every one of them is set, kept in the
/// assets and drawn opaque.
pub fn pictures(app: &mut App) -> (usize, bool) {
    let world = app.world_mut();
    let mut previews = world.query_filtered::<&ImageNode, With<Preview3d>>();
    let images: Vec<_> = previews
        .iter(world)
        .map(|image| (image.image.id(), image.color))
        .collect();
    let assets = world.resource::<Assets<Image>>();
    let shown = images
        .iter()
        .all(|(id, color)| assets.contains(*id) && *color == Color::WHITE);
    (images.len(), shown)
}
