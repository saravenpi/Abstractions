//! Checks the size and the foliage of trees: real tree heights on a world like Earth, lower under more
//! gravity, and crowns that are dense where the group does well and open on dry ground.

use super::fixture::{GREEN, MILD, life, of, producer, world};
use super::*;
use crate::life::Tolerance;

/// A hot dry climate of water life.
const ARID: Tolerance = Tolerance {
    cold: 295.0,
    heat: 320.0,
    dry: 0.0,
    wet: 0.2,
};

/// A grown tree of a mild wet climate stands over 12 m on a world like Earth and an old one taller still,
/// under 45 m at the top of its size range; twice the gravity lowers it and makes its trunk stouter.
#[test]
fn trees_reach_real_heights_and_gravity_lowers_them() {
    let life = life(Rung::Skeletal, GREEN, vec![producer(1, 0, 0, MILD)], vec![]);
    let tree = |g: f32| dials(&life, &life.species[0], &world(g, 5800.0), 3.0, Stage::Ever);
    let earth = tree(9.81);
    assert!(
        (12.0..30.0).contains(&earth.stature(1)),
        "a grown tree stands {} m",
        earth.stature(1)
    );
    assert!(earth.stature(0) < earth.stature(1) && earth.stature(1) < earth.stature(2));
    assert!(earth.stature(2) * 1.5 < 45.0, "{} m", earth.stature(2));
    let heavy = tree(2.0 * 9.81);
    assert!(
        heavy.stature(1) < 0.8 * earth.stature(1),
        "{} m at 2 g against {} m",
        heavy.stature(1),
        earth.stature(1)
    );
    assert!(heavy.form.stout > 1.3 * earth.form.stout);
    assert!(tree(0.5 * 9.81).stature(1) > earth.stature(1));
}

/// A tree of a wet mild climate carries a dense crown and a tree of dry ground an open one; a young tree
/// carries less than a grown one, and kin with more leaves per cluster carry more.
#[test]
fn foliage_follows_water_and_age() {
    let groups = vec![producer(1, 0, 0, MILD), producer(1, 1, 0, ARID)];
    let life = life(Rung::Skeletal, GREEN, groups, vec![]);
    let (wet, dry) = (of(&life, 0, Stage::Ever), of(&life, 1, Stage::Ever));
    assert!(wet.foliage() > 0.5, "a wet tree: {}", wet.foliage());
    assert!(dry.foliage() < 0.25, "a dry tree: {}", dry.foliage());
    assert!(wet.crown(0) < wet.crown(1) && wet.crown(2) <= wet.crown(1));
    let leafy = Dials {
        kind: Kind {
            leaves: 9,
            ..wet.kind
        },
        ..wet
    };
    assert!(leafy.foliage() > wet.foliage());
    assert!((0.0..=1.0).contains(&leafy.foliage()));
}
