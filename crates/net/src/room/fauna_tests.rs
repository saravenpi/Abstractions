//! Tests of the room's batched creature state relay: same-star forwarding, multi-chunk frames,
//! cross-star filtering and invalid record rejection.

use super::Room;
use super::kit::{batch, heads, hello, join, room, star};
use crate::host::{ConnId, Host, Outbox};
use crate::ids::BodyId;
use crate::log::PlayerId;
use crate::wire::{FAUNA_BODY_MAX, Frame, Head, Kind, Record, push};

/// Builds a batch holding one [`Kind::Fauna`] record in `frame`.
fn fauna_batch(player: u32, frame: Frame, time: f64, size: usize) -> Vec<u8> {
    let head = Head {
        player: PlayerId(player),
        kind: Kind::Fauna,
        frame,
        time,
        flags: 0,
    };
    let body = vec![9; size];
    let mut bytes = Vec::new();
    push(&mut bytes, &Record { head, body: &body });
    bytes
}

/// Returns the planet surface at star 0 that the fauna tests stand on.
fn planet() -> BodyId {
    BodyId {
        star: star(0),
        index: 1,
        moon: 0,
    }
}

/// Hands the datagram `bytes` from `conn` to `room` at `now`.
fn send(room: &mut Room, conn: ConnId, bytes: &[u8], now: f64, out: &mut Outbox) {
    room.datagram(conn, bytes, now, out);
}

/// Returns the creature records `conn` was sent in `out`.
fn fauna_heads(out: &Outbox, conn: ConnId) -> Vec<Head> {
    heads(out, conn)
        .into_iter()
        .filter(|h| h.kind == Kind::Fauna)
        .collect()
}

/// Same-star players receive all chunks of a multi-chunk fauna frame without self-echo, while
/// players around another star receive none.
#[test]
fn fauna_relays_to_same_star_including_multichunk_and_skips_other_stars() {
    let mut room = room(8, None);
    let mut out = Outbox::default();
    let ada = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let bob = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    let cy = join(&mut room, 3, hello("Cy", 3), 100.0, &mut out);

    send(
        &mut room,
        bob,
        &batch(2, Kind::Robot, star(0), 1.0, 40),
        100.0,
        &mut out,
    );
    send(
        &mut room,
        cy,
        &batch(3, Kind::Robot, star(5), 1.0, 40),
        100.0,
        &mut out,
    );
    out.clear();

    let surface = Frame::Surface(planet());
    let mut multi = fauna_batch(1, surface, 2.0, 600);
    multi.extend(fauna_batch(1, surface, 2.0, 500));
    send(&mut room, ada, &multi, 100.1, &mut out);
    room.tick(100.1, &mut out);

    assert_fauna_reached_only_bob(&out, bob, ada, cy);
}

/// Asserts that `bob` got exactly the two chunks of player 1, and that `ada` and `cy` got none.
fn assert_fauna_reached_only_bob(out: &Outbox, bob: ConnId, ada: ConnId, cy: ConnId) {
    let bob_fauna = fauna_heads(out, bob);
    assert_eq!(bob_fauna.len(), 2);
    assert!(
        bob_fauna
            .iter()
            .all(|h| h.player == PlayerId(1) && h.time == 2.0)
    );
    assert!(fauna_heads(out, ada).is_empty());
    assert!(fauna_heads(out, cy).is_empty());
}

/// Spoofed player ids, non-surface frames and bodies over [`FAUNA_BODY_MAX`] are dropped, and
/// leaving clears stored fauna snapshots for future players.
#[test]
fn fauna_drops_invalid_records_and_clears_on_leave() {
    let mut room = room(4, None);
    let mut out = Outbox::default();
    let ada = join(&mut room, 1, hello("Ada", 1), 100.0, &mut out);
    let bob = join(&mut room, 2, hello("Bob", 2), 100.0, &mut out);
    send(
        &mut room,
        bob,
        &batch(2, Kind::Robot, star(0), 1.0, 40),
        100.0,
        &mut out,
    );
    out.clear();

    let body_id = planet();
    let spoofed = fauna_batch(2, Frame::Surface(body_id), 2.0, 100);
    send(&mut room, ada, &spoofed, 100.1, &mut out);
    let around = fauna_batch(1, Frame::Around(body_id), 2.0, 100);
    send(&mut room, ada, &around, 100.1, &mut out);
    let oversized = fauna_batch(1, Frame::Surface(body_id), 2.0, FAUNA_BODY_MAX + 1);
    send(&mut room, ada, &oversized, 100.1, &mut out);
    room.tick(100.1, &mut out);
    assert!(fauna_heads(&out, bob).is_empty());

    let valid = fauna_batch(1, Frame::Surface(body_id), 3.0, 200);
    send(&mut room, ada, &valid, 100.2, &mut out);
    room.message(ada, crate::wire::ClientMsg::Bye, 100.2, &mut out);
    out.clear();
    room.tick(100.2, &mut out);
    assert!(fauna_heads(&out, bob).is_empty());
}
