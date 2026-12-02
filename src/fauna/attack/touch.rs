//! Contact: whether a drawn part of an animal touches a robot. Each part is a rod, a segment with a
//! thickness, laid where the pose of the body draws its mesh, and the robot is the rods of the
//! plates of its drawn body as it is posed, its hurtboxes. A blow lands only when the two are within
//! a hand of each other, so nothing strikes from where the body shows nothing.

use bevy::math::Vec3;

pub use crate::combat::shape::{apart, nearest};
use crate::combat::{Blow, Capsule};

use super::kinds::Kind;
use crate::fauna::motion::Placed;
use crate::life::body::{Body, Leg, Part, PartKind, ShapeKind};
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// A segment with a thickness: the room a drawn part or a standing robot fills, the capsule every
/// side of a fight shares.
pub type Rod = Capsule;

/// Returns the rod of a robot standing upright along +Y with the middle of its body at `at`.
pub fn standing(at: Vec3) -> Rod {
    let half = Vec3::Y * 0.5 * BODY_LENGTH;
    Rod {
        from: at - half,
        to: at + half,
        radius: BODY_RADIUS,
    }
}

/// Returns the rod that fills the mesh of `part` drawn at `placed`: a part that hangs from its socket
/// runs along its own -Y to its tip, as thick as its mean width, a spike half that; a block or a ball
/// lies along its longest side, as thick as the mean of the two others.
pub fn rod(part: &Part, (at, turn, scale): Placed) -> Rod {
    let size = part.size * scale;
    if part.shape.hangs() {
        let thin = match part.shape {
            ShapeKind::Spike => 0.5,
            _ => 0.5 * (1.0 + part.taper.clamp(0.0, 1.0)),
        };
        let radius = (0.25 * (size.x + size.z) * thin).min(0.5 * size.y);
        let to = at - turn * Vec3::Y * (size.y - radius);
        return Rod {
            from: at,
            to,
            radius,
        };
    }
    let half = 0.5 * size;
    let long = half.max_element();
    let radius = 0.5 * (half.x + half.y + half.z - long);
    let axis = if half.x >= half.y && half.x >= half.z {
        Vec3::X
    } else if half.y >= half.z {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let reach = turn * axis * (long - radius).max(0.0);
    Rod {
        from: at - reach,
        to: at + reach,
        radius,
    }
}

/// Returns true when part `index` of `body` carries the blow of an attack of `kind`: the head and the
/// jaw bite and lunge, the head, the horns and the chest behind them charge, the tail sweeps, the
/// front legs swipe, and every leg and the trunk over them trample.
pub fn carries(kind: Kind, body: &Body, index: usize) -> bool {
    let Some(part) = body.parts.get(index) else {
        return false;
    };
    let bone = |leg: &Leg| leg.bones.iter().any(|&b| usize::from(b) == index);
    let leg = |front: bool| body.legs.iter().any(|l| (l.rank == 0 || !front) && bone(l));
    let head = matches!(part.kind, PartKind::Head | PartKind::Jaw);
    let chest = matches!(
        part.kind,
        PartKind::Horn | PartKind::Neck | PartKind::Torso | PartKind::Pelvis
    );
    match kind {
        Kind::Bite | Kind::Lunge => head,
        Kind::Charge => head || chest,
        Kind::Sweep => part.kind == PartKind::Tail,
        Kind::Swipe => leg(true),
        Kind::Trample => leg(false) || chest,
    }
}

/// Returns the least air in metres between the parts of `body` that `strikes` keeps, drawn as `pose`,
/// and the hurtboxes `target` of a robot, in the frame of the pose. It is infinite with no such part.
pub fn gap_to(
    body: &Body,
    pose: &[Placed],
    target: &[Rod],
    strikes: impl Fn(usize) -> bool,
) -> f32 {
    let parts = body.parts.iter().zip(pose).enumerate();
    parts
        .filter(|&(i, _)| strikes(i))
        .flat_map(|(_, (part, placed))| {
            let rod = rod(part, *placed);
            target.iter().map(move |hurt| apart(&rod, hurt))
        })
        .fold(f32::INFINITY, f32::min)
}

/// Returns the least air in metres between the parts of `body` that `strikes` keeps, drawn as `pose`,
/// and a robot standing upright whose middle is at `robot`, in the frame of the pose: the robot as
/// its capsule, for a robot whose drawn body is not at hand.
pub fn gap(body: &Body, pose: &[Placed], robot: Vec3, strikes: impl Fn(usize) -> bool) -> f32 {
    gap_to(body, pose, &[standing(robot)], strikes)
}

/// Returns `boxes`, when there are, with each end moved by `into`: the hurtboxes of a robot in
/// render space carried into the frame of an animal.
pub fn framed<const N: usize>(
    boxes: Option<&[Rod; N]>,
    into: impl Fn(Vec3) -> Vec3,
) -> Option<[Rod; N]> {
    Some(boxes?.map(|b| Rod {
        from: into(b.from),
        to: into(b.to),
        radius: b.radius,
    }))
}

/// Returns the kind of blow an attack of `kind` lands: jaws bite, a forelimb claws, the rest strike
/// with the mass of the body.
pub fn blow_of(kind: Kind) -> Blow {
    match kind {
        Kind::Bite | Kind::Lunge => Blow::Bite,
        Kind::Swipe => Blow::Claw,
        Kind::Charge | Kind::Sweep | Kind::Trample => Blow::Blunt,
    }
}
