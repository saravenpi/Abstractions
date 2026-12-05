//! Tests of the hides of a real planet: every species that grows one gets a painted skinned mesh with
//! a finish per point and its place in the pattern of its covering, a
//! hide at rest stays where it was grown, a trotting body bends its hide without tearing it, and a
//! hide grows within its time budget.

use bevy::math::{Mat4, Vec2, Vec3};
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::Mesh;

use super::lay::Lay;
use super::mesh::{binds, skin_mesh};
use crate::fauna::motion::{Detail, Drive, Motion, Placed};
use crate::fauna::rig::planet;
use crate::life::Species;
use crate::life::body::Locomotion;
use crate::life::body::fine::Cover;
use crate::life::body::hide::{Grain, Hide, grow};
use crate::world::cpu::busy;

/// Most milliseconds of processor time a near hide may take to grow, with its paint, as the median of
/// [`TRIES`] grows: three times the 15 ms it was held to, as the timing tests of 0.18.1 are, since the
/// CI runner of 0.18.0 took 18.3 ms under load alone.
const NEAR_MS: f64 = 45.0;

/// Most milliseconds of processor time a far hide may take to grow, with its paint, as the median of
/// [`TRIES`] grows: three times the 3 ms it was held to.
const FAR_MS: f64 = 9.0;

/// Grows of one hide timed, of which the median is held to its budget, so one grow slowed by a busy
/// machine does not fail the test.
const TRIES: usize = 5;

/// Most times its rest length, at the largest scale of the pose, an edge of a hide may stretch to.
const STRETCH: f32 = 3.0;

/// Returns the species of the test planet and their near hides, for those that grow one.
fn grown() -> Vec<(Species, Hide)> {
    let (_, _, life) = planet(true);
    let life = life.expect("the test planet is alive");
    let hides = life
        .species
        .into_iter()
        .filter(|s| !s.body.parts.is_empty());
    hides
        .filter_map(|s| grow(&s, Grain::Near, 0).map(|h| (s, h)))
        .collect()
}

/// Returns where the point `i` of `hide` goes when its parts are posed as `pose`, skinned on the
/// processor as the vertex shader does: the weighted sum of each joint's pose after its bind pose.
fn skinned(hide: &Hide, rest: &[Mat4], pose: &[Placed], i: usize) -> Vec3 {
    let p = hide.points[i];
    let joints = hide.joints[i].iter().zip(hide.weights[i]);
    joints.fold(Vec3::ZERO, |sum, (&j, w)| {
        let (at, turn, scale) = pose[usize::from(j)];
        let placed = Mat4::from_scale_rotation_translation(scale, turn, at) * rest[usize::from(j)];
        sum + placed.transform_point3(p) * w
    })
}

#[test]
fn every_hide_of_the_planet_makes_a_painted_skinned_mesh() {
    let all = grown();
    assert!(
        !all.is_empty(),
        "no species of the test planet grows a hide"
    );
    for (species, hide) in all {
        let count = hide.points.len();
        assert_eq!(hide.colours.len(), count, "{}", species.name);
        assert!(hide.colours.iter().flatten().all(|c| c.is_finite()));
        assert_eq!(hide.finishes.len(), count, "{}", species.name);
        let most = Cover::ALL.len();
        assert!(hide.finishes.iter().all(|&f| usize::from(f) < most));
        let lay = Lay::of(&species.body, Cover::Scales);
        let mesh: Mesh = skin_mesh(hide, &lay).expect("a hide has joints");
        assert!(mesh.skinned_mesh_bounds().is_some(), "{}", species.name);
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("{} has no colours", species.name);
        };
        assert!(
            colours.iter().all(|c| c[3] == 1.0),
            "vertex alpha must be 1"
        );
        assert_eq!(colours.len(), count);
        assert!(placed(&mesh, count), "{} has no lay", species.name);
    }
}

/// Returns true when each of the `count` points of `mesh` carries a finite place in the pattern of
/// its covering in both coordinate sets.
fn placed(mesh: &Mesh, count: usize) -> bool {
    [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1]
        .into_iter()
        .all(|set| match mesh.attribute(set) {
            Some(VertexAttributeValues::Float32x2(uvs)) => {
                uvs.len() == count && uvs.iter().flatten().all(|v| v.is_finite())
            }
            _ => false,
        })
}

#[test]
fn a_hide_at_rest_stays_where_it_was_grown() {
    for (species, hide) in grown() {
        let rest = binds(&species.body.parts);
        let pose: Vec<Placed> = crate::life::body::frames(&species.body.parts)
            .into_iter()
            .map(|(at, turn)| (at, turn, Vec3::ONE))
            .collect();
        for i in 0..hide.points.len() {
            let moved = skinned(&hide, &rest, &pose, i).distance(hide.points[i]);
            let still = 1e-4 * species.body.length.max(1.0);
            assert!(
                moved < still,
                "{} point {i} moved {moved} m at rest",
                species.name
            );
        }
    }
}

#[test]
fn a_trotting_body_bends_its_hide_without_tearing_it() {
    let walkers = grown()
        .into_iter()
        .filter(|(s, _)| s.body.locomotion == Locomotion::Walk);
    let mut checked = 0;
    for (species, hide) in walkers.take(4) {
        let body = &species.body;
        let mut motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 1);
        let trot = 0.8 * (9.81 * body.height.max(0.05)).sqrt();
        let drive = Drive {
            velocity: Vec3::NEG_Z * trot,
            look: None,
            gravity: 9.81,
            excite: 0.3,
            detail: Detail::Full,
        };
        for _ in 0..90 {
            motion.step(body, &drive, &|_: Vec2| 0.0, 1.0 / 30.0);
        }
        let pose = motion.pose(body);
        bent(&species, &hide, &pose);
        checked += 1;
    }
    assert!(checked > 0, "no walker of the test planet grows a hide");
}

/// Checks that every point of `hide` on `species` posed as `pose` stays within the reach of the part
/// it follows most, and that no edge stretches past [`STRETCH`] times its rest length.
fn bent(species: &Species, hide: &Hide, pose: &[Placed]) {
    let rest = binds(&species.body.parts);
    let grown = crate::life::body::frames(&species.body.parts);
    let most = pose.iter().map(|p| p.2.max_element()).fold(1.0, f32::max);
    let moved: Vec<Vec3> = (0..hide.points.len())
        .map(|i| skinned(hide, &rest, pose, i))
        .collect();
    for (i, p) in moved.iter().enumerate() {
        let part = usize::from(hide.joints[i][0]);
        let size = species.body.parts[part].size.length();
        let reach =
            most * (hide.points[i].distance(grown[part].0) + size) + 0.02 * species.body.length;
        let off = p.distance(pose[part].0);
        assert!(
            off <= reach,
            "{} point {i} is {off} m from part {part}, reach {reach}",
            species.name
        );
    }
    for t in hide.corners.as_chunks::<3>().0 {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (a as usize, b as usize);
            let was = hide.points[a].distance(hide.points[b]);
            let now = moved[a].distance(moved[b]);
            assert!(
                now <= STRETCH * most * was + 2.0 * hide.cell,
                "{} edge tore: {was} m to {now} m, parts {:?} and {:?}, weights {:?} and {:?}",
                species.name,
                hide.joints[a],
                hide.joints[b],
                hide.weights[a],
                hide.weights[b]
            );
        }
    }
}

#[test]
fn a_hide_grows_within_its_budget() {
    let (_, _, life) = planet(true);
    let life = life.expect("the test planet is alive");
    for species in life.species.iter().filter(|s| !s.body.parts.is_empty()) {
        for (grain, budget) in [(Grain::Near, NEAR_MS), (Grain::Far, FAR_MS)] {
            let mut times = [0.0; TRIES];
            let mut hide = None;
            for time in &mut times {
                let start = busy();
                hide = grow(species, grain, 0);
                *time = (busy() - start) * 1000.0;
            }
            times.sort_by(f64::total_cmp);
            let ms = times[TRIES / 2];
            assert!(
                hide.is_none() || ms < budget,
                "{} {grain:?} hide took {ms:.1} ms, the median of {TRIES}",
                species.name
            );
        }
    }
}
