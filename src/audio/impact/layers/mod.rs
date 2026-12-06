//! The recipe of every impact sound: a few blips laid over each other, a transient that says where
//! and what, a body that says how heavy, and a tail that says how big and how far.
//!
//! The recipes are written for a person-sized body at full level. [`layers`] then scales them: the
//! level sets the gain, a bigger body sounds lower and lasts longer, a heavier blow adds a low layer,
//! and the variant, the seed and the jitter move the pitch and the timing a little. Nothing is
//! allocated: this runs on the audio thread.

mod arms;
mod blows;
mod fight;
mod ground;
mod guns;
mod hurt;
mod mine;
pub(super) mod modes;
mod seed;

use super::kind::{Kind, Matter};
use super::strike::Strike;
use super::tune::{LAYERS, SIZES, VARY};
use crate::audio::cues::sounds::{deep, tone};
use crate::audio::cues::voice::Blip;

/// The layers of one impact sound, the most important first: a full bank drops the last ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layers {
    /// The blips.
    blips: [Blip; LAYERS],
    /// How many of them are set.
    count: usize,
}

impl Layers {
    /// Returns no layer.
    fn new() -> Self {
        Self {
            blips: [Blip::BASE; LAYERS],
            count: 0,
        }
    }

    /// Adds `blip` as the next layer, or drops it when the sound holds [`LAYERS`] already.
    pub fn add(&mut self, blip: Blip) {
        if let Some(slot) = self.blips.get_mut(self.count) {
            *slot = blip;
            self.count += 1;
        }
    }

    /// Returns the layers set.
    pub fn slice(&self) -> &[Blip] {
        &self.blips[..self.count]
    }
}

/// A recipe: writes its layers for a strike on `Matter`.
type Recipe = fn(&mut Layers, Matter);

/// The recipe of each kind, in the order of [`Kind::ALL`].
const RECIPES: [Recipe; Kind::ALL.len()] = [
    blows::slash,
    blows::pierce,
    blows::blunt,
    blows::bullet,
    blows::blast,
    blows::bite,
    blows::claw,
    blows::splat,
    fight::lunge,
    fight::dodge,
    fight::parry,
    fight::guard,
    fight::stagger,
    fight::kill,
    guns::report,
    guns::casing,
    guns::bolt,
    guns::ramrod,
    guns::load,
    ground::chip,
    ground::clank,
    ground::dig,
    ground::chop,
    ground::footfall,
    ground::quake,
    ground::stampede,
    ground::spew,
    arms::twang,
    arms::nock,
    arms::zap,
    arms::cell,
    arms::tube,
    arms::slide,
    arms::magazine,
    arms::breech,
    hurt::hurt,
    hurt::wrecked,
    mine::scoop,
    mine::creak,
    mine::split,
    mine::debris,
    mine::pickup,
];

/// Returns the low layer a blow of `heft` adds under its body: none for a light blow, a short sub
/// thump for a heavy one, a deeper and longer one for a crushing one.
fn heft(heft: u8) -> Option<Blip> {
    match heft {
        0 => None,
        1 => Some(deep(tone(68.0, 40.0, 0.28, 0.0, 0.5))),
        _ => Some(deep(tone(52.0, 28.0, 0.5, 0.0, 0.65))),
    }
}

/// Returns the gain of a strike at `level`, 0 to 1: the same range as the blows of
/// [`crate::audio::hit`], so the two sit together.
pub fn gain(level: f32) -> f32 {
    0.08 + 0.4 * level.clamp(0.0, 1.0)
}

/// Returns the layers of `strike`, its pitch moved by the factor `jitter` on top of its variant and
/// its seed.
/// A body `size` times a person sounds lower by the square root of it, half the octave its length
/// alone would give, so that the thump of a giant stays on small speakers, and lasts longer by the
/// same factor.
pub fn layers(strike: &Strike, jitter: f32) -> Layers {
    let mut out = Layers::new();
    let kind = strike.kind as usize;
    if let Some(low) = heft(strike.heft).filter(|_| kind <= Kind::Splat as usize) {
        out.add(low);
    }
    RECIPES[kind](&mut out, strike.matter);
    seed::scatter(&mut out, strike.seed);
    let vary = VARY[usize::from(strike.variant) % VARY.len()];
    let stretch = strike.size.clamp(SIZES.0, SIZES.1).sqrt();
    let pitch = vary * jitter / stretch;
    let g = gain(strike.level);
    for blip in &mut out.blips[..out.count] {
        *blip = Blip {
            from: blip.from * pitch,
            to: blip.to * pitch,
            seconds: blip.seconds * stretch,
            delay: blip.delay * stretch * vary,
            gain: blip.gain * g,
            ..*blip
        };
    }
    out
}
