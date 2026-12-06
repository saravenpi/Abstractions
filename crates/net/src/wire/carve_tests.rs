//! Tests of the dug ground on the wire: since protocol 11, the new messages after the old ones, every one
//! back as it was sent, and the cuts a server takes.

use super::body_tests::planet;
use super::{
    CarveOp, CarveRefusal, ClientMsg, Cut, CutMode, PROTOCOL, REGION_OPS_MAX, RegionId, ServerMsg,
    WORLD_OPS_MAX, decode, encode, worn,
};

/// Returns a sphere of `r_q4` quarter cells in the middle of a region.
fn sphere(r_q4: u16) -> Cut {
    Cut::Sphere {
        centre_q4: [256, -24, 256],
        r_q4,
    }
}

/// Returns `op` carved into a region of the test planet that draws `foot`.
fn carve(op: Option<Cut>, foot: u64) -> CarveOp {
    let region = RegionId {
        face: 2,
        x: 70_000,
        y: 12,
    };
    CarveOp {
        body: planet(),
        region,
        op,
        foot,
    }
}

/// The protocol is 12 since the ship hold, and the carve messages of 11 still sit after the old
/// ones, whose numbers stay.
#[test]
fn carve_messages_sit_after_the_old_ones() {
    assert_eq!(PROTOCOL, 12);
    let op = carve(Some(sphere(12)), 1 << 27);
    assert_eq!(encode(&ClientMsg::Carve(op)).unwrap()[4], 15);
    assert_eq!(encode(&ClientMsg::Door(true)).unwrap()[4..], [14, 1]);
    assert_eq!(encode(&ServerMsg::Carve(op)).unwrap()[4], 20);
    let regions = ServerMsg::Regions(vec![9]);
    assert_eq!(encode(&regions).unwrap()[4..], [21, 1, 9]);
    let refused = ServerMsg::CarveRefused(CarveRefusal::World);
    assert_eq!(encode(&refused).unwrap()[4..], [22, 1]);
    assert_eq!(encode(&ServerMsg::Door(true)).unwrap()[4..], [19, 1]);
}

/// Every carve message comes back as it was sent, and a cut stays a small message.
#[test]
fn carve_messages_come_back() {
    let filled = Cut::Box {
        min: [-3, -40, 5],
        max: [-1, -38, 7],
        mode: CutMode::Fill(4),
    };
    let level = Cut::Level {
        centre: [64, 10, 64],
        radius: 3,
        fill: 1,
    };
    for op in [Some(sphere(12)), Some(filled), Some(level), None] {
        let sent = ClientMsg::Carve(carve(op, u64::MAX));
        let bytes = encode(&sent).unwrap();
        assert!(bytes.len() <= 48, "{} bytes", bytes.len());
        let (back, used) = decode::<ClientMsg>(&bytes, 64).unwrap().unwrap();
        assert_eq!((back, used), (sent, bytes.len()));
    }
    let told = ServerMsg::CarveRefused(CarveRefusal::Region);
    let bytes = encode(&told).unwrap();
    assert_eq!(decode::<ServerMsg>(&bytes, 64).unwrap().unwrap().0, told);
}

/// A server takes cuts near their region and of a sane size, and no other.
#[test]
fn only_sane_cuts_are_valid() {
    assert!(carve(Some(sphere(12)), 1).valid());
    assert!(carve(None, 1).valid());
    assert!(!carve(Some(sphere(0)), 1).valid());
    assert!(!carve(Some(sphere(4000)), 1).valid());
    let far = Cut::Sphere {
        centre_q4: [1 << 20, 0, 0],
        r_q4: 8,
    };
    assert!(!carve(Some(far), 1).valid());
    let wide = Cut::Box {
        min: [0, 0, 0],
        max: [400, 2, 2],
        mode: CutMode::Carve,
    };
    let turned = Cut::Box {
        min: [4, 0, 0],
        max: [2, 2, 2],
        mode: CutMode::Carve,
    };
    assert!(!carve(Some(wide), 1).valid() && !carve(Some(turned), 1).valid());
    let mut off = carve(Some(sphere(12)), 1);
    off.region.face = 6;
    assert!(!off.valid());
}

/// A region takes cuts up to its cap, and the world up to its own.
#[test]
fn the_caps_say_why() {
    assert_eq!(worn(0, 0), None);
    assert_eq!(worn(REGION_OPS_MAX - 1, WORLD_OPS_MAX - 1), None);
    assert_eq!(worn(REGION_OPS_MAX, 0), Some(CarveRefusal::Region));
    assert_eq!(worn(0, WORLD_OPS_MAX), Some(CarveRefusal::World));
}
