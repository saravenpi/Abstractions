//! Tests of speech from the microphone to the ears: the rate converter, the open-microphone gate,
//! Opus both ways, and a line played on the radio and through the air.

use abstractions_net::wire::voice::OPUS_MAX;

use super::bus::{Bus, Heard, Way};
use super::encode::{Gate, Resample, Speak, encode, encoder, sends};
use super::play::Voices;
use super::tune::{FRAME, SPEECH_RATE};
use crate::audio::spatial::Spot;

/// Returns `count` samples of a sine of `hz` at `amplitude`.
fn tone(hz: f32, amplitude: f32, count: usize) -> Vec<f32> {
    let at = |n: usize| (std::f32::consts::TAU * hz * n as f32 / SPEECH_RATE as f32).sin();
    (0..count).map(|n| amplitude * at(n)).collect()
}

/// Returns the power of `samples`.
fn power(samples: &[f32]) -> f32 {
    samples.iter().map(|x| x * x).sum::<f32>() / samples.len().max(1) as f32
}

/// The converter gives as many samples as the two rates say, from 44.1 and 16 kHz.
#[test]
fn the_converter_keeps_the_time() {
    for from in [44_100, 16_000, 48_000] {
        let mut resample = Resample::new(from, SPEECH_RATE);
        let mut out = Vec::new();
        resample.run(&vec![0.5; from as usize], &mut out);
        let want = SPEECH_RATE as f32;
        assert!(
            (out.len() as f32 - want).abs() <= 2.0,
            "{from}: {}",
            out.len()
        );
    }
}

/// The open microphone sends while the voice is loud and a moment after, then stops; the keys
/// send everything, the radio key on the radio.
#[test]
fn the_gate_follows_the_voice() {
    let (loud, hush) = (tone(300.0, 0.3, FRAME), vec![0.0; FRAME]);
    let mut gate = Gate::default();
    assert_eq!(sends(Speak::Open, &mut gate, &loud), Some(false));
    assert_eq!(sends(Speak::Open, &mut gate, &hush), Some(false));
    let quiet = (0..40)
        .filter_map(|_| sends(Speak::Open, &mut gate, &hush))
        .count();
    assert!(quiet < 40);
    assert_eq!(sends(Speak::Open, &mut gate, &hush), None);
    assert_eq!(sends(Speak::Air, &mut gate, &hush), Some(false));
    assert_eq!(sends(Speak::Radio, &mut gate, &hush), Some(true));
    assert_eq!(sends(Speak::Quiet, &mut gate, &loud), None);
}

/// Speech goes through Opus in packets that fit a voice record and comes back as loud.
#[test]
fn speech_survives_opus() {
    let mut coder = encoder().expect("the encoder opens");
    let mut decoder = opus::Decoder::new(SPEECH_RATE, opus::Channels::Mono).expect("a decoder");
    let speech = tone(440.0, 0.3, FRAME * 25);
    let mut heard = Vec::new();
    for frame in speech.as_chunks::<FRAME>().0 {
        let packet = encode(&mut coder, frame, true).expect("a packet");
        assert!(packet.radio && packet.len <= OPUS_MAX);
        let mut out = [0.0; FRAME];
        let got = decoder
            .decode_float(packet.opus(), &mut out, false)
            .expect("decoded");
        heard.extend_from_slice(&out[..got]);
    }
    let late = FRAME * 10;
    let ratio = power(&heard[late..]) / power(&speech[late..]);
    assert!(ratio > 0.5 && ratio < 2.0, "{ratio}");
}

/// A line on the radio plays once it gathered, with its static; a line through the air with no
/// air and no touch is silent; an idle line is silent.
#[test]
fn a_line_plays_by_its_way() {
    let bus = Bus::default();
    let mut voices = Voices::new(SPEECH_RATE as f32);
    let radio = Heard {
        way: Way::Radio,
        hiss: 0.1,
        gain: 1.0,
        ..Heard::default()
    };
    bus.lines[0].publish(&radio);
    bus.lines[0].ring.push(&tone(1_000.0, 0.3, FRAME * 10));
    voices.tune(&bus);
    let out: Vec<f32> = (0..FRAME * 8).map(|_| voices.frame(&bus)[0]).collect();
    assert!(power(&out[FRAME * 6..]) > 1e-3);
    let silent = Heard {
        spot: Spot {
            air: 0.0,
            ..Spot::FLAT
        },
        gain: 1.0,
        ..Heard::default()
    };
    let (bus, mut voices) = (Bus::default(), Voices::new(SPEECH_RATE as f32));
    bus.lines[1].publish(&silent);
    bus.lines[1].ring.push(&tone(1_000.0, 0.3, FRAME * 10));
    voices.tune(&bus);
    let out: Vec<f32> = (0..FRAME * 8).map(|_| voices.frame(&bus)[1]).collect();
    assert!(power(&out[FRAME * 6..]) < 1e-8);
}
