//! Tests of the voice relay: who hears a voice, what the budgets let through, and the cost of a
//! full room where everyone speaks at once.

use super::kit::{batch, heads, hello, join, room, star};
use super::voice::Bucket;
use crate::host::{ConnId, Host, Op, Outbox};
use crate::ids::BodyId;
use crate::log::PlayerId;
use crate::wire::voice::{HEARD_BURST, HEARD_PER_SECOND, SAID_BURST, SAID_PER_SECOND};
use crate::wire::{Frame, Head, Kind, RADIO, Record, push};

/// Returns the body `index` of the home star.
fn body(index: u8) -> BodyId {
    BodyId {
        star: star(0),
        index,
        moon: 0,
    }
}

/// Returns a batch of one record of `kind` of `player` on the surface of `on`, with `flags` and a
/// body of `size` bytes.
fn record(player: u32, kind: Kind, on: BodyId, (flags, size): (u8, usize)) -> Vec<u8> {
    let head = Head {
        player: PlayerId(player),
        kind,
        frame: Frame::Surface(on),
        time: if kind == Kind::Voice { 1.0 } else { 0.5 },
        flags,
    };
    let mut bytes = Vec::new();
    push(
        &mut bytes,
        &Record {
            head,
            body: &vec![5; size],
        },
    );
    bytes
}

/// Returns a room of `n` players, each standing on the body its index in `bodies` names, or
/// around star 9 for an index of 0, and their connections.
fn crowd(bodies: &[u8]) -> (super::Room, Vec<ConnId>) {
    let mut room = room(16, None);
    let mut out = Outbox::default();
    let mut conns = Vec::new();
    for (n, on) in bodies.iter().enumerate() {
        let id = n as u64 + 1;
        let conn = join(
            &mut room,
            id,
            hello(&format!("P{id}"), id as u8),
            100.0,
            &mut out,
        );
        let at = if *on == 0 { star(9) } else { star(0) };
        let mut robot = batch(id as u32, Kind::Robot, at, 0.5, 40);
        if *on > 1 {
            robot = record(id as u32, Kind::Robot, body(*on), (0, 40));
        }
        room.datagram(conn, &robot, 100.0, &mut out);
        conns.push(conn);
    }
    (room, conns)
}

/// A voice through the air reaches a player on the same body at once, not one on another body
/// nor around another star; on the radio it reaches every player around the star. The air is
/// that of the robot of the speaker, whatever frame the voice claims.
#[test]
fn the_air_reaches_one_body_and_the_radio_one_star() {
    let voice = |on: u8, flags: u8| record(1, Kind::Voice, body(on), (flags, 60));
    let (mut room, conns) = crowd(&[1, 1, 2, 0]);
    let mut out = Outbox::default();
    room.datagram(conns[0], &voice(1, 0), 101.0, &mut out);
    let got: Vec<usize> = conns.iter().map(|conn| heads(&out, *conn).len()).collect();
    assert_eq!(got, [0, 1, 0, 0]);
    out.clear();
    room.datagram(conns[0], &voice(1, RADIO), 101.1, &mut out);
    let got: Vec<usize> = conns.iter().map(|conn| heads(&out, *conn).len()).collect();
    assert_eq!(got, [0, 1, 1, 0]);
    assert_eq!(heads(&out, conns[2])[0].kind, Kind::Voice);
    let (mut room, conns) = crowd(&[2, 3, 2]);
    out.clear();
    room.datagram(conns[0], &voice(3, 0), 101.0, &mut out);
    let got: Vec<usize> = conns.iter().map(|conn| heads(&out, *conn).len()).collect();
    assert_eq!(got, [0, 0, 1]);
    assert_eq!(heads(&out, conns[2])[0].frame, Frame::Surface(body(2)));
}

/// A voice that claims another speaker, or whose body is too long, goes nowhere.
#[test]
fn a_false_or_long_voice_is_dropped() {
    let (mut room, conns) = crowd(&[1, 1]);
    let mut out = Outbox::default();
    room.datagram(
        conns[0],
        &record(2, Kind::Voice, body(1), (0, 60)),
        101.0,
        &mut out,
    );
    room.datagram(
        conns[0],
        &record(1, Kind::Voice, body(1), (0, 400)),
        101.0,
        &mut out,
    );
    assert!(heads(&out, conns[1]).is_empty());
}

/// One player speaking at 50 packets a second of 64 bytes is never cut.
#[test]
fn one_voice_passes_whole() {
    let (mut room, conns) = crowd(&[1, 1]);
    let mut out = Outbox::default();
    for packet in 0..250 {
        let now = 101.0 + f64::from(packet) * 0.02;
        room.datagram(
            conns[0],
            &record(1, Kind::Voice, body(1), (0, 64)),
            now,
            &mut out,
        );
    }
    assert_eq!(heads(&out, conns[1]).len(), 250);
}

/// Sixteen players all speaking at once, each sending twice what a voice needs: every player
/// receives no more than its budget over two seconds, and still hears others.
#[test]
fn a_full_room_of_voices_stays_in_budget() {
    let (mut room, conns) = crowd(&[1; 16]);
    let mut out = Outbox::default();
    let seconds = 2.0;
    for packet in 0..200 {
        let now = 101.0 + f64::from(packet) * 0.01;
        for (n, conn) in conns.iter().enumerate() {
            room.datagram(
                *conn,
                &record(n as u32 + 1, Kind::Voice, body(1), (0, 100)),
                now,
                &mut out,
            );
        }
    }
    let bytes_to = |conn: ConnId| {
        let sizes = out.ops().iter().filter_map(|op| match op {
            Op::Datagram(to, range) if *to == conn => Some(range.len()),
            _ => None,
        });
        sizes.sum::<usize>()
    };
    let ceiling = HEARD_BURST + HEARD_PER_SECOND * seconds;
    for conn in &conns {
        let got = bytes_to(*conn) as f64;
        assert!(got <= ceiling, "{got} over {ceiling}");
        assert!(got > 0.5 * ceiling, "{got} is too little");
    }
    let total = conns.iter().map(|conn| bytes_to(*conn)).sum::<usize>() as f64;
    let said = (SAID_BURST + SAID_PER_SECOND * seconds) * 15.0 * 16.0;
    assert!(total <= said);
}

/// A bucket gives its burst at once, then only its rate.
#[test]
fn a_bucket_refills_at_its_rate() {
    let mut bucket = Bucket::full(100.0, 0.0);
    assert!(bucket.take(100, 0.0, (10.0, 100.0)));
    assert!(!bucket.take(1, 0.0, (10.0, 100.0)));
    assert!(!bucket.take(20, 1.0, (10.0, 100.0)));
    assert!(bucket.take(20, 2.0, (10.0, 100.0)));
    assert!(bucket.take(100, 50.0, (10.0, 100.0)));
    assert!(!bucket.take(1, 50.0, (10.0, 100.0)));
}
