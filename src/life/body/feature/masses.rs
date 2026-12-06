//! Muscle and fat masses of a skeletal body, from its donor animals: shoulders and haunches laid
//! against the trunk (`girdle`), flight muscles at the wing roots, a neck that widens into the chest, a
//! belly that sags by mass and gravity (a smaller one under a lofted trunk, which has its own belly
//! line), thighs thicker than the shins, and the joints and the feet of the legs (`foot`). Each mass
//! but a foot stays inside its part, or bulges out of it by at most [`BULGE`] of its half extent, so
//! reach and contact, which read the plain parts, stay true.

use bevy::math::Vec3;

use super::super::{Body, Part};
use super::Mass;
use super::donor::Donor;
use super::foot::{feet, joints};
use super::girdle::{girdles, wings};
use super::tune::{
    BELLY, BULGE, DROP, NECK_IN, NECK_LONG, PAUNCH, PAUNCH_AT, PAUNCH_DROP, THIGH_AT, THIGH_LONG,
};

/// Returns the muscle masses of `body`, built as its donor animals `donor` with a belly sag of `sag`.
/// A body whose root hangs, as the spine of a crawler does, has none.
pub fn masses(body: &Body, donor: &Donor, sag: f32) -> Vec<Mass> {
    let mut out = Vec::new();
    let Some(torso) = body.parts.first().filter(|p| !p.shape.hangs()) else {
        return out;
    };
    girdles(body, donor, &mut out);
    wings(body, donor, &mut out);
    out.extend(neck(body, donor));
    out.extend(match body.trunk {
        Some(_) => paunch(torso, donor, sag),
        None => belly(torso, donor, sag),
    });
    thighs(body, donor, &mut out);
    feet(body, donor.stance, &mut out);
    out
}

/// Returns the centre of the plain extent of `part` in its own frame, and how far a mass may reach
/// from it along each axis.
fn reach(part: &Part) -> (Vec3, Vec3) {
    let centre = match part.shape.hangs() {
        true => Vec3::new(0.0, -0.5 * part.size.y, 0.0),
        false => Vec3::ZERO,
    };
    (centre, 0.5 * part.size * (1.0 + BULGE))
}

/// Returns a mass on `part`, at index `index`, of half axes `radii` centred as near `at` as it can be
/// while it stays within the [`reach`] of the part.
pub(super) fn inside(part: &Part, index: u8, at: Vec3, radii: Vec3) -> Mass {
    let (centre, room) = reach(part);
    let radii = radii.min(room);
    let slack = room - radii;
    Mass {
        part: index,
        at: centre + (at - centre).clamp(-slack, slack),
        radii,
        foot: false,
    }
}

/// Returns the mass at the root of the neck, where it widens into the chest, when the neck grows from
/// a round or boxy part.
fn neck(body: &Body, donor: &Donor) -> Option<Mass> {
    let root = *body.neck.as_ref()?.parts.first()?;
    let link = body.parts[usize::from(root)];
    let host = link.parent?;
    let base = &body.parts[usize::from(host)];
    let width = donor.neck * link.size.x;
    let radii = Vec3::new(width, width, NECK_LONG * width);
    let wide = donor.neck > 0.0 && !base.shape.hangs();
    wide.then(|| inside(base, host, link.socket * NECK_IN, radii))
}

/// Returns the belly under `torso`, dropped by `sag` times the share of its donors.
fn belly(torso: &Part, donor: &Donor, sag: f32) -> Option<Mass> {
    let half = 0.5 * torso.size;
    let radii = half * BELLY;
    let drop = half.y - radii.y + DROP * sag * donor.belly * half.y;
    let at = Vec3::new(0.0, -drop, 0.0);
    (donor.belly > 0.0).then(|| inside(torso, 0, at, radii))
}

/// Returns the belly under the lofted trunk drawn over `torso`, which already has its belly line: a
/// smaller mass under the ribs that hides inside the trunk at rest and hangs out of it by `sag` times
/// the share of its donors.
fn paunch(torso: &Part, donor: &Donor, sag: f32) -> Option<Mass> {
    let half = 0.5 * torso.size;
    let radii = half * PAUNCH;
    let floor = PAUNCH_AT.y + PAUNCH_DROP * sag * donor.belly;
    let at = Vec3::new(0.0, radii.y - floor * half.y, PAUNCH_AT.z * half.z);
    (donor.belly > 0.0).then(|| inside(torso, 0, at, radii))
}

/// Adds a muscle on every thigh, [`THIGH_AT`] down it, as wide as the donors' share of the shin width
/// and as much longer from front to back as the thigh itself is, then the joints of the leg under it.
fn thighs(body: &Body, donor: &Donor, out: &mut Vec<Mass>) {
    if donor.thigh <= 0.0 {
        return;
    }
    joints(body, out);
    for leg in &body.legs {
        let &[thigh, shin, ..] = leg.bones.as_slice() else {
            continue;
        };
        let upper = body.parts[usize::from(thigh)];
        let width = donor.thigh * body.parts[usize::from(shin)].size.x;
        let long = upper.size.y;
        let deep = width * upper.size.z / upper.size.x.max(1e-4);
        let radii = Vec3::new(width, THIGH_LONG * long, deep);
        out.push(inside(&upper, thigh, Vec3::NEG_Y * THIGH_AT * long, radii));
    }
}
