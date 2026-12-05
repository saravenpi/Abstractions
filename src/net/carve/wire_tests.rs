//! Tests of the dug ground through the wire: a peer that replays what a carve sent ends with the same
//! regions.

use abstractions_net::wire::{CLIENT_MESSAGE_MAX, CarveOp, ClientMsg, decode, encode};

use super::sync::{CarveSync, part};
use super::tests::{site, sphere};
use crate::universe::BodyId;
use crate::world::digs::Digs;
use crate::world::vox::{Mode, Op, Vox};

/// Returns `carve` as the server relays it: through the bytes of the wire and back.
fn relayed(carve: CarveOp) -> CarveOp {
    let bytes = encode(&ClientMsg::Carve(carve)).expect("a carve is small");
    match decode::<ClientMsg>(&bytes, CLIENT_MESSAGE_MAX) {
        Ok(Some((ClientMsg::Carve(back), _))) => back,
        other => panic!("no carve but {other:?}"),
    }
}

/// A peer that replays what a carve sent, op by op and footprint by footprint, through the wire, ends
/// with the same regions: a sphere inside a region, one across an edge, a filled box and a level, with
/// the footprints grown beside them. Nothing it replayed is sent back.
#[test]
fn a_peer_replays_a_carve_to_the_same_ground() {
    let (globe, key) = site();
    let (mut mine, mut theirs) = (Vox::default(), Vox::default());
    let (mut told, mut heard) = (CarveSync::default(), CarveSync::default());
    let (min, max, mode) = ([60, -90, 60], [62, -88, 62], Mode::Fill(3));
    let (centre, radius, fill) = ([100, -80, 100], 3, 2);
    let level = Op::Level {
        centre,
        radius,
        fill,
    };
    let mut bare = 0;
    for op in [
        sphere(8, 4),
        sphere(2, 24),
        Op::Box { min, max, mode },
        level,
    ] {
        mine.carve(&globe, (BodyId::default(), key), op, &Digs::default())
            .expect("far from every edge");
        for carve in told.fresh(&mine) {
            assert!(carve.valid());
            bare += usize::from(carve.op.is_none());
            heard.take(&mut theirs, &part(&relayed(carve)));
        }
    }
    assert!(bare > 0, "no footprint grew without a cut");
    assert_eq!(theirs, mine);
    assert!(heard.fresh(&theirs).is_empty() && told.fresh(&mine).is_empty());
}
