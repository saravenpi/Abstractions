//! Tests of anatomy: every vertebrate has one focal feature drawn by real parts, features follow their
//! causes, focal features grow with danger, no armour plate spans a joint, and muscle masses stay in
//! their parts with thighs thicker than shins.

use bevy::math::Vec3;

use super::{PLANET, every, kind, world};
use crate::life::body::ridge::{blades, is};
use crate::life::body::{Body, FeatureKind, Part, PartKind, ShapeKind, build};
use crate::life::{Guild, Habitat, Plan};

/// Last skeletal archetype that always has room for its focal feature: the deer.
const VERTEBRATES: u8 = 12;

/// Focal features that are drawn larger with danger.
pub(super) const GROWN: [FeatureKind; 6] = [
    FeatureKind::Horn,
    FeatureKind::Crest,
    FeatureKind::Club,
    FeatureKind::Spike,
    FeatureKind::Mane,
    FeatureKind::Plate,
];

/// Checks that the focal feature of `body`, if any, names parts it has and a feature it lists.
fn sound(body: &Body, form: (Plan, u8)) {
    let Some(focal) = &body.focal else {
        return;
    };
    assert!(!focal.parts.is_empty(), "{form:?} focal without parts");
    assert!(
        focal
            .parts
            .iter()
            .all(|&i| usize::from(i) < body.parts.len()),
        "{form:?} focal past the parts"
    );
    assert!(
        body.features.iter().any(|f| f.kind == focal.kind),
        "{form:?} focal {:?} not listed",
        focal.kind
    );
    assert!(
        (1.0..=1.5 + 1e-4).contains(&focal.scale),
        "{form:?} {}",
        focal.scale
    );
}

/// Every skeletal body of the archetypes up to the deer has exactly one focal feature, drawn by parts
/// it has; any other body that has one names real parts too.
#[test]
fn every_vertebrate_has_one_focal_feature() {
    let mut told = 0;
    every(|body, form, _| {
        sound(body, form);
        if form.0 == Plan::Skeletal && form.1 <= VERTEBRATES {
            assert!(body.focal.is_some(), "{form:?} has no focal feature");
            told += 1;
        }
    });
    assert!(told > 2_000, "only {told} vertebrates");
}

/// Returns the focal feature of a skeletal archetype `archetype` body of `guild` weighing `mass` on a
/// world at `kelvin`, built from `seed`.
fn focal(archetype: u8, guild: Guild, (mass, kelvin): (f32, f32), seed: u64) -> FeatureKind {
    let (role, history) = kind(guild, Habitat::Ground, mass);
    let w = world(1.0, 1.0, kelvin);
    let body = build(
        (PLANET, seed),
        (Plan::Skeletal, archetype),
        &role,
        &history,
        &w,
    );
    body.focal
        .map(|f| f.kind)
        .expect("a vertebrate has a focal feature")
}

/// A mane grows in the cold, horns on a charger, a crest on an ambusher, plates on a shelled body.
#[test]
fn features_follow_their_causes() {
    for seed in 0..16 {
        let cold = focal(0, Guild::Grazer, (200.0, 220.0), seed);
        assert_eq!(cold, FeatureKind::Mane, "seed {seed}: cold grazer");
        let charger = focal(4, Guild::Grazer, (900.0, 288.0), seed);
        assert_eq!(charger, FeatureKind::Horn, "seed {seed}: charger");
        let ambusher = focal(0, Guild::Ambusher, (60.0, 288.0), seed);
        assert_eq!(ambusher, FeatureKind::Crest, "seed {seed}: ambusher");
        let shelled = focal(11, Guild::Browser, (300.0, 288.0), seed);
        assert_eq!(shelled, FeatureKind::Plate, "seed {seed}: shelled");
    }
}

/// A hunter's horns are drawn larger than a grazer's of the same build and mass, a giant's at 1.5
/// times, and a small grazer's barely at all.
#[test]
fn focal_features_grow_with_danger() {
    let scale = |guild: Guild, mass: f32| {
        let (role, history) = kind(guild, Habitat::Ground, mass);
        let w = world(1.0, 1.0, 288.0);
        let body = build((PLANET, 3), (Plan::Skeletal, 4), &role, &history, &w);
        body.focal.map_or(0.0, |f| f.scale)
    };
    assert!(scale(Guild::Hunter, 2_000.0) > scale(Guild::Grazer, 2_000.0));
    assert!((scale(Guild::Hunter, 40_000.0) - 1.5).abs() < 1e-3);
    assert!((scale(Guild::Grazer, 40_000.0) - 1.5).abs() < 1e-3);
    assert!(scale(Guild::Grazer, 5.0) < 1.05);
}

/// Returns whether the row of the ridge `row`, spines or armour plates, lies inside `host` along the
/// axis it bends at: its length for a round or boxy host, its bone for a hanging one, within `slack`
/// metres. Both ends of the base of every blade are read.
fn within(row: &Part, host: &Part, slack: f32) -> bool {
    let mut ends = blades(row).into_iter().flat_map(|blade| {
        let reach = Vec3::Z * blade.half.y;
        [blade.base - reach, blade.base + reach].map(|p| row.socket + row.rest * p)
    });
    match host.shape.hangs() {
        true => ends.all(|c| c.y <= slack && c.y >= -host.size.y - slack),
        false => ends.all(|c| c.z.abs() <= 0.5 * host.size.z + slack),
    }
}

/// No armour plate spans a joint: armour is a row of plates on the midline, and every row of plates or
/// of spines lies inside the part it grows from, so a gap of hide stays at the neck, the hips and every
/// joint of the tail. No body carries the slabs armour once was: a block plate is gone.
///
/// Rewritten when armour changed from a pair of block slabs to a row of graded plates: it read block
/// plates, of which there are none now, and reads the rows that took their place.
#[test]
fn no_plate_spans_a_joint() {
    let mut rows = 0;
    every(|body, form, _| {
        let slack = 1e-4 * body.length.max(0.01);
        for (i, part) in body.parts.iter().enumerate() {
            let slab = part.kind == PartKind::Plate && part.shape == ShapeKind::Block;
            assert!(!slab, "{form:?} part {i} is a slab");
            let Some(host) = part.parent.map(|p| &body.parts[usize::from(p)]) else {
                continue;
            };
            if is(part) {
                assert!(within(part, host, slack), "{form:?} row {i} spans a joint");
                rows += 1;
            }
        }
    });
    assert!(rows > 200, "only {rows} rows");
}
