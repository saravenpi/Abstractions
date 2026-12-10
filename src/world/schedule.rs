//! The wiring of the world into the app: its resources and messages, its screen hooks, and the
//! systems that stream the planet, in the order they run.

use bevy::prelude::*;

use super::enter::follow_body;
use super::{
    Meter, Planet, begin_world, calendar, chunks, digs, end_world, meter, prefetch, reserve, rocks,
    sea, streaming, trees,
};
use crate::screens::Screen;
use crate::ship::ShipSet;
use crate::space::FrameSet;

/// Registers the resources, the messages and the plugins of the world's parts.
pub(super) fn resources(app: &mut App) {
    app.add_plugins((sea::plugin, calendar::plugin))
        .init_resource::<chunks::Chunks>()
        .init_resource::<chunks::Budget>()
        .init_resource::<chunks::Calm>()
        .insert_resource(chunks::Reach::of(None))
        .init_resource::<Meter>()
        .init_resource::<prefetch::Prefetch>()
        .add_systems(
            Update,
            prefetch::warm.run_if(resource_changed::<prefetch::Prefetch>),
        )
        .init_resource::<rocks::Taken>()
        .add_message::<rocks::RockTaken>()
        .init_resource::<trees::Felled>()
        .add_message::<trees::TreeChopped>()
        .init_resource::<digs::Digs>()
        .add_message::<digs::TerrainDug>();
}

/// Sets up the chunk assets at start, and loads the saved rocks, trees and digs and begins the
/// world when the loading screen opens.
pub(super) fn loading(app: &mut App) {
    app.add_systems(Startup, chunks::setup_assets).add_systems(
        OnEnter(Screen::Loading),
        (
            (rocks::load, trees::load, digs::load),
            begin_world,
            sea::spawn_sea,
        )
            .chain(),
    );
}

/// Saves the rocks, trees and digs when they change, and drops the world on the title screen.
pub(super) fn stores(app: &mut App) {
    app.add_systems(
        Update,
        (
            rocks::store.run_if(resource_changed::<rocks::Taken>),
            trees::store.run_if(resource_changed::<trees::Felled>),
            digs::store.run_if(resource_changed::<digs::Digs>),
        ),
    )
    .add_systems(OnEnter(Screen::Title), end_world);
}

/// Registers the systems that note and mend the chunks as rocks, trees and digs change.
pub(super) fn edits(app: &mut App) {
    app.add_systems(
        Update,
        (
            chunks::note.run_if(on_message::<rocks::RockTaken>),
            chunks::note_trees.run_if(on_message::<trees::TreeChopped>),
            chunks::mend_digs.run_if(on_message::<digs::TerrainDug>),
            chunks::mend.run_if(chunks::mending),
        )
            .chain()
            .after(chunks::refine)
            .run_if(streaming),
    );
}

/// Registers the streaming chain: the planet and face under the focus, the quadtree, the detail
/// chunks, what is drawn, and the poses, in that order.
///
/// A new game is not ready before the home base is found and built and the frame after, in which
/// the player wakes there: the ground that must be solid is the ground of the base, and the floor
/// of its habitat the robot wakes on.
pub(super) fn stream_systems(app: &mut App) {
    let ready = chunks::mark_ready.run_if(crate::home::ready);
    let planet = (
        (meter::start, chunks::set_budget, chunks::follow_setting),
        follow_body,
        reserve::keep_base,
        chunks::change_planet.run_if(resource_exists_and_changed::<Planet>),
        meter::lap::<0>,
    );
    app.add_systems(
        Update,
        (
            planet.chain(),
            (chunks::follow_face, meter::lap::<1>).chain(),
            (chunks::watch_far, meter::lap::<2>).chain(),
            (chunks::grow.run_if(reserve::settled), meter::lap::<3>).chain(),
            (chunks::stream.run_if(reserve::settled), meter::lap::<4>).chain(),
            (chunks::collect, meter::lap::<5>).chain(),
            (chunks::refine, meter::lap::<6>).chain(),
            (chunks::show, chunks::morph).chain(),
            (chunks::horizon, chunks::watch_calm).chain(),
            meter::lap::<7>,
            (ready, chunks::place.run_if(chunks::due), meter::lap::<8>).chain(),
            (sea::follow_focus, meter::lap::<9>).chain(),
        )
            .chain()
            .after(ShipSet::Place)
            .run_if(streaming),
    );
    place_after_moor(app);
}

/// Places the chunks after the ship has moored, and before the frame syncs.
fn place_after_moor(app: &mut App) {
    app.add_systems(
        PostUpdate,
        chunks::place
            .after(ShipSet::Moor)
            .before(FrameSet::Sync)
            .run_if(streaming.and_then(chunks::due)),
    );
}
