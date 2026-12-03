//! Tests of a break the pack cannot take: too heavy or no slot, it is refused with the reason and
//! the numbers, the prop stays where it stands, alone and in a session alike; and a pack that
//! filled up while the server settled the break puts the prop on the ground and says why.

use abstractions_net::chest::PlaceableKind as NetKind;

use super::tests_break::{CARRY, fill, placed};
use super::{ChestWorld, break_placed, spill};
use crate::craft::ground::{Shed, Thing};
use crate::craft::matter::{Mineral, PlaceableKind, Stuff};
use crate::craft::pack::{Pack, TOTAL_SLOTS};

/// Returns a pack that holds `count` flint, a quarter of a kilogram each.
fn loaded(count: u16) -> Pack {
    let mut pack = Pack::default();
    let flint = Stuff::Mineral(Mineral::Flint);
    assert_eq!(
        pack.add_stack(flint, Mineral::Flint.material(), count),
        count
    );
    pack
}

/// A chest that would take the pack over what the robot carries is refused, alone and in a
/// session, with the load and the limit in the line; it stays placed, nothing is asked of the
/// server, and the pack is left as it was.
#[test]
fn a_chest_too_heavy_to_carry_stays_and_says_why() {
    for remote in [false, true] {
        let (mut world, id) = placed(NetKind::Chest);
        fill(&mut world, id, 5);
        world.remote = remote;
        let pack = loaded(96);
        let before = pack.clone();
        let why = break_placed(id, &mut world, &pack, CARRY).expect_err("too heavy");
        let said = "Too heavy: 26.6 of 25.0 kg with the chest. Drop something first";
        assert_eq!(why, said, "remote {remote}");
        assert!(world.chests.find(id).is_some() && world.asks.is_empty());
        assert!(world.broken.is_empty() && pack == before);
        let light = loaded(80);
        assert_eq!(break_placed(id, &mut world, &light, CARRY), Ok(()));
    }
}

/// A pack with no slot for the chest refuses the break and says to free a slot.
#[test]
fn a_full_pack_keeps_the_chest_placed() {
    let (mut world, id) = placed(NetKind::Chest);
    let full = loaded(u16::try_from(TOTAL_SLOTS * 64).expect("a count"));
    let why = break_placed(id, &mut world, &full, f32::MAX).expect_err("no slot");
    assert!(why.starts_with("Pack full: no slot for the chest"), "{why}");
    assert!(world.chests.find(id).is_some() && world.broken.is_empty());
}

/// When the pack grew too heavy while the server settled the break, the chest and what it held
/// lie on the ground and the notice says why; nothing is lost.
#[test]
fn a_break_settled_over_the_limit_lies_on_the_ground() {
    let (mut world, id) = placed(NetKind::Chest);
    fill(&mut world, id, 5);
    world.remote = true;
    assert_eq!(break_placed(id, &mut world, &loaded(80), CARRY), Ok(()));
    world.broke(id, true);
    let (mut pack, mut shed) = (loaded(96), Shed::default());
    let told = spill(&mut world, &mut pack, &mut shed, CARRY).expect("a notice");
    assert!(
        told.line.starts_with("Too heavy: 26.6 of 25.0 kg"),
        "{}",
        told.line
    );
    assert!(told.line.ends_with("It lies at your feet"), "{}", told.line);
    let chest = Stuff::Placeable(PlaceableKind::Chest);
    let heap = |thing: &Thing| matches!(thing, Thing::Heap(stack) if stack.stuff == chest);
    assert_eq!(
        (shed.0.len(), shed.0.iter().filter(|t| heap(t)).count()),
        (2, 1)
    );
    assert_eq!(pack.count_of(&chest), 0);
}

/// A world with no prop of that id refuses with words.
#[test]
fn a_gone_prop_says_so() {
    let mut world = ChestWorld::default();
    let why = break_placed(7, &mut world, &Pack::default(), CARRY).expect_err("gone");
    assert_eq!(why, "Already gone");
}
