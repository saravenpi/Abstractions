//! Speech into packets: the captured samples brought to the rate of speech, cut into frames of
//! 20 milliseconds, let through by the key or by the open-microphone gate, and encoded with Opus.

use abstractions_net::wire::voice::OPUS_MAX;
use opus::{Application, Bitrate, Channels, Encoder};

use super::tune::{BITRATE, FRAME, GATE, LOSS, SPEECH_RATE};

/// What the microphone sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Speak {
    /// Nothing.
    #[default]
    Quiet,
    /// Everything, through the air: the talk key is held.
    Air,
    /// Everything, on the radio: the radio key is held.
    Radio,
    /// Through the air while the voice is loud enough: the open microphone.
    Open,
}

/// One encoded packet of speech, kept in place so it crosses threads without a heap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    /// The Opus bytes, of which `len` count.
    pub bytes: [u8; OPUS_MAX],
    /// How many bytes count.
    pub len: usize,
    /// Whether it goes on the radio.
    pub radio: bool,
}

impl Packet {
    /// Returns the Opus bytes.
    pub fn opus(&self) -> &[u8] {
        &self.bytes[..self.len.min(OPUS_MAX)]
    }
}

/// A rate converter by straight lines between samples: plenty for speech, which the encoder
/// band-limits anyway.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resample {
    /// Input samples per output sample.
    step: f64,
    /// Where the next output falls between the last two inputs, from 0 to 1.
    at: f64,
    /// The last input sample.
    last: f32,
}

impl Resample {
    /// Returns a converter from `from` hertz to `to` hertz.
    pub fn new(from: u32, to: u32) -> Self {
        Self {
            step: f64::from(from.max(1)) / f64::from(to.max(1)),
            at: 0.0,
            last: 0.0,
        }
    }

    /// Adds to `out` the samples at the new rate that `input` gives.
    pub fn run(&mut self, input: &[f32], out: &mut Vec<f32>) {
        for &x in input {
            while self.at < 1.0 {
                out.push(self.last + (x - self.last) * self.at as f32);
                self.at += self.step;
            }
            self.at -= 1.0;
            self.last = x;
        }
    }
}

/// The gate of the open microphone: open while the voice is loud, and a moment after.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gate {
    /// Seconds since the last loud frame.
    quiet: f32,
}

impl Gate {
    /// Returns whether the gate lets the frame `frame` of `seconds` through.
    pub fn open(&mut self, frame: &[f32], seconds: f32) -> bool {
        let power = frame.iter().map(|x| x * x).sum::<f32>() / frame.len().max(1) as f32;
        self.quiet = match power.sqrt() >= GATE.0 {
            true => 0.0,
            false => self.quiet + seconds,
        };
        self.quiet < GATE.1
    }
}

/// Returns whether a frame goes out for `speak`, and on the radio or not.
pub fn sends(speak: Speak, gate: &mut Gate, frame: &[f32]) -> Option<bool> {
    let seconds = FRAME as f32 / SPEECH_RATE as f32;
    let open = gate.open(frame, seconds);
    match speak {
        Speak::Quiet => None,
        Speak::Air => Some(false),
        Speak::Radio => Some(true),
        Speak::Open => open.then_some(false),
    }
}

/// Returns the Opus encoder of speech, or nothing when the library refuses it.
pub fn encoder() -> Option<Encoder> {
    let mut encoder = Encoder::new(SPEECH_RATE, Channels::Mono, Application::Voip).ok()?;
    encoder.set_bitrate(Bitrate::Bits(BITRATE)).ok()?;
    encoder.set_inband_fec(true).ok()?;
    encoder.set_packet_loss_perc(LOSS).ok()?;
    Some(encoder)
}

/// Returns the packet of the frame `frame` encoded by `encoder`, sent on the radio or not.
pub fn encode(encoder: &mut Encoder, frame: &[f32], radio: bool) -> Option<Packet> {
    let mut packet = Packet {
        bytes: [0; OPUS_MAX],
        len: 0,
        radio,
    };
    packet.len = encoder.encode_float(frame, &mut packet.bytes).ok()?;
    (packet.len > 0).then_some(packet)
}
