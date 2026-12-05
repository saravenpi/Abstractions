//! The regions of a body: back, flank, belly, throat, inner limb, foot, face, tail tip, crest, sail and
//! weapon, read from the part a point follows, how far along it the point is and which way it faces.

use bevy::math::{Quat, Vec3};

use super::Spot;
use super::tune::{BACK_LIFT, CREST_LIFT, INNER_FACING, LOW_LEG, TAIL_TIP};
use crate::life::body::{Body, PartKind, ShapeKind, frame};

/// A region of a body, which its colour follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    /// The upper side of the trunk, the neck, the tail and the wings.
    Back,
    /// The sides, and the outer side of the limbs.
    Flank,
    /// The underside of the trunk, the tail and the wings.
    Belly,
    /// The underside of the neck, the chin and the lower jaw.
    Throat,
    /// The side of a limb that faces the body.
    Inner,
    /// The feet and the lower legs.
    Foot,
    /// The head above the chin, the jaw and the feelers.
    Face,
    /// The end of the tail.
    TailTip,
    /// The ridge along the spine.
    Crest,
    /// A sail, a fan, a fin or a mane that stands on the midline.
    Sail,
    /// A horn, a tusk, a spine or a spike.
    Weapon,
}

/// What the paint of a body needs to know of one part: what it is, where it sits at rest, and where
/// it lies along the tail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    /// What the part is.
    pub kind: PartKind,
    /// Its silhouette.
    pub shape: ShapeKind,
    /// -1 left, 0 centre, 1 right.
    pub side: i8,
    /// Its extent: width, length along its axis, depth.
    pub size: Vec3,
    /// Its place and turn in the body frame at rest.
    pub rest: (Vec3, Quat),
    /// Its place in the tail chain and the number of links, for a tail link.
    pub tail: Option<(u8, u8)>,
}

impl Bone {
    /// Returns the bone of part `index` of `body`, which must have that part.
    pub fn of(body: &Body, index: usize) -> Self {
        let part = &body.parts[index];
        let tail = body.tail.as_ref().and_then(|chain| {
            let at = chain.parts.iter().position(|&p| usize::from(p) == index)?;
            Some((at as u8, chain.parts.len() as u8))
        });
        Self {
            kind: part.kind,
            shape: part.shape,
            side: part.side,
            size: part.size,
            rest: frame(&body.parts, index),
            tail,
        }
    }

    /// Returns the spot of part `index` at `p` facing `normal`, both in the frame of the part.
    pub fn spot(&self, index: u8, p: Vec3, normal: Vec3) -> Spot {
        let (at, turn) = self.rest;
        let along = match self.shape.hangs() {
            true => -p.y / self.size.y.max(1e-4),
            false => 0.5 - p.z / self.size.z.max(1e-4),
        };
        Spot {
            at: at + turn * p,
            normal: (turn * normal).normalize_or(Vec3::Y),
            part: index,
            along: along.clamp(0.0, 1.0),
        }
    }

    /// Returns the region of `spot` on this part.
    pub fn region(&self, spot: &Spot) -> Region {
        let lift = spot.normal.y;
        match self.kind {
            PartKind::Horn => Region::Weapon,
            PartKind::Fin | PartKind::Wing | PartKind::Plate if self.sail() => Region::Sail,
            PartKind::Head | PartKind::Jaw | PartKind::Antenna => face(self.kind, lift),
            PartKind::Foot => Region::Foot,
            PartKind::Shin if spot.along > LOW_LEG => Region::Foot,
            PartKind::Thigh | PartKind::Shin | PartKind::Tentacle => self.limb(spot),
            _ => self.trunk(spot),
        }
    }

    /// Returns true when this part is a sail: a fin or a wing on the midline, or a plate that is a
    /// fan there. A dome, a club or a shoulder plate is armour, not a sail.
    fn sail(&self) -> bool {
        self.side == 0 && (self.shape == ShapeKind::Fan || self.kind != PartKind::Plate)
    }

    /// Returns the region of `spot` on a limb: its inner side faces the body midline.
    fn limb(&self, spot: &Spot) -> Region {
        match spot.normal.x * f32::from(self.side) < -INNER_FACING {
            true => Region::Inner,
            false => Region::Flank,
        }
    }

    /// Returns the region of `spot` on the trunk, the neck, the tail, a wing or a fin.
    fn trunk(&self, spot: &Spot) -> Region {
        let lift = spot.normal.y;
        let spine = matches!(
            self.kind,
            PartKind::Torso
                | PartKind::Pelvis
                | PartKind::Neck
                | PartKind::Tail
                | PartKind::Segment
        );
        let tip = self.tail.is_some_and(|(at, links)| {
            (f32::from(at) + spot.along) / f32::from(links.max(1)) > TAIL_TIP
        });
        match lift {
            _ if tip => Region::TailTip,
            l if spine && l > CREST_LIFT => Region::Crest,
            l if l > BACK_LIFT => Region::Back,
            l if l < -BACK_LIFT && self.kind == PartKind::Neck => Region::Throat,
            l if l < -BACK_LIFT => Region::Belly,
            _ => Region::Flank,
        }
    }
}

/// Returns the region of a point of the head, the jaw or a feeler of `kind` facing `lift` up: its
/// underside is the throat and the chin, the rest the face.
fn face(kind: PartKind, lift: f32) -> Region {
    let chin = match kind {
        PartKind::Jaw => lift < 0.0,
        _ => lift < -BACK_LIFT,
    };
    match chin {
        true => Region::Throat,
        false => Region::Face,
    }
}
