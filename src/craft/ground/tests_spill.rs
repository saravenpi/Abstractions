//! Tests of a break that spills on the ground: the ore of a dig is a heap of its mineral, laid on
//! the ground rather than stowed, and two breaks at one place join one heap.

use abstractions_net::wire::HEAP;
use bevy::math::DVec3;

use super::{Ground, Thing, lying};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::{Pack, rubble};
use crate::craft::stage::earth;
use crate::universe::BodyId;

/// Two digs of two chunks of copper each lay one heap of four units of copper on the ground, and the
/// pack gets nothing until the robot takes it.
#[test]
fn ore_laid_as_heap() {
    let unit = Stuff::Mineral(Mineral::Copper).unit_mass();
    let stack = rubble(Mineral::Copper, 2.0 * unit);
    assert_eq!(stack.stuff, Stuff::Mineral(Mineral::Copper));
    assert!((stack.mass - 2.0 * unit).abs() < 1e-6);
    let (mut ground, mut pack) = (Ground::default(), Pack::default());
    let at = (BodyId::default(), DVec3::new(0.0, 6_400_000.0, 0.0));
    for _ in 0..2 {
        let thing = Thing::Heap(stack);
        let record = lying(&thing, at, &earth(), 50.0).expect("a heap");
        assert_eq!(record.kind, HEAP);
        assert_eq!(ground.put(record, thing, &mut pack), None);
    }
    assert_eq!(ground.pile.lying.len(), 1);
    assert!((ground.pile.lying[0].mass - 4.0 * unit).abs() < 1e-4);
    assert!(pack.stacks.is_empty());
}
