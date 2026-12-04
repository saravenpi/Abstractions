//! The brace: how a body holds itself while it prepares and makes an attack, laid over the walk. The
//! body is lowered or raised on its legs, its weight moved along its heading, pitched about its middle
//! or its hind hips, rolled, and turned about its hips. The feet stay where the gait planted them, so
//! the legs bend to meet the hips; a body that spins turns its feet's rest with it, so they step. The
//! part that strikes moves by turning its joints, never by sliding: the neck bends back and throws the
//! head out along its reach, the front legs lift and strike, the hind legs tuck, the tail swings about
//! its root, the wings fold. A body that draws a breath swells its chest. The braced body is kept over
//! its floor and under its roof (see [`super::keep`]).

use bevy::math::{Quat, Vec3};

use super::curve::tune::DIVE;
use super::keep::{aft, kept};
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
    /// Radians the tail lifts about its root, tip up; negative whips it down.
    pub flick: f32,
    /// How far the jaw opens for a bite, 0 shut to 1 wide.
    pub gape: f32,
    /// Metres per metre ahead the thrown head drops more than at ease, to go for a target lower than
    /// the neck; negative for one that is higher.
    pub dip: f32,
    /// How much wider and taller the chest is with the breath it holds, as a share of its size.
    pub swell: f32,
    /// The side whose front foot alone lifts and strikes, -1 left or 1 right, or 0 for both.
    pub only: i8,
    /// How high the front foot of the other side stays lifted while `only` strikes, as a share of
    /// the leg: a rear brings its forefeet down one after the other.
    pub late: f32,
    /// How far the hips rise, as a share of the hip height: a leap in the air.
    pub rise: f32,
    /// Share of the pitch taken about the hind hips instead of the middle: 1 rears on the hind legs.
    pub pivot: f32,
    /// Radians the body rolls about its length, positive lifting the right side.
    pub roll: f32,
    /// Radians the body turns about the up of its ground, its feet stepping after it: a spin.
    pub turn: f32,
    /// How high every leg behind the front ones is lifted, as a share of the leg.
    pub hind: f32,
    /// How much flatter and wider the torso is as it lands, as a share of its size.
    pub squash: f32,
    /// How far the wings are folded back along the body, 0 spread to 1 folded.
    pub fold: f32,
    /// Metres from the floor to the roof over the body, in a cave; none in the open.
    pub room: Option<f32>,
}

impl Brace {
    /// Returns true for a body at ease, whatever room it has.
    pub fn at_ease(&self) -> bool {
        *self
            == Self {
                room: self.room,
                ..Self::default()
            }
    }

    /// Returns the brace with every amount that has no meaning below zero held at zero or more: a
    /// counter-move never sinks the hips, folds the wings or shuts the jaw past shut.
    pub fn sane(self) -> Self {
        Self {
            drop: self.drop.max(0.0),
            lift: self.lift.max(0.0),
            late: self.late.max(0.0),
            hind: self.hind.max(0.0),
            rise: self.rise.max(0.0),
            gape: self.gape.clamp(0.0, 1.0),
            swell: self.swell.max(0.0),
            squash: self.squash.max(0.0),
            fold: self.fold.clamp(0.0, 1.0),
            ..self
        }
    }

    /// Returns `turn` spun by this brace about its own up.
    pub fn spun(&self, turn: Quat) -> Quat {
        turn * Quat::from_rotation_y(self.turn)
    }

    /// Returns the root `(place, turn)` of a body of hip height `height`, its hind hips `aft` metres
    /// behind its middle, as this brace holds it: the hips, or the hind hips for a [`Brace::pivot`],
    /// are the pivot of the pitch, the roll and the turns, then lowered by [`Brace::drop`], raised by
    /// [`Brace::rise`] and moved by [`Brace::shift`] along the heading.
    pub fn placed(&self, (place, turn): Place, (height, aft): (f32, f32)) -> Place {
        if self.at_ease() {
            return (place, turn);
        }
        let tilt = Quat::from_rotation_x(self.pitch) * Quat::from_rotation_z(self.roll);
        let held = Quat::from_rotation_y(self.yaw) * self.spun(turn) * tilt;
        let hips = Vec3::new(0.0, height, aft * self.pivot);
        let moved = turn * Vec3::Z * self.shift + Vec3::Y * (self.rise - self.drop) * height;
        (place + turn * hips - held * hips + moved, held)
    }

    /// Returns the turn of a wing on `side` flapping at `wing` radians on a body turned `turn`: the
    /// flap fades and the wing sweeps back along the body as it folds.
    pub fn folded(&self, side: i8, wing: f32, turn: Quat) -> Quat {
        let side = f32::from(side);
        let back = Quat::from_axis_angle(turn * Vec3::Y, -DIVE.1 * self.fold * side);
        back * Quat::from_axis_angle(turn * Vec3::Z, wing * side * (1.0 - self.fold))
    }
}

/// Returns the brace of `m`, for a body of hip height `height`, with the jolt of its last blow on
/// top while it lasts.
pub fn jolted(m: &Motion, height: f32) -> Brace {
    m.jolt.map_or(m.brace, |jolt| jolt.over(m.brace, height))
}

/// Returns the root every part of `body` in `m` hangs from: the drawn root raised by the call it
/// makes and pushed by the blow it flinches from, then held as its brace and the jolt of a blow
/// hold it, kept over its floor and under its roof. The pose and the chains both start from it, so a
/// crouch, a rear, a flinch or a buckle carries the neck and the tail with the torso, while the legs
/// reach from the moved hips to the feet that stay planted. A roller is rigid: it is held as it
/// rolls, so no crouch, call or blow tilts it into the ground.
pub fn held(m: &Motion, body: &Body) -> Place {
    if body.locomotion == Locomotion::Tumble {
        return (m.root.place, m.root.turn);
    }
    let song = m.song.as_ref().filter(|s| s.live());
    let raise = song.map_or(0.0, |s| s.raise(body.height));
    let root = (m.root.place + Vec3::Y * raise + m.push, m.root.turn);
    let brace = jolted(m, body.height);
    if brace.at_ease() {
        return root;
    }
    let braced = brace.placed(root, (body.height, aft(&m.frame.rest, body)));
    match body.locomotion {
        Locomotion::Walk | Locomotion::Slither => kept(
            braced,
            (root, (m.root.place, m.root.turn)),
            (body, brace.room),
        ),
        _ => braced,
    }
}

/// Returns the point leg `leg` of `m` reaches for, `foot` being where it stands and `reach` its whole
/// length. A front leg is lifted by the brace's lift and thrown ahead along its ground by its claw
/// when the brace moves its side, or held up by its late lift while the other side strikes. Every leg
/// behind is lifted by its hind lift. The leg solver keeps every bone its length.
pub fn pawed(m: &Motion, leg: &Leg, foot: Vec3, reach: f32) -> Vec3 {
    let b = &m.brace;
    if leg.rank != 0 {
        return foot + Vec3::Y * b.hind * reach;
    }
    let (lift, claw) = match b.only {
        0 => (b.lift, b.claw),
        side if side == leg.side => (b.lift, b.claw),
        _ => (b.late, 0.0),
    };
    let ahead = m.root.turn * Vec3::NEG_Z;
    foot + (Vec3::Y * lift + ahead * claw) * reach
}
