//! The voices on the audio thread: each line read one sample at a time, through the radio or
//! through the air to the two ears, at its gain and the volume of the voices.

use super::bus::{Bus, Heard, Line, Way};
use super::flow::Flow;
use super::radio::Radio;
use super::tune::{CONTACT_HZ, FOLLOW, LAG_MAX, LEVEL, LINES, PREBUFFER, TIMBRE_HZ};
use crate::audio::dsp::filter::{Lag, glide, pole};
use crate::audio::spatial::Ear;

/// One voice on the audio thread.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Speech {
    /// Where the line stands.
    flow: Flow,
    /// How the line is heard, read a few hundred times a second.
    heard: Heard,
    /// The two ears, for a voice through the air.
    ear: Ear,
    /// The radio, for a voice on the radio.
    radio: Radio,
    /// The gain of the speaker, smoothed.
    gain: Lag,
    /// The low part of the shelf of the timbre.
    shelf: Lag,
    /// The voice dulled through helmets or a hull.
    dull: Lag,
}

impl Speech {
    /// Returns a silent voice for a sample `rate`, its noise seeded by `seed`.
    fn new(rate: f32, seed: u32) -> Self {
        Self {
            flow: Flow::Idle,
            heard: Heard::default(),
            ear: Ear::new(glide(FOLLOW, rate)),
            radio: Radio::new(rate, seed),
            gain: Lag(0.0),
            shelf: Lag(0.0),
            dull: Lag(0.0),
        }
    }

    /// Renders a sample `x` heard through the air, coloured by `k` coefficients of the shelf and
    /// of the dull path.
    fn air(&mut self, x: f32, (shelf, dull): (f32, f32)) -> [f32; 2] {
        let low = self.shelf.to(x, shelf);
        let toned = low + self.heard.timbre * (x - low);
        let bony = self.dull.to(x, dull);
        self.ear.frame(toned, bony)
    }
}

/// What every voice is rendered with.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Setup {
    /// Sample rate in hertz.
    rate: f32,
    /// Samples a line gathers before it plays, and most it holds.
    room: (usize, usize),
    /// Coefficients of the shelf of the timbre, of the dull path and of the gain.
    k: (f32, f32, f32),
}

/// Renders one sample of `line` in `speech` with `setup`: nothing while it is idle.
fn render(speech: &mut Speech, line: &Line, setup: &Setup) -> [f32; 2] {
    let (flow, take) = speech
        .flow
        .next(line.ring.len(), setup.room.0, 1.0 / setup.rate);
    speech.flow = flow;
    if flow == Flow::Idle {
        return [0.0; 2];
    }
    if take && line.ring.len() > setup.room.1 {
        line.ring.trim(setup.room.0);
    }
    let x = if take {
        line.ring.pop().unwrap_or(0.0)
    } else {
        0.0
    };
    let gain = speech.gain.to(speech.heard.gain, setup.k.2);
    match speech.heard.way {
        Way::Radio => {
            let said = speech.radio.run(x, speech.heard.hiss, flow.squelch()) * gain;
            [said; 2]
        }
        Way::Air => speech.air(x * gain, (setup.k.0, setup.k.1)),
    }
}

/// Every voice on the audio thread.
#[derive(Debug, Clone, PartialEq)]
pub struct Voices {
    /// One voice per line.
    speech: [Speech; LINES],
    /// What they are rendered with.
    setup: Setup,
}

impl Voices {
    /// Returns silent voices for a sample `rate`.
    pub fn new(rate: f32) -> Self {
        let setup = Setup {
            rate,
            room: ((PREBUFFER * rate) as usize, (LAG_MAX * rate) as usize),
            k: (
                pole(TIMBRE_HZ, rate),
                pole(CONTACT_HZ, rate),
                glide(FOLLOW, rate),
            ),
        };
        Self {
            speech: std::array::from_fn(|i| Speech::new(rate, 0x5EED_0001 + i as u32)),
            setup,
        }
    }

    /// Reads how each line is heard and aims its ears. Call it a few hundred times per second.
    pub fn tune(&mut self, bus: &Bus) {
        for (speech, line) in self.speech.iter_mut().zip(&bus.lines) {
            speech.heard = line.read();
            speech.ear.aim(&speech.heard.spot, self.setup.rate);
        }
    }

    /// Renders one stereo frame of every voice at the volume of the voices.
    pub fn frame(&mut self, bus: &Bus) -> [f32; 2] {
        let mut out = [0.0; 2];
        for (speech, line) in self.speech.iter_mut().zip(&bus.lines) {
            let [left, right] = render(speech, line, &self.setup);
            out = [out[0] + left, out[1] + right];
        }
        let level = bus.volume() * LEVEL;
        out.map(|side| side * level)
    }
}
