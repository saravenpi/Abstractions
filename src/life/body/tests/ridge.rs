//! Tests of the dorsal ridge: a dangerous reptile build grows a row of spines, or of plates when it is
//! armoured, on the midline of its back over the torso, graded down from its tallest blade, in a few
//! parts, and a harmless grazer of a mammal build grows none.

use bevy::math::Vec3;

use super::{PLANET, kind, world};
use crate::life::body::ridge::tune::{LINKS, MOST};
use crate::life::body::ridge::{Blade, blades, count, is};
use crate::life::body::{Body, FeatureKind, MAX_PARTS, Part, build, frames};
use crate::life::{Guild, Habitat, Plan};

/// Returns the body of skeletal `archetype` of `guild` weighing `mass` kilograms on a warm home world,
/// built from `seed`.
fn body(archetype: u8, (guild, mass): (Guild, f32), seed: u64) -> Body {
    let (role, history) = kind(guild, Habitat::Ground, mass);
    let w = world(1.0, 1.0, 300.0);
    build(
        (PLANET, seed),
        (Plan::Skeletal, archetype),
        &role,
        &history,
        &w,
    )
}

/// A blade of a ridge placed in the body frame at rest, with its height out of its own row.
type Placed = (Blade, f32);

/// Returns the blades of every ridge part of `body` in the body frame at rest, each with its height
/// out of its row, and the index of the part that carries them.
fn placed(body: &Body) -> Vec<(u8, Vec<Placed>)> {
    let at = frames(&body.parts);
    let ridges = body.parts.iter().enumerate().filter(|(_, p)| is(p));
    let laid = |(i, part): (usize, &Part)| {
        let (origin, turn) = at[i];
        let put = |b: Blade| {
            let moved = Blade {
                base: origin + turn * b.base,
                tip: origin + turn * b.tip,
                ..b
            };
            (moved, -b.tip.y)
        };
        (
            part.parent.unwrap_or(0),
            blades(part).into_iter().map(put).collect(),
        )
    };
    ridges.map(laid).collect()
}

/// Returns whether `heights` rise to one tallest value and fall after it, never the other way.
fn graded(heights: &[f32]) -> bool {
    let top = (0..heights.len()).max_by(|&a, &b| heights[a].total_cmp(&heights[b]));
    let top = top.unwrap_or(0);
    let rising = heights[..=top].windows(2).all(|w| w[0] <= w[1] + 1e-5);
    let falling = heights[top..].windows(2).all(|w| w[0] + 1e-5 >= w[1]);
    rising && falling
}

/// Checks that the ridge of `body`, named `name`, is its focal feature, keeps within the part budget,
/// holds 3 to [`MOST`] blades and stands on the midline, and returns its placed rows.
fn sound(body: &Body, name: &str) -> Vec<(u8, Vec<Placed>)> {
    let focal = body
        .focal
        .as_ref()
        .expect("a vertebrate has a focal feature");
    assert_eq!(focal.kind, FeatureKind::Spike, "{name}");
    let drawn = focal.parts.iter().all(|&i| is(&body.parts[usize::from(i)]));
    assert!(drawn, "{name}: a focal part is no ridge");
    assert!(
        body.parts.len() <= MAX_PARTS,
        "{name}: {} parts",
        body.parts.len()
    );
    let rows = placed(body);
    assert!(
        (1..=1 + 2 * LINKS).contains(&rows.len()),
        "{name}: {} rows",
        rows.len()
    );
    let ridges = body.parts.iter().filter(|p| is(p));
    let total: usize = ridges.map(|p| count(p.size)).sum();
    assert!((3..=MOST).contains(&total), "{name}: {total} blades");
    let mut every = rows.iter().flat_map(|(_, row)| row.iter());
    let midline = every.all(|(b, _)| b.tip.x.abs() < 1e-3 && b.base.x.abs() < 1e-3);
    assert!(midline, "{name}: off the midline");
    rows
}

/// Checks the ridge of `body`, named `name`, as [`sound`] does, and that a graded row of at least 3
/// blades stands over the torso and above its top, taller than every row on the links. Returns
/// whether its blades are plates.
fn ridged(body: &Body, name: &str) -> bool {
    let rows = sound(body, name);
    let (torso, turn) = frames(&body.parts)[0];
    let top = torso + turn * Vec3::Y * 0.5 * body.parts[0].size.y;
    let found = rows.iter().find(|(host, _)| *host == 0);
    let (_, over) = found.expect("a row over the torso");
    let heights: Vec<f32> = over.iter().map(|(_, h)| *h).collect();
    assert!(
        over.len() >= 3,
        "{name}: {} blades over the torso",
        over.len()
    );
    let above = over.iter().all(|(b, _)| b.tip.y > top.y);
    assert!(above, "{name}: a blade under the top of the back");
    assert!(graded(&heights), "{name}: {heights:?}");
    let tallest = heights.iter().copied().fold(0.0, f32::max);
    let mut links = rows.iter().filter(|(host, _)| *host != 0);
    let lower = links.all(|(_, row)| row.iter().all(|(_, h)| *h < tallest));
    assert!(lower, "{name}: a link row stands taller than the back");
    over[0].0.plate
}

/// A sprawler and a hexapod stalker that hunt grow a ridge down the back, of plates when they are
/// armoured and of spines otherwise; an armoured shelled hunter grows plates.
#[test]
fn a_dangerous_reptile_grows_a_graded_ridge_on_its_back() {
    for seed in 0..12 {
        for archetype in [6, 8] {
            let spines = body(archetype, (Guild::Hunter, 400.0), seed);
            let plated = ridged(&spines, &format!("archetype {archetype} seed {seed}"));
            let armour = spines.features.iter().any(|f| f.kind == FeatureKind::Plate);
            assert_eq!(
                plated, armour,
                "archetype {archetype} seed {seed}: plates on armour only"
            );
        }
        let shelled = body(11, (Guild::Hunter, 400.0), seed);
        assert!(
            ridged(&shelled, &format!("shelled seed {seed}")),
            "seed {seed}: a shelled hunter grows spines, not plates"
        );
    }
}

/// A grazer of a mammal build grows no ridge, small or giant. A harmless reptile grazer grows no ridge
/// either: the most it carries is its armour, one row of plates over its torso and none on its neck or
/// its tail.
///
/// Rewritten when armour changed from a pair of slabs to a row of plates drawn as a ridge part: the
/// sprawler was asked for no ridge part at all, and is now asked for no spines and no row off its torso.
#[test]
fn a_grazing_mammal_grows_no_ridge() {
    for seed in 0..12 {
        for (archetype, mass) in [(0, 200.0), (0, 20_000.0), (12, 300.0)] {
            let grazer = body(archetype, (Guild::Grazer, mass), seed);
            let ridges = grazer.parts.iter().filter(|p| is(p)).count();
            assert_eq!(ridges, 0, "archetype {archetype} {mass} kg seed {seed}");
        }
        let lizard = body(8, (Guild::Grazer, 20.0), seed);
        let rows: Vec<&Part> = lizard.parts.iter().filter(|p| is(p)).collect();
        let armour = lizard.features.iter().any(|f| f.kind == FeatureKind::Plate);
        assert_eq!(rows.len(), usize::from(armour), "sprawler seed {seed}");
        let plates = rows
            .iter()
            .all(|p| p.parent == Some(0) && blades(p)[0].plate);
        assert!(plates, "sprawler seed {seed}: its row is no armour");
    }
}
