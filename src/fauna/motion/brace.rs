//! The brace: how a body holds itself while it prepares and makes an attack, laid over the walk. The
//! body is lowered on its legs, its weight moved along its heading, pitched and turned about its
//! hips. The feet stay where the gait planted them, so the legs bend to meet the hips. The part that
//! strikes moves by turning its joints, never by sliding: the neck bends back and throws the head out
//! along its reach, the front legs lift and strike, the tail swings about its root. A body that draws
//! a breath swells its chest.

use bevy::math::{Quat, Vec3};

use super::rest::Place;
use super::rig::Motion;
use crate::life::body::{Body, Leg, Locomotion};

/// How a body is held for an attack. All zero is a body at ease.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Brace {
    /// How far the hips drop, as a share of the hip height.
    pub drop: f32,
    /// Metres the weight moves back along the heading; negative forward.
    pub shift: f32,
    /// Radians the body pitches about the hips, positive nose up.
    pub pitch: f32,
    /// Radians the body turns about the vertical through the hips.
    pub yaw: f32,
    /// Radians the neck is drawn back about its root, positive back and up, negative head down.
    pub neck: f32,
    /// How far the head is thrown out along the reach of the neck, 0 at rest to 1 at full stretch.
    pub reach: f32,
    /// How high the front feet are lifted, as a share of the leg.
    pub lift: f32,
    /// How far the front feet strike ahead of where they stand, as a share of the leg.
    pub claw: f32,
    /// Radians the tail swings to the right about its root.
    pub lash: f32,
    /// How far the jaw opens for a bite, 0 shut to 1 wide.
    pub gape: f32,
    /// Metres per metre ahead the thrown head drops more than at ease, to go for a target lower than
    /// the neck; negative for one that is higher.
    pub dip: f32,
    /// How much wider and taller the chest is with the breath it holds, as a share of its size.
    pub swell: f32,
    /// The side whose front foot alone lifts and strikes, -1 left or 1 right, or 0 for both.
    pub only: i8,
}

impl Brace {
    /// Returns true for a body at ease.
    pub fn at_ease(&self) -> bool {
        *self == Self::default()
    }

    /// Returns the root `(place, turn)` of a body of hip height `height` as this brace holds it: the
    /// hips are the pivot of the pitch and the turn, then lowered by [`Brace::drop`] and moved by
    /// [`Brace::shift`] along the heading.
    pub fn placed(&self, (place, turn): (Vec3, Quat), height: f32) -> (Vec3, Quat) {
        if self.at_ease() {
            return (place, turn);
        }
        let held = Quat::from_rotation_y(self.yaw) * turn * Quat::from_rotation_x(self.pitch);
        let hips = Vec3::Y * height;
        let moved = turn * Vec3::Z * self.shift - Vec3::Y * self.drop * height;
        (place + turn * hips - held * hips + moved, held)
    }
}

/// Returns the brace of `m`, for a body of hip height `height`, with the jolt of its last blow on
/// top while it lasts.
pub fn jolted(m: &Motion, height: f32) -> Brace {
    m.jolt.map_or(m.brace, |jolt| jolt.over(m.brace, height))
}

/// Returns the root every part of `body` in `m` hangs from: the drawn root raised by the call it
/// makes and pushed by the blow it flinches from, then held as its brace and the jolt of a blow
/// hold it. The pose and the chains both start from it, so a crouch, a rear, a flinch or a buckle
/// carries the neck and the tail with the torso, while the legs reach from the moved hips to the
/// feet that stay planted. A roller is rigid: it is held
/// as it rolls, so no crouch, call or blow tilts it into the ground.
pub fn held(m: &Motion, body: &Body) -> Place {
    if body.locomotion == Locomotion::Tumble {
        return (m.root.place, m.root.turn);
    }
    let song = m.song.as_ref().filter(|s| s.live());
    let raise = song.map_or(0.0, |s| s.raise(body.height));
    let root = m.root.place + Vec3::Y * raise + m.push;
    jolted(m, body.height).placed((root, m.root.turn), body.height)
}

/// Returns the point front leg `leg` of `m` reaches for, `foot` being where it stands and `reach` its
/// whole length: lifted by the brace's lift and thrown ahead along the heading by its claw, when the
/// brace moves its side. Other legs stand where they are. The leg solver keeps every bone its length.
pub fn pawed(m: &Motion, leg: &Leg, foot: Vec3, reach: f32) -> Vec3 {
    let still = m.brace.lift == 0.0 && m.brace.claw == 0.0;
    let other = m.brace.only != 0 && m.brace.only != leg.side;
    if leg.rank != 0 || still || other {
        return foot;
    }
    let ahead = (m.root.turn * Vec3::NEG_Z).with_y(0.0).normalize_or_zero();
    foot + (Vec3::Y * m.brace.lift + ahead * m.brace.claw) * reach
}
