//! Unit tests for placed chests, torches, codec round-trips, dual-grid UI ops, and world save
//! persistence. Breaking is tested in `tests_break`, the workbench in `tests_station`.

use abstractions_net::chest::PlaceableKind as NetKind;
use abstractions_net::wire::ChestAct;

use super::place::place_prop;
use super::{ChestCursor, ChestWorld, OpenChest, codec, ui_ops};
use crate::craft::build::{Intent, solve};
use crate::craft::gun::GunKind;
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::{Pack, SlotEntry};
use crate::craft::stage::{earth, in_grid, pack};
use crate::saves::WorldSave;
use crate::universe::BodyId;

/// Returns a stack of `count` placeable props of `kind`, as the pack holds it.
fn placeable(kind: PlaceableKind, count: u16) -> SlotEntry {
    SlotEntry::Stack {
        stuff: Stuff::Placeable(kind),
        material: kind.material(),
        count,
    }
}

/// Places the prop held in `inv` on the home body of `world`, at `dir` turned by `yaw`.
fn place(inv: &mut Pack, world: &mut ChestWorld, dir: [f32; 3], yaw: f32) -> Option<PlaceableKind> {
    place_prop(inv, world, BodyId::default(), dir, yaw)
}

/// Places an empty chest in `world` and returns its id.
fn chest(world: &mut ChestWorld) -> u64 {
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest);
    placed.expect("chest").id
}

/// Returns the counts in the first two slots of chest `id`.
fn first_two(world: &ChestWorld, id: u64) -> (Option<u16>, Option<u16>) {
    let prop = world.chests.find(id).expect("chest");
    let count = |slot: usize| prop.slots[slot].as_ref().map(|i| i.count);
    (count(0), count(1))
}

/// Places a local chest and a remote torch, verifying pack consumption and ask queueing.
#[test]
fn place_chest_and_torch() {
    let mut inv = Pack::default();
    inv.grid[0] = Some(placeable(PlaceableKind::Chest, 2));
    inv.grid[1] = Some(placeable(PlaceableKind::Torch, 1));
    inv.sync_views();
    let mut world = ChestWorld::default();
    assert_eq!(
        place(&mut inv, &mut world, [0.0, 1.0, 0.0], 0.5),
        Some(PlaceableKind::Chest)
    );
    assert_eq!(
        (world.chests.props.len(), world.chests.props[0].kind),
        (1, NetKind::Chest)
    );
    assert_eq!(inv.count_of(&Stuff::Placeable(PlaceableKind::Chest)), 1);
    world.remote = true;
    inv.bar.held = 1;
    assert_eq!(
        place(&mut inv, &mut world, [1.0, 0.0, 0.0], 1.2),
        Some(PlaceableKind::Torch)
    );
    assert!(matches!(
        world.asks.as_slice(),
        [ChestAct::Place {
            kind: NetKind::Torch,
            ..
        }]
    ));
}

/// Round-trips stack, tool, and firearm slots through [`codec`] and validates 3D previews.
#[test]
fn codec_round_trip() {
    let mut src = pack();
    let stock = src.stock();
    let props = solve(Intent::Cut, &stock, &earth()).expect("cut proposals");
    let tool_id = src.make(&props.lightest, &stock).expect("tool crafted");
    let gun_id = src
        .keep_gun(GunKind::FlintlockPistol, Mineral::Flint)
        .expect("gun crafted");
    let entries = [
        SlotEntry::Stack {
            stuff: Stuff::Wood(WoodKind::Plank),
            material: WoodKind::Plank.material(),
            count: 12,
        },
        SlotEntry::Tool(tool_id),
        SlotEntry::Gun(gun_id),
    ];
    let mut dst = Pack::default();
    for entry in entries {
        let encoded = codec::encode_slot(&entry, &src).expect("encoded");
        assert!(codec::preview(&encoded).is_some());
        let decoded = codec::decode_to_pack(&encoded, &mut dst).expect("decoded");
        assert_eq!(
            encoded,
            codec::encode_slot(&decoded, &dst).expect("re-encoded")
        );
    }
}

/// Exercises Shift-transfer, left-click merge, right-click split, quick-stack, and sort.
#[test]
fn transfer_split_quick_stack_sort() {
    let mut world = ChestWorld::default();
    let id = chest(&mut world);
    let mut inv = Pack::default();
    let plank = Stuff::Wood(WoodKind::Plank);
    inv.add_stack(plank, WoodKind::Plank.material(), 40);
    let mut open = OpenChest {
        id: Some(id),
        ..Default::default()
    };
    assert!(ui_ops::click_slot(
        &mut world,
        &mut inv,
        &mut open,
        ChestCursor::Pack(0),
        true
    ));
    assert_eq!(inv.count_of(&plank), 0);
    assert!(ui_ops::split_slot(
        &mut world,
        &mut inv,
        &mut open,
        ChestCursor::Chest(0)
    ));
    assert_eq!(first_two(&world, id), (Some(20), Some(20)));
    inv.add_stack(plank, WoodKind::Plank.material(), 30);
    in_grid(&mut inv);
    assert!(ui_ops::quick_stack_all(&mut world, &mut inv, id));
    assert_eq!(inv.count_of(&plank), 0);
    world.emit(ChestAct::Sort { id });
    assert_eq!(first_two(&world, id), (Some(64), Some(6)));
}

/// [`WorldSave`] with placed chests and torches round-trips through TOML unchanged.
#[test]
fn world_save_round_trip() {
    let mut save = WorldSave::default();
    let chest = save
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.75, NetKind::Chest)
        .expect("chest");
    let _ = save
        .chests
        .place(BodyId::default(), [1.0, 0.0, 0.0], 1.5, NetKind::Torch)
        .expect("torch");
    let inv = Pack::default();
    let entry = SlotEntry::Stack {
        stuff: Stuff::Mineral(Mineral::Copper),
        material: Mineral::Copper.material(),
        count: 8,
    };
    let item = codec::encode_slot(&entry, &inv).expect("encoded");
    assert!(save.chests.set_slot(chest.id, 3, Some(item)));
    let text = toml::to_string(&save).expect("serialize");
    let back: WorldSave = toml::from_str(&text).expect("deserialize");
    assert_eq!(back.chests, save.chests);
}
