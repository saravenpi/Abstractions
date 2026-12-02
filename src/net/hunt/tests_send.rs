//! Tests of what the hunt sends: the blows of one frame on one part go as one, with one dose, and a
//! kill the server did not tell back goes once more.

use abstractions_net::ids::BodyId;
use abstractions_net::wire::{Act, AnimalKey, Hit, Kill};

use super::blows::merge;
use super::ledger::due;

/// Returns member `slot` of herd 3 on the default body.
fn animal(slot: u8) -> AnimalKey {
    AnimalKey {
        body: BodyId::default(),
        herd: 3,
        slot,
    }
}

/// Returns a cutting blow of `joules` on `part` of member `slot`.
fn blow(slot: u8, part: u8, joules: f32) -> Hit {
    Hit {
        animal: animal(slot),
        part,
        joules,
        blunt: false,
    }
}

/// Eight poison pellets on two parts of one animal and one on another make three blows with their
/// joules summed and one dose per part struck.
#[test]
fn pellets_of_one_frame_go_as_one_blow_per_part() {
    let mut acts = Vec::new();
    for pellet in 0..8 {
        merge(&mut acts, blow(0, pellet % 2, 10.0), Some(3));
    }
    merge(&mut acts, blow(1, 0, 5.0), None);
    let hits: Vec<Hit> = acts
        .iter()
        .filter_map(|act| match act {
            Act::Hit(hit) => Some(*hit),
            _ => None,
        })
        .collect();
    assert_eq!(hits, [blow(0, 0, 40.0), blow(0, 1, 40.0), blow(1, 0, 5.0)]);
    let doses = acts
        .iter()
        .filter(|act| matches!(act, Act::Dose { load: 3, .. }))
        .count();
    assert_eq!((acts.len(), doses), (5, 2));
}

/// A blunt and a cutting blow on one part stay two blows: the others play them differently.
#[test]
fn blunt_and_cut_stay_apart() {
    let mut acts = Vec::new();
    merge(&mut acts, blow(0, 2, 10.0), None);
    merge(
        &mut acts,
        Hit {
            blunt: true,
            ..blow(0, 2, 10.0)
        },
        None,
    );
    assert_eq!(acts.len(), 2);
}

/// A kill not told back is due after three seconds, once.
#[test]
fn an_unheard_kill_is_sent_once_more() {
    let kill = Kill {
        animal: animal(0),
        species: 1,
        at: [0.0, 1.0, 0.0],
        since: 40.0,
        grade: 0,
        lasts: 100.0,
    };
    let mut unheard = vec![(kill, 10.0)];
    assert!(due(&mut unheard, 12.0).is_empty());
    assert_eq!(due(&mut unheard, 13.0), [kill]);
    assert!(unheard.is_empty());
    assert!(due(&mut unheard, 20.0).is_empty());
}
