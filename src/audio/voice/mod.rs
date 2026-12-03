//! What turns an animal call into a creature's voice: its size and how hard it is pushed.
//!
//! The source and the tract of a call are `throat`'s, a glottal pulse train with jitter, shimmer,
//! subharmonics and chaos through three formants, or a syrinx, a file or breath. This module adds
//! what the body and the moment give it. Loudness: a big animal is louder beside the listener too,
//! not only heard farther, as an elephant's rumble of about 112 dB at a metre is to a songbird's
//! song under 80. A sub under the larynx of an animal over a few hundred kilograms, an octave under
//! its note: the deep end of a roar or a rumble. A buzz, amplitude modulation at 40 to 120 Hz, the
//! roughness that makes a scream a scream (Arnal et al. 2015, Current Biology 25, 2051-2056). And a
//! screech, phase modulation off the harmonics of a whistle, which grates as roughness grows.
//!
//! Each species has a calm and an angry voice (`anger`): a big call in anger is three layers, the
//! low body with its sub, the grit of a growl, and a high scream over it.
//!
//! Every call is synthesised live in a voice of `throat`, so these layers cost three sine reads a
//! sample each and no buffer; the grit and the scream add a noise draw, a second train of pulses
//! and one resonance while they sound.

mod anger;
mod layers;
#[cfg(test)]
mod rig;
mod size;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_anger;
#[cfg(test)]
mod tests_reach;
pub mod tune;

pub(super) use anger::{angry, predator};
pub(super) use layers::Layers;
pub use size::far;
pub(super) use size::{Heft, heft};
