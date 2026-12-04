//! Muscle and fat masses of a skeletal body, from its donor animals: shoulder and haunch masses over
//! the hips, flight muscles at the wing roots, a neck that widens into the chest, a belly that sags by
//! mass and gravity (a smaller one under a lofted trunk, which has its own belly line), and thighs
//! thicker than the shins. Each mass stays inside its part, or bulges out
//! of it by at most [`BULGE`] of its half extent, so reach and contact, which read the plain parts,
//! stay true.

use bevy::math::Vec3;

use super::super::{Body, Part};
use super::Mass;
use super::donor::Donor;
use super::tune::{
    BELLY, BULGE, DROP, GIRDLE, NECK_IN, NECK_LONG, PAUNCH, PAUNCH_AT, PAUNCH_DROP, RISE, THIGH_AT,
    THIGH_LONG,
};

/// Returns the muscle masses of `body`, built as its donor animals `donor` with a belly sag of `sag`.
/// A body whose root hangs, as the spine of a crawler does, has none.
pub fn masses(body: &Body, donor: &Donor, sag: f32) -> Vec<Mass> {
    let mut out = Vec::new();
    let Some(torso) = body.parts.first().filter(|p| !p.shape.hangs()) else {
        return out;
    };
    girdles(body, donor, &mut out);
    out.extend(neck(body, donor));
    out.extend(match body.trunk {
        Some(_) => paunch(torso, donor, sag),
        None => belly(torso, donor, sag),
    });
    thighs(body, donor, &mut out);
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
fn inside(part: &Part, index: u8, at: Vec3, radii: Vec3) -> Mass {
    let (centre, room) = reach(part);
    let radii = radii.min(room);
    let slack = room - radii;
    Mass {
        part: index,
        at: centre + (at - centre).clamp(-slack, slack),
        radii,
    }
}

/// Adds the shoulder masses over the front hips, the haunch masses over the hind ones and the flight
/// muscles at the wing roots, on the torso. A two-legged body has haunches only.
fn girdles(body: &Body, donor: &Donor, out: &mut Vec<Mass>) {
    let torso = body.parts[0];
    let half = 0.5 * torso.size;
    let last = body.legs.iter().map(|l| l.rank).max().unwrap_or(0);
    let hip = |bone: u8| {
        body.parts
            .get(usize::from(bone))
            .filter(|p| p.parent == Some(0))
    };
    let legs = body.legs.iter().filter_map(|leg| {
        let share = match leg.rank {
            rank if rank == last => donor.haunch,
            0 => donor.shoulder,
            _ => 0.0,
        };
        hip(*leg.bones.first()?).map(|thigh| (thigh.socket, share))
    });
    let wings = body.wings.iter().flat_map(|w| w.parts);
    let wings = wings.map(|i| (body.parts[usize::from(i)].socket, donor.shoulder));
    for (root, share) in legs.chain(wings).filter(|(_, share)| *share > 0.0) {
        let at = root + Vec3::Y * RISE * half.y;
        out.push(inside(&torso, 0, at, half * GIRDLE * share));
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

/// Adds a muscle on every thigh, [`THIGH_AT`] down it, as wide as the donors' share of the shin width.
fn thighs(body: &Body, donor: &Donor, out: &mut Vec<Mass>) {
    if donor.thigh <= 0.0 {
        return;
    }
    for leg in &body.legs {
        let &[thigh, shin, ..] = leg.bones.as_slice() else {
            continue;
        };
        let upper = body.parts[usize::from(thigh)];
        let width = donor.thigh * body.parts[usize::from(shin)].size.x;
        let long = upper.size.y;
        let radii = Vec3::new(width, THIGH_LONG * long, width);
        out.push(inside(&upper, thigh, Vec3::NEG_Y * THIGH_AT * long, radii));
    }
}
