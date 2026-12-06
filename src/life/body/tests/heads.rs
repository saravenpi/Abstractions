//! Tests of heads: two species of one archetype have different muzzles, a large animal has a longer
//! face and smaller eyes than a small one, the lower jaw hinges behind and below the eye and fits
//! under the skull, and the near skin of a head has no sliver.

use bevy::math::Vec3;

use super::fine::species;
use super::{PLANET, kind, world};
use crate::life::body::fine::skin;
use crate::life::body::head::Face;
use crate::life::body::skeletal::COUNT;
use crate::life::body::{Body, Part, PartKind, ShapeKind, build};
use crate::life::{Guild, Habitat, Plan};

/// Returns skeletal archetype `archetype` that eats as `guild` and weighs `mass` kilograms, drawn
/// with `seed` on a home-like world.
fn grown(archetype: u8, guild: Guild, mass: f32, seed: u64) -> Body {
    let (role, history) = kind(guild, Habitat::Ground, mass);
    let form = (Plan::Skeletal, archetype);
    build(
        (PLANET, seed),
        form,
        &role,
        &history,
        &world(1.0, 1.0, 288.0),
    )
}

/// Returns the head of `body` and its index.
fn head(body: &Body) -> (usize, &Part) {
    let index = body.parts.iter().position(|p| p.kind == PartKind::Head);
    let index = index.expect("a vertebrate has a head");
    (index, &body.parts[index])
}

/// Returns the first part of `kind` that sits on part `host` of `body`, on the midline or the right.
fn on(body: &Body, host: usize, kind: PartKind) -> Option<&Part> {
    let sits = |p: &&Part| p.parent.map(usize::from) == Some(host) && p.side >= 0;
    body.parts.iter().filter(sits).find(|p| p.kind == kind)
}

#[test]
fn two_species_of_one_archetype_have_different_muzzles() {
    for archetype in [0, 1, 9, 12] {
        let faces = (0..12).map(|seed| {
            let body = grown(archetype, Guild::Grazer, 80.0, seed);
            let part = head(&body).1;
            let face = Face::read(part.taper, Guild::Grazer);
            (face.muzzle * part.size.z / part.size.y, face.tip[0])
        });
        let faces: Vec<(f32, f32)> = faces.collect();
        let spread = |pick: fn(&(f32, f32)) -> f32| {
            let low = faces.iter().map(pick).fold(f32::MAX, f32::min);
            faces.iter().map(pick).fold(0.0, f32::max) / low
        };
        let (long, wide) = (spread(|f| f.0), spread(|f| f.1));
        assert!(
            long > 1.1,
            "archetype {archetype}: muzzle lengths within {long}"
        );
        assert!(
            wide > 1.05,
            "archetype {archetype}: muzzle widths within {wide}"
        );
        assert!(
            (faces[0].0 - faces[1].0).abs() > 1e-4,
            "two seeds, one muzzle"
        );
    }
}

#[test]
fn a_large_animal_has_a_longer_face_and_smaller_eyes() {
    let share = |body: &Body| Face::read(head(body).1.taper, Guild::Hunter).muzzle;
    let eye = |body: &Body| {
        let (index, part) = head(body);
        let eye = on(body, index, PartKind::Eye).expect("a quadruped has eyes");
        eye.size.x / part.size.y
    };
    for seed in 0..6 {
        let small = grown(0, Guild::Hunter, 5.0, seed);
        let large = grown(0, Guild::Hunter, 3000.0, seed);
        let (short, long) = (share(&small), share(&large));
        assert!(
            long > short,
            "seed {seed}: face {long} on 3 t, {short} on 5 kg"
        );
        let (wide, narrow) = (eye(&small), eye(&large));
        assert!(
            narrow < 0.8 * wide,
            "seed {seed}: eye {narrow} on 3 t, {wide} on 5 kg"
        );
        assert!(
            wide < 0.45,
            "seed {seed}: an eye {wide} of the head height reads as an infant"
        );
    }
}

#[test]
fn the_jaw_hinges_behind_and_below_the_eye_and_fits_the_skull() {
    let mut jaws = 0;
    for (archetype, seed) in (0..COUNT).flat_map(|a| (0..6).map(move |s| (a, s))) {
        let body = grown(archetype, Guild::Hunter, 80.0, seed);
        let (index, skull) = head(&body);
        let jaw = on(&body, index, PartKind::Jaw).filter(|j| j.shape == ShapeKind::Taper);
        let (Some(jaw), Some(eye)) = (jaw, on(&body, index, PartKind::Eye)) else {
            continue;
        };
        let name = format!("archetype {archetype} seed {seed}");
        let (hinge, long) = (jaw.socket, jaw.size.y / skull.size.z);
        assert!(hinge.z > eye.socket.z, "{name}: hinge in front of the eye");
        assert!(hinge.y < eye.socket.y, "{name}: hinge over the eye");
        assert!(jaw.size.x <= skull.size.x, "{name}: jaw wider than skull");
        assert!((0.25..=1.0).contains(&long), "{name}: jaw {long} long");
        jaws += 1;
    }
    assert!(jaws > 40, "only {jaws} jaws checked");
}

/// Returns how many triangles of `points`, three corner numbers each in `corners`, are slivers: three
/// different places that span almost no area. A triangle with two corners at one place closes a
/// ring on its pole and is not counted.
fn slivers(points: &[Vec3], corners: &[u32]) -> usize {
    let thin = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| points[i as usize]);
        let long = a.distance(b).max(b.distance(c)).max(c.distance(a));
        let short = a.distance(b).min(b.distance(c)).min(c.distance(a));
        short > 1e-6 * long && (b - a).cross(c - a).length() < 1e-5 * long * long
    };
    corners
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|t| thin(t))
        .count()
}

#[test]
fn the_near_skin_of_a_head_has_no_degenerate_triangle() {
    for guild in [Guild::Grazer, Guild::Hunter, Guild::Frugivore] {
        for archetype in 0..COUNT {
            let (role, _) = kind(guild, Habitat::Ground, 80.0);
            let body = grown(archetype, guild, 80.0, 3);
            let near = skin(&species(&body, &role, 5), head(&body).0).expect("a head is drawn");
            let name = format!("{guild:?} archetype {archetype}");
            assert!(
                near.triangles() > 200,
                "{name}: a head of {}",
                near.triangles()
            );
            assert!(near.points.iter().all(|p| p.is_finite()), "{name}");
            let thin = slivers(&near.points, &near.corners);
            assert_eq!(thin, 0, "{name}: {thin} slivers in its head");
        }
    }
}
