//! Tests of the lofted trunk on built bodies: every leg, neck and tail roots inside it, a grazer has
//! withers over a dipped back, a chest deeper than wide and a flank tucked over it, and a body without
//! a loft keeps the plain solids it had.

use bevy::math::Vec3;

use super::field::Field;
use super::solid::Solid;
use super::{Grain, shape};
use crate::life::body::tests::{PLANET, every, kind, world};
use crate::life::body::{Body, PartKind, build, frames};
use crate::life::{Guild, Habitat, Plan};

/// Thinnest radius of the solids compared, metres.
const THIN: f32 = 0.005;

/// Returns the grazer of `seed`: skeletal archetype 0 at 300 kg on a home-like world.
fn grazer(seed: u64) -> Body {
    let (role, history) = kind(Guild::Grazer, Habitat::Ground, 300.0);
    build(
        (PLANET, seed),
        (Plan::Skeletal, 0),
        &role,
        &history,
        &world(1.0, 1.0, 288.0),
    )
}

/// Returns the points of the near hide of the trunk and the tail alone of `body` that follow the
/// torso, in the frame of the torso over its half extents, and one cell of the hide over the half
/// length. Nothing for a body with a hump or hips on its trunk, without a tail, or without a hide.
fn outline(body: &Body) -> Option<(Vec<Vec3>, f32)> {
    let tail = body.tail.as_ref()?;
    let extra = |p: &PartKind| matches!(p, PartKind::Torso | PartKind::Pelvis);
    if body.parts.iter().skip(1).any(|p| extra(&p.kind)) {
        return None;
    }
    let kept = tail.parts.iter().fold(1u64, |m, &i| m | 1 << i);
    let hide = shape(body, Grain::Near, !kept)?;
    let (at, turn) = frames(&body.parts)[0];
    let half = 0.5 * body.parts[0].size;
    let own = (0..hide.points.len()).filter(|&i| hide.joints[i][0] == 0);
    let points = own.map(|i| turn.inverse() * (hide.points[i] - at) / half);
    Some((points.collect(), hide.cell / half.z))
}

/// Returns the lowest and highest corners of the box of the `points` within `slab` of `along` on Z.
fn span(points: &[Vec3], along: f32, slab: f32) -> (Vec3, Vec3) {
    let near = points.iter().filter(|p| (p.z - along).abs() <= slab);
    near.fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)))
}

#[test]
fn every_limb_of_a_lofted_trunk_roots_inside_it() {
    let mut roots = 0;
    every(|body, form, _| {
        let lofted = body.trunk.as_ref();
        let field = lofted.and_then(|_| Field::of(body, Grain::Near, 0, 1.0));
        let Some(field) = field else {
            return;
        };
        let at = frames(&body.parts);
        let trunk = field.solids.iter().position(|s| s.part == 0 && !s.mass);
        let limb = |s: &&Solid| {
            let rooted = matches!(s.kind, PartKind::Thigh | PartKind::Neck | PartKind::Tail);
            rooted && !s.mass && s.parent == trunk && trunk.is_some()
        };
        for solid in field.solids.iter().filter(limb) {
            let root = at[usize::from(solid.part)].0;
            let deep = field.solids[trunk.unwrap_or(0)].distance(root);
            assert!(
                deep < solid.blend,
                "{form:?}: part {} roots {deep} m out of the trunk",
                solid.part
            );
            roots += 1;
        }
    });
    assert!(roots > 2_000, "only {roots} roots checked");
}

#[test]
fn a_grazer_has_withers_a_dipped_back_a_deep_chest_and_a_tucked_flank() {
    let mut seen = 0;
    for seed in 0..32 {
        let body = grazer(seed);
        let (Some(loft), Some((points, cell))) = (body.trunk.as_ref(), outline(&body)) else {
            continue;
        };
        let at = |i: usize| span(&points, loft.stations[i].along, cell);
        let (withers, ribs, loin) = (at(1), at(2), at(3));
        assert!(
            withers.1.y > ribs.1.y + 0.04,
            "seed {seed}: back {} at the withers, {} behind them",
            withers.1.y,
            ribs.1.y
        );
        assert!(
            loin.0.y > withers.0.y + 0.1,
            "seed {seed}: belly {} at the loin, {} at the chest",
            loin.0.y,
            withers.0.y
        );
        let size = (withers.1 - withers.0) * body.parts[0].size;
        assert!(size.y > size.x, "seed {seed}: chest {size} m");
        seen += 1;
    }
    assert!(seen >= 4, "only {seen} plain grazers seen");
}

#[test]
fn a_body_without_a_loft_keeps_its_plain_solids() {
    let body = grazer(3);
    assert!(body.trunk.is_some(), "a grazer has a lofted trunk");
    let plain = Body {
        trunk: None,
        ..body.clone()
    };
    let at = frames(&plain.parts);
    for (i, &frame) in at.iter().enumerate() {
        let old = Solid::of(&plain.parts[i], i as u8, frame, THIN);
        assert_eq!(Solid::grown(&plain, i, frame, THIN), old, "part {i}");
        assert_eq!(
            Solid::grown(&body, i, frame, THIN) == old,
            i > 0,
            "part {i}"
        );
    }
    let lofted = shape(&body, Grain::Near, 0);
    assert!(lofted.is_some() && lofted != shape(&plain, Grain::Near, 0));
}
