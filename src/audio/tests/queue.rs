//! The queue to the audio thread: when one frame sends more than it holds, the interface and the
//! louder sounds cross, the quietest are lost, and the loss is counted.

use crate::audio::AudioCue;
use crate::audio::feed::{Pending, rank, send};
use crate::audio::shared::{QUEUE, Shared};
use crate::audio::spatial::Spot;

/// Returns a strike of the world heard at `air`.
fn heard(air: f32) -> Pending {
    let spot = Spot { air, ..Spot::FLAT };
    (
        rank(AudioCue::Thunder(0.5), &spot),
        AudioCue::Thunder(0.5),
        spot,
    )
}

/// A burst twice the size of the queue keeps the click of the menu and the loudest sounds, in
/// order, and loses the quietest half.
#[test]
fn a_full_queue_drops_the_quietest() {
    let shared = Shared::default();
    let mut pending: Vec<Pending> = (0..2 * QUEUE)
        .map(|i| heard(0.01 + 0.001 * i as f32))
        .collect();
    pending.insert(
        QUEUE,
        (
            rank(AudioCue::UiMove, &Spot::FLAT),
            AudioCue::UiMove,
            Spot::FLAT,
        ),
    );
    assert_eq!(send(&mut pending, &shared), QUEUE + 1);
    let (first, _) = shared.pop().expect("a cue crossed");
    assert_eq!(first, AudioCue::UiMove);
    let mut last = f32::INFINITY;
    let mut crossed = 1;
    while let Some((_, spot)) = shared.pop() {
        assert!(spot.air <= last && spot.air > 0.01 + 0.001 * (QUEUE as f32 - 1.5));
        last = spot.air;
        crossed += 1;
    }
    assert_eq!(crossed, QUEUE);
}
