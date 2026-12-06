//! One other player who speaks: their packets waiting for the time sound or light takes to come,
//! the decoder of their speech, and the line of the mixer it plays on.

use std::collections::VecDeque;
use std::sync::Mutex;

use abstractions_net::wire::voice::{OPUS_MAX, VOICE_FRAME};
use opus::{Channels, Decoder};

use super::tune::{CONCEAL, WAIT_MAX};
use crate::audio::talk::Line;
use crate::audio::talk::tune::SPEECH_RATE;

/// Most samples one packet decodes to: 120 milliseconds, the longest frame of Opus.
const PCM_MAX: usize = 5_760;

/// Most packets that wait for one speaker: the longest wait.
const WAITING_MAX: usize = (WAIT_MAX / VOICE_FRAME) as usize + 16;

/// One packet on its way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet {
    /// Local time in seconds it is heard at, in thousandths.
    pub due: u64,
    /// Its number.
    pub seq: u16,
    /// Whether it came on the radio.
    pub radio: bool,
    /// The Opus bytes, of which `len` count.
    pub bytes: [u8; OPUS_MAX],
    /// How many bytes count.
    pub len: usize,
}

/// One other player who speaks.
#[derive(Debug)]
pub struct Speaker {
    /// The line of the mixer they play on.
    pub line: usize,
    /// Seconds their voice takes to come now, worked out each frame.
    pub delay: f64,
    /// Whether their last packet heard came on the radio.
    pub radio: bool,
    /// Local time in seconds their last packet was heard, or came when none was heard yet.
    pub last: f64,
    /// The packets on their way, oldest first.
    waiting: VecDeque<Packet>,
    /// The number of the packet expected next.
    next: Option<u16>,
    /// The decoder of their speech, behind a lock only to be shared between threads.
    decoder: Mutex<Decoder>,
}

impl Speaker {
    /// Returns a speaker on `line` heard first at local time `now`, or nothing when the decoder
    /// does not open.
    pub fn new(line: usize, now: f64) -> Option<Self> {
        let decoder = Decoder::new(SPEECH_RATE, Channels::Mono).ok()?;
        Some(Self {
            line,
            delay: 0.0,
            radio: false,
            last: now,
            waiting: VecDeque::new(),
            next: None,
            decoder: Mutex::new(decoder),
        })
    }

    /// Keeps the packet `opus` number `seq`, which came at local time `now`, until its voice has
    /// come. The oldest is dropped when too many wait.
    pub fn keep(&mut self, (seq, opus): (u16, &[u8]), radio: bool, now: f64) {
        let mut packet = Packet {
            due: ((now + self.delay.clamp(0.0, WAIT_MAX)) * 1e3) as u64,
            seq,
            radio,
            bytes: [0; OPUS_MAX],
            len: opus.len().min(OPUS_MAX),
        };
        packet.bytes[..packet.len].copy_from_slice(&opus[..packet.len]);
        if self.waiting.len() >= WAITING_MAX {
            self.waiting.pop_front();
        }
        self.waiting.push_back(packet);
    }

    /// Returns whether packets still wait.
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Decodes into `line` every packet whose voice has come by local time `now`, filling in a few
    /// lost ones, and skipping one that comes after a newer one.
    pub fn hear(&mut self, now: f64, line: &Line) {
        let mut pcm = [0.0_f32; PCM_MAX];
        let due = (now * 1e3) as u64;
        while let Some(packet) = self.waiting.front().copied().filter(|p| p.due <= due) {
            self.waiting.pop_front();
            let lost = self.next.map_or(0, |next| packet.seq.wrapping_sub(next));
            if lost >= u16::MAX / 2 {
                continue;
            }
            let Ok(decoder) = self.decoder.get_mut() else {
                return;
            };
            let opus = &packet.bytes[..packet.len];
            if (1..=CONCEAL).contains(&lost) {
                for _ in 1..lost {
                    play(decoder, &[], false, (&mut pcm, line));
                }
                play(decoder, opus, true, (&mut pcm, line));
            }
            play(decoder, opus, false, (&mut pcm, line));
            self.next = Some(packet.seq.wrapping_add(1));
            (self.radio, self.last) = (packet.radio, now);
        }
    }
}

/// Decodes `opus` with `decoder` into `pcm`, from the error correction it carries for the packet
/// before when `fec`, or a guess at a lost packet when it is empty, and writes the speech into
/// `line`.
fn play(decoder: &mut Decoder, opus: &[u8], fec: bool, (pcm, line): (&mut [f32], &Line)) {
    let frame = (SPEECH_RATE as f64 * VOICE_FRAME) as usize;
    let room = if opus.is_empty() || fec {
        frame
    } else {
        pcm.len()
    };
    if let Ok(count) = decoder.decode_float(opus, &mut pcm[..room], fec) {
        line.ring.push(&pcm[..count]);
    }
}
