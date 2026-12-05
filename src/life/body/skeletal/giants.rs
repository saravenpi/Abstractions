//! Giant and predatory skeletal archetypes: the armoured siege charger, the apex theropod predator,
//! the skeletal hexapod stalker and the sail-backed behemoth.

use bevy::math::Vec3;

use super::super::feature::armour;
use super::super::head::{head, horns, jawed};
use super::super::leg::{LegSpec, REACH, legs, set, spaced, stance};
use super::super::make::Make;
use super::super::piece::piece;
use super::super::trunk::{DROOP, club, neck, sail, tail};
use super::super::{FeatureKind, Knee, PartKind, ShapeKind};
use super::girdle::{four, seated};
use super::torso::{draw, dress};
use super::tune::{BEHEMOTH, CHARGER, HEADS, HEAVY};
use super::{LEG, biped};

/// Returns whether the body under construction already lists a feature of `kind`.
pub(super) fn has(m: &Make, kind: FeatureKind) -> bool {
    m.kit.body.features.iter().any(|f| f.kind == kind)
}

/// Builds an armoured siege charger: a wide round or boxy body on thick pillar legs, horned skull,
/// a row of low armour plates along the back and a heavy clubbed tail.
pub(super) fn charger(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = CHARGER * Vec3::new(girth, girth, m.vary(0.1)) * s;
    let leg = 0.78 * LEG * s * m.t.reach * m.vary(0.1);
    let trunk = draw(m, [1, 1, 0, 0]);
    let (torso, extent) = four(m, trunk.part(extent), (leg, 0.085 * s * m.t.thick), &HEAVY);
    let socket = Vec3::new(0.0, 0.12 * extent.y, -0.44 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, 0.35, -1.0)),
        (1, 0.27 * s * m.t.append),
    );
    let skull = head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[4] * extent.z);
    if !has(m, FeatureKind::Horn) {
        horns(m, skull, Vec3::splat(0.32 * s), 1.3);
    }
    armour(m);
    let tail_at = Vec3::new(0.0, 0.1 * extent.y, 0.46 * extent.z);
    tail(m, torso, (tail_at, DROOP), (2, 0.55 * s * m.t.append));
    let end = m
        .kit
        .body
        .tail
        .as_ref()
        .and_then(|t| t.parts.last().copied().zip(t.lengths.last().copied()));
    if let Some((tip, len)) = end
        && !has(m, FeatureKind::Spike)
    {
        club(m, tip, len);
    }
}

/// Builds an apex theropod predator: a heavy-jawed biped on muscular three-bone legs with a long
/// balancing tail and, on some, a sail along the back. It has no forelimbs: the pair of spikes that
/// stood for them left the chest like thorns. Its first leg joint points back: with the knee forward
/// its leg went straight at a sprint up a steep slope and the knee flipped
/// (`fauna::motion::tests_legs::grown_legs_keep_their_lengths_and_knees`).
pub(super) fn theropod(m: &mut Make) {
    let s = m.t.size;
    let leg = 0.76 * s * m.t.reach * m.vary(0.1);
    let extent = Vec3::new(0.36, 0.4 * m.t.hide, 0.72 / m.t.round) * s * m.t.round;
    let bones = (leg, [0.35, 0.39, 0.26], 0.065 * s * m.t.thick);
    let torso = biped(m, extent, bones, Knee::Back);
    let trunk = draw(m, [1, 0, 1, 0]);
    dress(m, torso, extent, trunk);
    let socket = Vec3::new(0.0, 0.28 * extent.y, -0.42 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, 0.7, -1.0)),
        (2, 0.42 * s * m.t.append),
    );
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[5] * extent.z);
    let tail_at = Vec3::new(0.0, 0.1 * extent.y, 0.46 * extent.z);
    tail(m, torso, (tail_at, DROOP), (3, 0.9 * s * m.t.append));
    if m.chance(0.35) {
        sail(m, torso, extent, 0.28 * s * m.t.append);
    }
}

/// Builds a skeletal hexapod stalker: a sleek body on six wide-striding legs, a short neck held low
/// and forward with a horned head, and a long whip tail. Its three pairs of hips stand 0.38 of the
/// trunk apart, each moved in from the side only: sunk toward the middle of the trunk, the end pairs
/// came to stand against the middle pair.
pub(super) fn basilisk(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = Vec3::new(0.34 * s * girth, 0.28 * s * girth, 0.86 * s * m.vary(0.1));
    let leg = 0.72 * s * m.t.reach * m.vary(0.1);
    let splay = 0.32 * leg;
    let body =
        piece(PartKind::Torso, ShapeKind::Ball, extent).at(Vec3::Y * stance(REACH, leg, splay));
    let torso = m.kit.add(None, body);
    let mut spec = LegSpec {
        hip: Vec3::new(0.35 * extent.x, 0.0, 0.0),
        bones: [0.46 * leg, 0.54 * leg, 0.0],
        radius: spaced(0.042 * s * m.t.thick, 0.38 * extent.z),
        knee: Knee::Out,
        out: Vec3::X * splay,
        rank: 0,
        shapes: [ShapeKind::Taper; 2],
    };
    for (rank, z) in [-0.38, 0.0, 0.38].into_iter().enumerate() {
        let side = Vec3::new(0.35 * extent.x, 0.0, z * extent.z);
        (spec.hip, spec.rank) = (seated(m, &body, side, spec.radius), rank as u8);
        set(&mut m.kit, torso, &spec, None);
    }
    let socket = Vec3::new(0.0, 0.22 * extent.y, -0.44 * extent.z);
    let at = (socket, Vec3::new(0.0, 0.35, -1.0));
    let (tip, link) = neck(m, torso, at, (2, 0.45 * s * m.t.append));
    let skull = head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[6] * extent.z);
    if !has(m, FeatureKind::Horn) && !jawed(m.guild) {
        horns(m, skull, Vec3::splat(0.26 * s), 1.1);
    }
    let tail_at = Vec3::new(0.0, 0.1 * extent.y, 0.46 * extent.z);
    tail(m, torso, (tail_at, DROOP), (2, 0.8 * s * m.t.append));
}

/// Builds a sail-backed behemoth: a massive quadruped, round or humped, with a tall dorsal spine
/// sail, a short sturdy neck held forward and a long sweeping tail.
pub(super) fn behemoth(m: &mut Make) {
    let (s, girth) = (m.t.size, m.t.round * m.t.hide);
    let extent = BEHEMOTH * Vec3::new(girth, girth, m.vary(0.1)) * s;
    let leg = 1.15 * LEG * s * m.t.reach * m.vary(0.1);
    let trunk = draw(m, [1, 0, 0, 1]);
    let (torso, extent) = four(m, trunk.part(extent), (leg, 0.08 * s * m.t.thick), &HEAVY);
    dress(m, torso, extent, trunk);
    sail(m, torso, extent, 0.48 * s * m.t.append);
    let at = (
        Vec3::new(0.0, 0.25 * extent.y, -0.44 * extent.z),
        Vec3::new(0.0, 0.4, -1.0),
    );
    let (tip, link) = neck(m, torso, at, (2, 0.4 * s * m.t.append));
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[7] * extent.z);
    let tail_at = Vec3::new(0.0, 0.12 * extent.y, 0.46 * extent.z);
    tail(m, torso, (tail_at, DROOP), (3, 0.8 * s * m.t.append));
}
