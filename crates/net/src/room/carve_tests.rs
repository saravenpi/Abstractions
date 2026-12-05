//! Tests of the dug voxel ground in the room: cuts are stored and relayed to the others, never echoed,
//! refused past the caps with the reason, and sent to a player who joins.

use super::kit::{hello, join, messages};
use super::map_tests::pair;
use super::{Room, RoomConfig};
use crate::host::{ConnId, Host, Outbox};
use crate::ids::BodyId;
use crate::store::{World, unpack};
use crate::wire::{
    CarveOp, CarveRefusal, ClientMsg, Cut, REGION_OPS_MAX, REGIONS_BATCH, REGIONS_RAW, RegionId,
    RegionLog, ServerMsg, WORLD_OPS_MAX,
};

/// Returns a sphere cut `n` cells along a region, of `r_q4` quarter cells.
fn cut(n: i32, r_q4: u16) -> Cut {
    Cut::Sphere {
        centre_q4: [n * 4, -20, 256],
        r_q4,
    }
}

/// Returns `op` carved into region `x` of the default body, which draws `foot`.
fn carve(x: u32, op: Option<Cut>, foot: u64) -> CarveOp {
    let (body, region) = (BodyId::default(), RegionId { face: 1, x, y: 9 });
    CarveOp {
        body,
        region,
        op,
        foot,
    }
}

/// Returns a room whose world holds `regions` regions of `ops` cuts each, with Ada and Bob in it.
fn dug(regions: u32, ops: usize) -> (Room, ConnId, ConnId, Outbox) {
    let log = |x| RegionLog {
        body: BodyId::default(),
        region: RegionId { face: 1, x, y: 9 },
        ops: vec![cut(8, 12); ops],
        foot: 0b11,
    };
    let world = World {
        regions: (0..regions).map(log).collect(),
        ..World::default()
    };
    let config = RoomConfig {
        name: "Dug".to_string(),
        password: None,
        cap: 4,
        version: "0.17.0".to_string(),
    };
    let mut room = Room::new(config, world, 100.0);
    let mut out = Outbox::default();
    let ada = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let bob = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    out.clear();
    (room, ada, bob, out)
}

/// Returns the logs the batches sent to `conn` hold, each batch within its size.
fn logs_sent(out: &Outbox, conn: ConnId) -> Vec<RegionLog> {
    let mut logs = Vec::new();
    for msg in messages(out, conn) {
        if let ServerMsg::Regions(bytes) = msg {
            assert!(bytes.len() <= REGIONS_BATCH);
            logs.extend(unpack::<Vec<RegionLog>>(&bytes, REGIONS_RAW).unwrap());
        }
    }
    logs
}

/// A cut and a footprint that grows reach the other player and never the one who sent them, an
/// invalid cut and a carve that changes nothing reach nobody, and the log is saved.
#[test]
fn relayed_not_echoed() {
    let (mut room, ada, bob, mut out) = pair();
    room.saved();
    let first = carve(5, Some(cut(8, 12)), 0b0110);
    let (beside, bad) = (carve(6, None, 0b1), carve(5, Some(cut(8, 0)), 1));
    for (i, sent) in [first, beside, beside, bad].into_iter().enumerate() {
        room.message(ada, ClientMsg::Carve(sent), 101.0 + i as f64, &mut out);
    }
    let told = [ServerMsg::Carve(first), ServerMsg::Carve(beside)];
    assert_eq!(messages(&out, bob), told);
    assert!(messages(&out, ada).is_empty());
    assert!(room.changed());
    let kept = room.snapshot(110.0).regions;
    assert_eq!(kept.len(), 2);
    assert_eq!(
        (kept[0].ops.as_slice(), kept[0].foot),
        (&[cut(8, 12)][..], 6)
    );
    assert_eq!((kept[1].ops.len(), kept[1].foot), (0, 1));
    let cyd = join(&mut room, 3, hello("Cyd", 3), 111.0, &mut out);
    assert_eq!(logs_sent(&out, cyd), kept);
}

/// A full region refuses a cut and tells its player why, while its footprint still grows and another
/// region still takes cuts.
#[test]
fn cap_refuses_with_event() {
    let (mut room, ada, bob, mut out) = dug(1, REGION_OPS_MAX);
    room.saved();
    let late = carve(0, Some(cut(9, 12)), 0b11);
    room.message(ada, ClientMsg::Carve(late), 101.0, &mut out);
    let refused = ServerMsg::CarveRefused(CarveRefusal::Region);
    assert_eq!(messages(&out, ada), [refused]);
    assert!(messages(&out, bob).is_empty() && !room.changed());
    let (grown, other) = (carve(0, None, 0b100), carve(1, Some(cut(9, 12)), 0b1));
    room.message(ada, ClientMsg::Carve(grown), 102.0, &mut out);
    room.message(ada, ClientMsg::Carve(other), 103.0, &mut out);
    let told = [ServerMsg::Carve(grown), ServerMsg::Carve(other)];
    assert_eq!(messages(&out, bob), told);
    let kept = room.snapshot(104.0).regions;
    assert_eq!((kept[0].ops.len(), kept[0].foot), (REGION_OPS_MAX, 0b111));
    assert_eq!(kept[1].ops, [cut(9, 12)]);
}

/// A full world refuses a cut in a region with room left, and a region that would start.
#[test]
fn a_full_world_refuses_too() {
    let regions = (WORLD_OPS_MAX / REGION_OPS_MAX) as u32;
    let (mut room, ada, bob, mut out) = dug(regions, REGION_OPS_MAX - 1);
    let (late, start) = (carve(0, Some(cut(9, 12)), 1), carve(regions, None, 1));
    room.message(ada, ClientMsg::Carve(late), 101.0, &mut out);
    room.message(ada, ClientMsg::Carve(start), 102.0, &mut out);
    let refused = ServerMsg::CarveRefused(CarveRefusal::World);
    assert_eq!(messages(&out, ada), [refused.clone(), refused]);
    assert!(messages(&out, bob).is_empty());
    assert_eq!(room.snapshot(103.0).regions.len(), regions as usize);
}

/// A player who joins a dug world gets every log whole, the long ones in parts, in batches that each
/// stay within their size.
#[test]
fn a_joiner_gets_the_logs_in_batches() {
    let (mut room, _, _, mut out) = dug(3, REGION_OPS_MAX);
    let cyd = join(&mut room, 3, hello("Cyd", 3), 101.0, &mut out);
    let sent = messages(&out, cyd);
    let batches = sent
        .iter()
        .filter(|msg| matches!(msg, ServerMsg::Regions(_)));
    assert_eq!(batches.count(), 12);
    let mut whole: Vec<RegionLog> = Vec::new();
    for part in logs_sent(&out, cyd) {
        match whole.last_mut().filter(|log| log.region == part.region) {
            Some(log) => log.ops.extend(part.ops),
            None => whole.push(part),
        }
    }
    assert_eq!(whole, room.snapshot(102.0).regions);
}
