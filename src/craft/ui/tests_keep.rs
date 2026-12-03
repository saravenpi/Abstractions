//! Tests that a move on the pack screen keeps its cells: the grid and the hotbar row keep the
//! same entities, and every picture they show stays set and opaque in the frame of the move.

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use super::bench::Bench;
use super::here::Here;
use super::keep::{pack_grid, restyle};
use super::render3d::paint_previews;
use super::rig::{FREE, PLANKS, cells, pictures};
use super::slots::slots_from_pack;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Builds the grid of the pack and the hotbar row under one node.
fn build(mut commands: Commands, (pack, bench): (Res<Pack>, Res<Bench>), here: Here) {
    let place = here.place();
    commands.spawn(Node::default()).with_children(|parent| {
        pack_grid(parent, &pack, &bench, &place);
        slots_from_pack(parent, &pack, &bench, &place);
    });
}

/// Returns an app whose pack holds 40 planks and 10 logs, its cells built, drawn again in place
/// and painted each frame.
fn app() -> App {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 10);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .insert_resource(pack)
        .init_resource::<Bench>()
        .add_systems(Startup, build)
        .add_systems(Update, (restyle, paint_previews).chain());
    app.update();
    app
}

/// Moving the planks to an empty slot, then onto the hotbar, keeps every cell and shows both
/// pictures in the frame of each move.
#[test]
fn a_move_keeps_the_cells_and_their_pictures() {
    let mut app = app();
    let before = cells(&mut app);
    assert_eq!(pictures(&mut app), (2, true));
    for (from, to) in [(PLANKS, FREE), (FREE, 0)] {
        app.world_mut().resource_mut::<Pack>().grid.swap(from, to);
        app.update();
        assert_eq!(
            cells(&mut app),
            before,
            "the same cells after {from} to {to}"
        );
        assert_eq!(
            pictures(&mut app),
            (2, true),
            "pictures after {from} to {to}"
        );
    }
}
