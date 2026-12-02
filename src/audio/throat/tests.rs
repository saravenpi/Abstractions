//! Tests of the voices of animals: a note never bursts out loud while the level follower catches
//! up, and an urgent call takes the voice the ears hear least, fading it out first.

use super::Throats;
use super::notes::{NOTES, Note};
use super::plan::Plan;
use super::shape::Source;
use super::tune::{BODY_RMS, HAND, THROATS};
use super::voice::Throat;
use crate::audio::call::Call;
use crate::audio::spatial::Spot;
use crate::audio::voice::tune::REF_KG;
use crate::life::signs::calls::{Cry, Timbre, Voice};

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Returns a whistle of four short notes with rests between them: a staccato call whose every note
/// starts after a rest.
fn staccato() -> Plan {
    let note = |at: f32| Note {
        at,
        len: 0.05,
        gain: 1.0,
        ..Note::REST
    };
    let mut notes = [Note::REST; NOTES];
    for (k, slot) in notes.iter_mut().take(4).enumerate() {
        *slot = note(0.12 * k as f32);
    }
    Plan {
        source: Source::Syrinx,
        hz: 400.0,
        notes,
        count: 4,
        gain: 1.0,
        ..Plan::SILENT
    }
}

/// No sample of a staccato call passes the peak of its steady tone: the first milliseconds of
/// every note stay at its level, after the silence before the first and after every rest.
#[test]
fn notes_start_at_their_level() {
    let plan = staccato();
    let mut throat = Throat::new(1, RATE, Plan::SILENT);
    throat.start(plan, &Spot::FLAT, 0.5);
    let sound: Vec<f32> = (0..(0.45 * RATE) as usize)
        .map(|_| throat.frame())
        .collect();
    let peak = sound.iter().fold(0.0_f32, |p, x| p.max(x.abs()));
    assert!(peak > 0.5 * BODY_RMS, "{peak}");
    assert!(peak < 1.75 * BODY_RMS, "{peak}");
    for k in 0..4 {
        let start = (0.12 * k as f32 * RATE) as usize;
        let onset = sound[start..start + (0.01 * RATE) as usize]
            .iter()
            .fold(0.0_f32, |p, x| p.max(x.abs()));
        assert!(onset < 1.75 * BODY_RMS, "note {k} starts at {onset}");
    }
}

/// A voice taken in the middle of a note fades out and starts the new call on silence: no step
/// between two samples, where a cut would jump by the whole of the wave.
#[test]
fn a_taken_voice_fades_out() {
    let mut throat = Throat::new(1, RATE, Plan::SILENT);
    throat.start(staccato(), &Spot::FLAT, 0.5);
    let mut last = 0.0;
    for _ in 0..(0.02 * RATE) as usize {
        last = throat.frame();
    }
    throat.take(staccato(), &Spot::FLAT, 0.5);
    let mut jump = 0.0_f32;
    for _ in 0..(0.03 * RATE) as usize {
        let x = throat.frame();
        jump = jump.max((x - last).abs());
        last = x;
    }
    assert!(jump < 0.1, "{jump}");
    assert!(!throat.handing());
}

/// Returns a call of `cry` by a voice of print `print`.
fn call(cry: Cry, print: u8) -> Call {
    Call {
        voice: Voice {
            hz: 300.0,
            timbre: Timbre::Low,
            notes: 3,
            muffled: false,
            formant: 900.0,
            print,
        },
        cry,
        one: 7,
        mass: REF_KG,
        force: 0,
    }
}

/// With every voice taken, an alarm takes the contact call the ears hear least, not the nearest,
/// and the call it takes fades out before the alarm starts.
#[test]
fn an_alarm_takes_the_quietest_call() {
    let mut throats = Throats::new(RATE);
    let heard = |air: f32| Spot { air, ..Spot::FLAT };
    for (print, air) in [(1, 0.05), (2, 1.0), (3, 0.5)] {
        throats.play(call(Cry::Contact, print), &heard(air));
    }
    for print in 4..7 {
        throats.play(call(Cry::Alarm, print), &heard(1.0));
    }
    assert_eq!(throats.sounding(), THROATS);
    throats.play(call(Cry::Alarm, 7), &heard(1.0));
    let handing: Vec<usize> = (0..THROATS)
        .filter(|i| throats.voices[*i].handing())
        .collect();
    assert_eq!(handing, vec![0]);
    for _ in 0..(HAND * RATE) as usize + 2 {
        throats.frame();
    }
    assert!(!throats.voices[0].handing() && throats.who[0] == (7, true));
    assert_eq!(throats.sounding(), THROATS);
}
