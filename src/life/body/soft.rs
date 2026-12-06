//! Soft archetypes. Amorphous: the slime blob and the mounded blob, one soft mass of lobes on a
//! sole that spreads on the ground. Colonial: the members of a swarm, a drifting mote and a bead with
//! feelers. The swarm is many of them.

use bevy::math::{Quat, Vec3};

use super::frame::aim;
use super::make::Make;
use super::piece::piece;
use super::tune::{HUMP, HUMP_AT, LEAD, LEAD_AT, LEAD_PITCH, LOBE, LOBE_AT, SOLE, TWIST};
use super::{PartKind, ShapeKind};

/// Number of amorphous archetypes.
pub const AMORPHOUS: u8 = 2;

/// Number of colonial archetypes.
pub const COLONIAL: u8 = 2;

/// Longest swarm member in metres.
const MEMBER: f32 = 0.12;

/// Builds amorphous archetype `archetype`: 0 slime blob, 1 mounded blob. Both spread on a broad, low
/// sole whose flat underside rests on the ground, swell into a hump behind its middle and push a
/// leading lobe out in front, which carries the eyes. A mounded blob piles one or two smaller lobes
/// on its hump toward the back. Every lobe sinks deep into the one it grows from, so the hide blends
/// them into one soft mass, as the body of a slug or a sea hare.
pub fn amorphous(m: &mut Make, archetype: u8) {
    let s = m.t.size;
    let sole = Vec3::new(
        SOLE[0] * s * m.t.round,
        SOLE[1] * s,
        SOLE[2] * s * m.t.round,
    );
    let base = piece(PartKind::Blob, ShapeKind::Ball, sole).at(Vec3::Y * 0.5 * sole.y);
    let root = m.kit.add(None, base);
    let count = match archetype % AMORPHOUS {
        1 => 1 + m.rng.below(2),
        _ => 0,
    };
    humps(m, (root, sole), count);
    let front = lead(m, root, sole);
    eyes(m, front, sole * Vec3::from(LEAD));
}

/// Adds the hump of a soft body on its sole `sole` (index and extent), then `count` lobes, each smaller
/// than the one under it and set further back on it. The last one is turned about the vertical by the
/// dice, so the mass leans a little to one side.
fn humps(m: &mut Make, sole: (u8, Vec3), count: u32) {
    let twist = Quat::from_rotation_y(TWIST * m.rng.range(-1.0, 1.0) as f32);
    let mut host = sole.0;
    let mut size = sole.1 * Vec3::from(HUMP);
    let mut socket = Vec3::new(0.0, HUMP_AT.0 * sole.1.y, HUMP_AT.1 * sole.1.z);
    for n in 0..=count {
        let turn = match n == count {
            true => twist,
            false => Quat::IDENTITY,
        };
        let lobe = piece(PartKind::Blob, ShapeKind::Ball, size).at(socket);
        host = m.kit.add(Some(host), lobe.turned(turn));
        socket = Vec3::new(0.0, LOBE_AT.0 * size.y, LOBE_AT.1 * size.z);
        size *= Vec3::from(LOBE);
    }
}

/// Adds the leading lobe of a soft body low on the front of its sole `sole` of extent `extent`, its
/// front raised, and returns its index.
fn lead(m: &mut Make, sole: u8, extent: Vec3) -> u8 {
    let size = extent * Vec3::from(LEAD);
    let socket = Vec3::new(0.0, LEAD_AT.0 * extent.y, -LEAD_AT.1 * extent.z);
    let lobe = piece(PartKind::Blob, ShapeKind::Ball, size).at(socket);
    m.kit
        .add(Some(sole), lobe.turned(Quat::from_rotation_x(LEAD_PITCH)))
}

/// Adds a pair of eyes on the top front of a soft body `body` of extent `extent`.
fn eyes(m: &mut Make, body: u8, extent: Vec3) {
    let radius = (m.t.eye * 0.5 * extent.y).min(0.2 * extent.x);
    let socket = Vec3::new(0.2 * extent.x, 0.4 * extent.y, -0.3 * extent.z);
    let eye = piece(PartKind::Eye, ShapeKind::Ball, Vec3::splat(2.0 * radius)).at(socket);
    m.kit.pair([body; 2], eye.of(2, 1.0));
}

/// Builds colonial archetype `archetype`: 0 drifting mote with fins, 1 bead with a tail and feelers.
pub fn colonial(m: &mut Make, archetype: u8) {
    let s = m.t.size.min(MEMBER);
    let extent = Vec3::new(0.6 * s, 0.5 * s, s);
    let body = piece(PartKind::Torso, ShapeKind::Ball, extent).at(Vec3::Y * 0.5 * extent.y);
    let body = m.kit.add(None, body);
    match archetype % COLONIAL {
        0 => mote(m, body, s),
        _ => bead(m, body, s),
    }
}

/// Adds the pair of fins a mote rows with.
fn mote(m: &mut Make, body: u8, s: f32) {
    let fin = piece(
        PartKind::Fin,
        ShapeKind::Fan,
        Vec3::new(0.02 * s, 0.6 * s, 0.5 * s),
    )
    .at(Vec3::new(0.25 * s, 0.1 * s, 0.0))
    .turned(aim(Vec3::new(1.0, 0.3, 0.0)));
    m.kit.pair([body; 2], fin.of(1, 1.0));
}

/// Adds the tail segment and the feelers of a bead.
fn bead(m: &mut Make, body: u8, s: f32) {
    let tail = piece(
        PartKind::Segment,
        ShapeKind::Taper,
        Vec3::new(0.4 * s, 0.6 * s, 0.35 * s),
    )
    .at(Vec3::new(0.0, 0.0, 0.4 * s))
    .turned(aim(Vec3::new(0.0, -0.2, 1.0)));
    m.kit.add(Some(body), tail.of(0, 0.5));
    let feeler = piece(
        PartKind::Antenna,
        ShapeKind::Spike,
        Vec3::new(0.05 * s, 0.7 * s, 0.05 * s),
    )
    .at(Vec3::new(0.12 * s, 0.15 * s, -0.4 * s))
    .turned(aim(Vec3::new(0.4, 0.7, -1.0)));
    m.kit.pair([body; 2], feeler.of(1, 1.0));
}
