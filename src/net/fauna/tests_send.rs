//! Tests of outgoing fauna batches: silence while solo on a planet, and budget-sized chunks that
//! cover every creature once another player shares the planet.

use std::time::Duration;

use abstractions_net::host::DATAGRAM_BUDGET;
use abstractions_net::ids::BodyId;
use abstractions_net::io::ClientEvent;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{FAUNA_BATCH_MAX, Frame, Kind, decode_fauna, records};
use bevy::time::TimeUpdateStrategy;

use super::tests::{YOU, fauna_app, ground, linked, peer_robot, spawn_beasts};

/// Checks every fauna batch in `datagrams` and returns how many fauna records they hold, with the
/// sorted, unique creature keys they carry.
fn sent_keys(datagrams: &[Vec<u8>], body: BodyId) -> (usize, Vec<(u64, u8)>) {
    let mut keys = Vec::new();
    let mut fauna_records = 0;
    for datagram in datagrams {
        assert!(datagram.len() <= DATAGRAM_BUDGET);
        for rec in records(datagram) {
            if rec.head.kind == Kind::Fauna {
                assert_eq!(
                    (rec.head.player, rec.head.frame),
                    (YOU, Frame::Surface(body))
                );
                let decoded = decode_fauna(rec.body).unwrap();
                assert!(decoded.poses.len() <= FAUNA_BATCH_MAX);
                keys.extend(decoded.poses.into_iter().map(|p| (p.herd, p.slot)));
                fauna_records += 1;
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();
    (fauna_records, keys)
}

/// Outgoing fauna datagrams stay silent while solo on a planet and split into budget-sized chunks
/// covering all 40 drawn creatures once another player shares that planet.
#[test]
fn sends_chunked_batches_only_when_peer_shares_body() {
    let mut app = fauna_app("send");
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        0.11,
    )));
    let script = linked(&mut app);
    let (body, spot) = ground();
    spawn_beasts(&mut app, body, spot, 40);

    app.update();
    app.update();
    let solo: usize = script
        .lock()
        .unwrap()
        .datagrams
        .iter()
        .map(|b| records(b).filter(|r| r.head.kind == Kind::Fauna).count())
        .sum();
    assert_eq!(solo, 0);

    script.lock().unwrap().datagrams.clear();
    let robot = peer_robot(PlayerId(8), Frame::Surface(body), spot);
    script
        .lock()
        .unwrap()
        .events
        .push_back(ClientEvent::Datagram(robot));
    app.update();
    app.update();

    let sent_batches = script.lock().unwrap().datagrams.clone();
    let (fauna_records, keys) = sent_keys(&sent_batches, body);
    assert!(fauna_records >= 2 && keys.len() == 40);
}
