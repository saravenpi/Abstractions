//! Tests that a move on the chest screen keeps its cells: the grids of the chest and of the pack
//! keep the same entities, and every picture they show stays set and opaque in the frame of the
//! move. A slot of the chest names its item under the pointer, and a hotbar slot of the pack shows
//! its key.

use abstractions_net::chest::PlaceableKind as NetKind;
use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use super::ui::{ChestHolder, ChestPress};
use super::{ChestCursor, ChestWorld, OpenChest, codec, ui, ui_keep, ui_ops};
use crate::craft::build::Place;
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};
use crate::craft::ui::drag::Spot;
use crate::craft::ui::render3d::paint_previews;
use crate::craft::ui::rig::{cells, pictures};
use crate::universe::BodyId;

/// Returns an app with an open empty chest, a pack of 40 planks and 10 logs, and the systems
/// that draw the chest screen and paint its pictures.
fn app() -> App {
    let mut world = ChestWorld::default();
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest);
    let open = OpenChest {
        id: Some(placed.expect("a chest").id),
        selected: None,
    };
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 10);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .insert_resource(world)
        .insert_resource(pack)
        .insert_resource(open)
        .add_systems(
            Update,
            (ui::paint, ui_keep::restyle, paint_previews).chain(),
        );
    for holder in [
        ChestHolder::ChestGrid,
        ChestHolder::PackGrid,
        ChestHolder::Hotbar,
    ] {
        app.world_mut().spawn((holder, Node::default()));
    }
    app.update();
    app
}

/// Sends the stack at `from` across with a Shift click.
fn send(app: &mut App, from: ChestCursor) {
    app.world_mut()
        .resource_scope(|world, mut chests: Mut<ChestWorld>| {
            world.resource_scope(|world, mut pack: Mut<Pack>| {
                let mut open = world.resource_mut::<OpenChest>();
                ui_ops::click_slot(&mut chests, &mut pack, &mut open, from, true);
            });
        });
    app.update();
}

/// Storing the planks in the chest and taking them back keeps every cell and shows both
/// pictures in the frame of each move.
#[test]
fn a_move_keeps_the_cells_and_their_pictures() {
    let mut app = app();
    let before = cells(&mut app);
    assert_eq!(pictures(&mut app), (2, true));
    for from in [ChestCursor::Pack(BAR_SLOTS), ChestCursor::Chest(0)] {
        send(&mut app, from);
        assert_eq!(cells(&mut app), before, "the same cells after {from:?}");
        assert_eq!(pictures(&mut app), (2, true), "pictures after {from:?}");
    }
}

/// A slot of the chest names what it holds in its tooltip, as the pack names it, with a capital:
/// 40 planks read "Wood plank x40", and an empty slot names nothing.
#[test]
fn a_chest_slot_names_its_item() {
    let mut world = ChestWorld::default();
    let mut prop = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest)
        .expect("a chest");
    let planks = SlotEntry::Stack {
        stuff: Stuff::Wood(WoodKind::Plank),
        material: WoodKind::Plank.material(),
        count: 40,
    };
    prop.slots[0] = codec::encode_slot(&planks, &Pack::default());
    let (pack, place) = (
        Pack::default(),
        Place {
            gravity: 9.81,
            air: 1.225,
        },
    );
    let seen = (Some(&prop), &pack, &place, None);
    let full = ui_keep::drawn(Spot::Chest(0), seen).face.tip;
    assert!(full.starts_with("Wood plank x40"), "{full}");
    assert_eq!(ui_keep::drawn(Spot::Chest(1), seen).face.tip, "");
}

/// On the chest screen a hotbar slot of the pack shows its number key and the held one the
/// accent bar along its foot, as on the pack screen; a storage slot shows neither.
#[test]
fn hotbar_slots_show_their_keys_on_the_chest_screen() {
    let mut pack = Pack::default();
    pack.bar.held = 2;
    let place = Place {
        gravity: 9.81,
        air: 1.225,
    };
    let face = |idx: usize| ui_keep::drawn(Spot::Pack(idx), (None, &pack, &place, None)).face;
    assert_eq!((face(0).number, face(0).mark), (Some(0), false));
    assert_eq!((face(2).number, face(2).mark), (Some(2), true));
    let stored = face(BAR_SLOTS);
    assert_eq!((stored.number, stored.mark), (None, false));
}

/// The details of the first stack of the pack, chosen, offer To chest and Split; with nothing chosen they
/// offer neither and say how to choose.
#[test]
fn the_details_offer_send_and_split_for_a_chosen_stack() {
    let mut app = app();
    app.world_mut()
        .spawn((ChestHolder::Detail, Node::default()));
    let presses = |app: &mut App| {
        let world = app.world_mut();
        let mut found = world.query::<&ChestPress>();
        found.iter(world).copied().collect::<Vec<_>>()
    };
    app.update();
    assert!(presses(&mut app).is_empty());
    let grid = &app.world().resource::<Pack>().grid;
    let at = grid.iter().position(Option::is_some).expect("the planks");
    app.world_mut().resource_mut::<OpenChest>().selected = Some(ChestCursor::Pack(at));
    app.update();
    let shown = presses(&mut app);
    assert!(shown.contains(&ChestPress::Send), "{shown:?}");
    assert!(shown.contains(&ChestPress::Split), "{shown:?}");
}
