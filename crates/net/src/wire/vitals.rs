//! The body of a vitals record: how hurt each part of a robot is, the glow around it, and what
//! it wears.
//!
//! 16 bytes in every frame. It holds no position: its head names the frame, which is the one of the
//! robot record sent with it. It travels apart from the robot so that sixteen robots fit one datagram.

use super::bytes::Reader;
use super::{Body, Frame, Kind};
use crate::pack::{pack_unit, unpack_unit};

/// Number of parts of the robot that carry health, the length of [`VitalsBody::harm`].
pub const HARM_PARTS: usize = 10;

/// Number of bytes that say what a robot wears, the length of [`VitalsBody::wear`].
pub const WEAR_BYTES: usize = 5;

/// What a watcher needs to show a robot hurt, glowing and dressed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VitalsBody {
    /// How much each part is hurt, from 0 (whole) to 1 (destroyed), in the order of the game's
    /// `Part::ALL`: head, torso, left arm, right arm, left leg, right leg, left wing, right wing,
    /// left boot, right boot.
    pub harm: [f32; HARM_PARTS],
    /// Glow of an atmospheric entry around the robot, from 0 to 1.
    pub heat: f32,
    /// What the robot wears, as the game packs it: one byte for the armor in each slot (head,
    /// chest, legs, boots) and one for the backpack, 0 for none. Kept as it is.
    pub wear: [u8; WEAR_BYTES],
}

impl Body for VitalsBody {
    const KIND: Kind = Kind::Vitals;

    const MAX_LEN: usize = 16;

    /// Adds the body to `out`. A vitals record has no position, so the frame is not read.
    fn encode(&self, _: &Frame, out: &mut Vec<u8>) {
        out.extend(self.harm.map(pack_unit));
        out.push(pack_unit(self.heat));
        out.extend(self.wear);
    }

    /// Returns the body [`Body::encode`] wrote, or nothing when `bytes` has the wrong length.
    fn decode(_: &Frame, bytes: &[u8]) -> Option<Self> {
        let mut reader = Reader(bytes);
        let harm = reader.take::<HARM_PARTS>()?.map(unpack_unit);
        let [heat] = reader.take()?;
        let wear = reader.take::<WEAR_BYTES>()?;
        reader.end(Self {
            harm,
            heat: unpack_unit(heat),
            wear,
        })
    }
}
