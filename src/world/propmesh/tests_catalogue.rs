//! The prop catalogue against the rule of what is solid: a prop the robot cannot walk through in life
//! has a collider. Every big prop and every small prop built of solid parts is measured from its own
//! mesh; one at least knee high and as wide as the robot needs a collider, unless it is named soft
//! here with the reason.

use bevy::prelude::*;

use super::merge::base;
use super::{BIG, PARTS, Plant, VARIANTS, is_laid};
use crate::world::props::extent;

/// Metres of height from which a prop stands in the way of a walking robot: its knee.
const KNEE: f32 = 0.45;

/// Metres of reach from its axis from which a prop is wider than the robot steps over.
const WIDE: f32 = 0.3;

/// Every kind of the catalogue a collider may come from, in [`Plant`] order up to the last part.
const KINDS: [Plant; 49] = {
    use Plant::*;
    [
        Oak,
        Pine,
        Cherry,
        SnowPine,
        Palm,
        Birch,
        GreatOak,
        DeadTree,
        Bamboo,
        Willow,
        Saguaro,
        RoundCactus,
        Bush,
        BerryBush,
        DeadBush,
        Log,
        Rock,
        IceRock,
        Sandstone,
        SmoothRock,
        Boulder,
        Driftwood,
        Flint,
        Obsidian,
        Quartz,
        Jade,
        Ironstone,
        Malachite,
        Brimstone,
        Siderite,
        Grass,
        Reed,
        Jungle,
        Fern,
        Mushroom,
        TallGrass,
        Leaves,
        Seagrass,
        Starfish,
        Shell,
        MushroomRing,
        Pebbles,
        BranchCoral,
        BrainCoral,
        FanCoral,
        TubeCoral,
        Anemone,
        Sponge,
        Clam,
    ]
};

/// Kinds a body passes through, with why: leafy shrubs bend aside, and the life of a reef lies under
/// water, where the robot swims over it and meets the floor of the reef instead.
const SOFT: [(Plant, &str); 10] = [
    (Plant::Bush, "leafy shrub, bends aside"),
    (Plant::BerryBush, "leafy shrub, bends aside"),
    (Plant::DeadBush, "bare twigs, bend aside"),
    (Plant::BranchCoral, "reef life under water"),
    (Plant::BrainCoral, "reef life under water"),
    (Plant::FanCoral, "sea fan, sways aside"),
    (Plant::TubeCoral, "reef life under water"),
    (Plant::Anemone, "soft tentacles"),
    (Plant::Sponge, "soft sponge"),
    (Plant::Clam, "reef life under water"),
];

/// Returns the height and the reach from its axis, in metres at unit scale, of the tallest and widest
/// variant of the mesh of `kind`.
fn size(kind: usize) -> (f32, f32) {
    (0..VARIANTS)
        .flat_map(|v| base(kind, v).positions.iter())
        .map(|p| (p[1], Vec2::new(p[0], p[2]).length()))
        .fold((0.0, 0.0), |(h, r), (y, d)| {
            (f32::max(h, y), f32::max(r, d))
        })
}

/// The list of kinds runs in [`Plant`] order, so each index names its kind.
#[test]
fn the_catalogue_lists_every_kind_in_order() {
    assert_eq!(KINDS.len(), PARTS.end);
    for (i, kind) in KINDS.iter().enumerate() {
        assert_eq!(*kind as usize, i);
    }
}

/// Every big prop and solid part at least [`KNEE`] high and [`WIDE`] wide has a collider, unless it is
/// named in [`SOFT`].
#[test]
fn every_prop_in_the_way_is_solid() {
    let soft = |p: Plant| SOFT.iter().any(|(s, _)| *s == p);
    let kinds = (0..BIG).chain(PARTS);
    let missing: Vec<_> = kinds
        .map(|i| (KINDS[i], size(i)))
        .filter(|(p, (h, r))| *h >= KNEE && *r >= WIDE && !soft(*p))
        .filter(|(p, _)| extent(*p, 1.0)[0] <= 0.0 && !is_laid(*p))
        .collect();
    assert!(
        missing.is_empty(),
        "props in the way with no collider: {missing:?}"
    );
}

/// Returns the points of the mesh of `kind` in look `variant`, grown or shared, at unit scale, that lie
/// within `low` metres of its lowest point: the feet it stands on.
pub fn feet(kind: usize, variant: u16, low: f32) -> Vec<Vec3> {
    let grown = super::grown::soup(variant);
    let soup = grown
        .as_deref()
        .unwrap_or_else(|| base(kind, usize::from(variant)));
    let points: Vec<Vec3> = soup
        .positions
        .iter()
        .map(|p| Vec3::from_array(*p))
        .collect();
    let least = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    points.into_iter().filter(|p| p.y <= least + low).collect()
}
