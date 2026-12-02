//! What a body wears, in a headless run: each piece hangs on the segments it covers, the pack
//! dresses the body of this machine, the wire bytes come back, and a seat hides the backpack.

use bevy::prelude::*;

use super::app::{Forced, count, world};
use super::scene;
use crate::avatar::animate::Bone;
use crate::avatar::outfit::{Outfit, Piece, Plating, Wear};
use crate::avatar::rig::Seg;
use crate::avatar::{Avatar, Mode};
use crate::craft::Pack;
use crate::craft::armor::ArmorSlot;
use crate::craft::matter::{Bag, Mineral, Stuff};
use crate::craft::pack::BAR_SLOTS;

/// The segments the armor of each slot hangs on, in the order of [`ArmorSlot::ALL`].
const COVERS: [&[Seg]; 4] = [
    &[Seg::Head],
    &[Seg::Torso, Seg::UpperArmL, Seg::UpperArmR],
    &[
        Seg::Pelvis,
        Seg::ThighL,
        Seg::ThighR,
        Seg::ShinL,
        Seg::ShinR,
    ],
    &[Seg::BootL, Seg::BootR],
];

/// Dresses the one body of `app` in `outfit` and runs a frame.
fn dress(app: &mut App, outfit: Outfit) {
    let mut bodies = app.world_mut().query_filtered::<Entity, With<Avatar>>();
    let body = bodies.single(app.world()).expect("one body");
    *app.world_mut().get_mut::<Outfit>(body).expect("an outfit") = outfit;
    app.update();
}

/// Returns every piece worn in `app`: what it is, the segment it is a child of, and whether its
/// mesh has triangles.
fn worn(app: &mut App) -> Vec<(Wear, Seg, bool)> {
    let mut pieces = app.world_mut().query::<(&Piece, &ChildOf, &Mesh3d)>();
    let world = app.world();
    let meshes = world.resource::<Assets<Mesh>>();
    let found = pieces.iter(world).map(|(piece, on, mesh)| {
        let seg = world.get::<Bone>(on.parent()).expect("a segment").0;
        let drawn = meshes.get(&mesh.0).is_some_and(|m| m.count_vertices() > 0);
        (piece.wear, seg, drawn)
    });
    found.collect()
}

/// Returns an outfit of basalt armor in `slots` and `bag` on the back.
fn outfit(slots: &[ArmorSlot], bag: Option<Bag>) -> Outfit {
    let plain = Plating {
        mineral: Mineral::Basalt,
        shielded: false,
    };
    let mut worn = Outfit {
        bag,
        ..Outfit::default()
    };
    for slot in slots {
        worn.armor[*slot as usize] = Some(plain);
    }
    worn
}

/// Wearing a piece spawns its meshes as children of the segments it covers and nowhere else, the
/// backpack hangs on the torso, a whole set is twelve pieces, and what is taken off is despawned.
#[test]
fn a_worn_piece_hangs_on_its_segments() {
    let (mut app, _) = world();
    assert_eq!(count::<Piece>(&mut app), 0);
    for slot in ArmorSlot::ALL {
        dress(&mut app, outfit(&[slot], None));
        let pieces = worn(&mut app);
        let covers = COVERS[slot as usize];
        assert_eq!(pieces.len(), covers.len(), "{slot:?}: {pieces:?}");
        for seg in covers {
            let hung = pieces.contains(&(Wear::Armor(slot), *seg, true));
            assert!(hung, "{slot:?} is not on {seg:?}: {pieces:?}");
        }
    }
    dress(&mut app, outfit(&[], Some(Bag::Rucksack)));
    assert_eq!(worn(&mut app), vec![(Wear::Bag, Seg::Torso, true)]);
    dress(&mut app, outfit(&ArmorSlot::ALL, Some(Bag::Expedition)));
    assert_eq!(worn(&mut app).len(), 12);
    (0..3).for_each(|_| app.update());
    assert_eq!(count::<Piece>(&mut app), 12);
    dress(&mut app, Outfit::default());
    assert_eq!(count::<Piece>(&mut app), 0);
}

/// Returns a pack whose robot wears a shielded copper chestplate and a rucksack.
fn geared() -> Pack {
    let mut pack = Pack::default();
    pack.add_armor(ArmorSlot::Chest, Mineral::Copper, true)
        .expect("a free slot");
    assert!(pack.equip_armor_from_slot(BAR_SLOTS));
    let rucksack = Stuff::Backpack(Bag::Rucksack);
    pack.add_stack(rucksack, Bag::Rucksack.material(), 1);
    assert_eq!(pack.wear_backpack(BAR_SLOTS), Ok(Bag::Rucksack));
    pack
}

/// The body of this machine wears what its pack wears: an equipped chestplate and a backpack
/// show on it, and the backpack leaves the back when it is taken off.
#[test]
fn the_pack_dresses_the_own_body() {
    let (mut app, _) = world();
    let pack = geared();
    let want = Outfit::of(&pack);
    let copper = Plating {
        mineral: Mineral::Copper,
        shielded: true,
    };
    assert_eq!(
        (want.armor[1], want.bag),
        (Some(copper), Some(Bag::Rucksack))
    );
    app.insert_resource(pack);
    app.update();
    let mut outfits = app.world_mut().query::<&Outfit>();
    assert_eq!(outfits.single(app.world()).copied().ok(), Some(want));
    let pieces = worn(&mut app);
    assert_eq!(pieces.len(), 4, "{pieces:?}");
    assert!(pieces.contains(&(Wear::Bag, Seg::Torso, true)));
    let off = app.world_mut().resource_mut::<Pack>().take_off_backpack();
    assert_eq!(off, Ok(Bag::Rucksack));
    app.update();
    let pieces = worn(&mut app);
    assert_eq!(pieces.len(), 3, "{pieces:?}");
    assert!(
        pieces
            .iter()
            .all(|piece| piece.0 == Wear::Armor(ArmorSlot::Chest))
    );
}

/// An outfit comes back from its five bytes, whatever the mineral, the shield and the backpack,
/// and bytes that name nothing read as a bare body.
#[test]
fn an_outfit_comes_back_from_its_bytes() {
    assert_eq!(Outfit::default().bytes(), [0; 5]);
    for (rank, mineral) in Mineral::ALL.into_iter().enumerate() {
        let shielded = rank % 2 == 0;
        let mut sent = Outfit {
            bag: Bag::ALL.get(rank % 4).copied(),
            ..Outfit::default()
        };
        sent.armor[rank % 4] = Some(Plating { mineral, shielded });
        sent.armor[(rank + 1) % 4] = Some(Plating {
            mineral: Mineral::Basalt,
            shielded: !shielded,
        });
        assert_eq!(Outfit::from_bytes(sent.bytes()), sent, "{mineral:?}");
    }
    assert_eq!(Outfit::from_bytes([25, 0x80, 200, 0, 9]), Outfit::default());
}

/// A body seated in a ship shows no backpack, where the backrest of the seat is, and wears it
/// again once it stands.
#[test]
fn a_seat_hides_the_backpack() {
    let (mut app, _) = world();
    dress(&mut app, outfit(&[ArmorSlot::Chest], Some(Bag::Satchel)));
    let shown = |app: &mut App| {
        let mut pieces = app.world_mut().query::<(&Piece, &Visibility)>();
        let all = pieces.iter(app.world());
        let bags = all.filter(|(piece, _)| piece.wear == Wear::Bag);
        bags.map(|(_, shown)| *shown).collect::<Vec<_>>()
    };
    assert_eq!(shown(&mut app), vec![Visibility::Inherited]);
    app.insert_resource(Forced(scene(Mode::Seated, 0.0)));
    (0..2).for_each(|_| app.update());
    assert_eq!(shown(&mut app), vec![Visibility::Hidden]);
    app.insert_resource(Forced(scene(Mode::Idle, 0.0)));
    (0..2).for_each(|_| app.update());
    assert_eq!(shown(&mut app), vec![Visibility::Inherited]);
}
