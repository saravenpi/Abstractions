//! Checks that every near look is a sound mesh, grown the same every time, that its trunk fills the collider
//! of its plain mesh, that a tube faces outwards and that leaves grow where they should.

use bevy::prelude::*;

use super::home::of_home;
use super::pipe::ball;
use super::recipe::{Habit, Recipe};
use super::sheet::Sheet;
use super::{Fine, fine_of, grow};
use crate::world::propmesh::Plant;
use crate::world::propmesh::cover::Leaf;

/// Most triangles the near look of one plant has.
const MOST: usize = 4000;

/// The plants of home that have a near look.
pub(super) const HOMES: [Plant; 15] = [
    Plant::Oak,
    Plant::Pine,
    Plant::Cherry,
    Plant::SnowPine,
    Plant::Palm,
    Plant::Birch,
    Plant::GreatOak,
    Plant::DeadTree,
    Plant::Bamboo,
    Plant::Willow,
    Plant::Saguaro,
    Plant::RoundCactus,
    Plant::Bush,
    Plant::BerryBush,
    Plant::DeadBush,
];

/// Returns the recipe of `plant` of home in its middle variant.
fn recipe(plant: Plant) -> Recipe {
    of_home(plant, 1).expect("the plant has a near look")
}

/// Returns every recipe the checks grow: the plants of home, then a rosette and a stalk in flower and fruit.
pub(super) fn recipes() -> Vec<Recipe> {
    let dressed = Recipe {
        flowers: Some([0.8, 0.1, 0.3]),
        fruit: Some([0.9, 0.4, 0.0]),
        ..recipe(Plant::Bush)
    };
    let rosette = Recipe {
        habit: Habit::Rosette,
        girth: 0.2,
        bole: 0.6,
        arms: 18,
        leaf: Leaf::Blade,
        leaf_size: 0.2,
        ..dressed
    };
    let stalk = Recipe {
        habit: Habit::Stalk,
        height: 3.0,
        girth: 0.2,
        bole: 0.6,
        reach: 1.2,
        arms: 3,
        ..dressed
    };
    let home = HOMES.into_iter().map(recipe);
    home.chain([dressed, rosette, stalk]).collect()
}

/// Asserts that `sheet` holds one normal, tangent, coordinate and colour per corner, unit normals and
/// tangents, finite positions, and triangles that name corners it has.
fn sound(sheet: &Sheet, what: &str) {
    let count = sheet.points.len();
    let lists = [
        sheet.normals.len(),
        sheet.tangents.len(),
        sheet.uvs.len(),
        sheet.colours.len(),
        sheet.sways.len(),
    ];
    assert_eq!(lists, [count; 5], "{what}: one of each per corner");
    assert_eq!(sheet.corners.len() % 3, 0, "{what}: whole triangles");
    assert!(
        sheet.corners.iter().all(|c| (*c as usize) < count),
        "{what}"
    );
    for i in 0..count {
        let (n, t) = (Vec3::from(sheet.normals[i]), sheet.tangents[i]);
        assert!(
            Vec3::from(sheet.points[i]).is_finite(),
            "{what}: corner {i}"
        );
        assert!((n.length() - 1.0).abs() < 1e-3, "{what}: normal {i} is {n}");
        let along = Vec3::new(t[0], t[1], t[2]);
        assert!((along.length() - 1.0).abs() < 1e-3, "{what}: tangent {i}");
        assert!(
            sheet.uvs[i].iter().all(|c| c.is_finite() && *c >= 0.0),
            "{what}: uv {i}"
        );
    }
}

/// Every near look is a sound mesh within its budget, and growing it again gives the same mesh.
#[test]
fn every_near_look_is_sound_and_grows_the_same_twice() {
    for recipe in recipes() {
        let what = format!("{:?}", recipe.habit);
        let Fine { wood, leaf } = grow(recipe);
        sound(&wood, &what);
        sound(&leaf, &what);
        assert!(wood.tris() > 0, "{what} has wood");
        assert!(
            wood.tris() + leaf.tris() <= MOST,
            "{what}: {}",
            wood.tris() + leaf.tris()
        );
        assert_eq!(
            grow(recipe),
            Fine { wood, leaf },
            "{what} grows the same twice"
        );
    }
}

/// A leafy tree has leaves and a bare one has none; a tree in flower has more leaf cards than out of it.
#[test]
fn leaves_grow_only_on_leafy_plants() {
    assert!(grow(recipe(Plant::Oak)).leaf.tris() > 200);
    assert!(grow(recipe(Plant::Pine)).leaf.tris() > 200);
    assert_eq!(grow(recipe(Plant::DeadTree)).leaf.tris(), 0);
    assert_eq!(grow(recipe(Plant::DeadBush)).leaf.tris(), 0);
    let plain = grow(recipe(Plant::Oak)).leaf.tris();
    let flowering = Recipe {
        flowers: Some([0.9, 0.2, 0.4]),
        ..recipe(Plant::Oak)
    };
    assert!(grow(flowering).leaf.tris() > plain);
}

/// Between the root flare and the first bough, the trunk of an oak is as thick as its collider: its widest
/// corner stands about one girth from the axis.
#[test]
fn the_trunk_fills_its_collider() {
    let oak = recipe(Plant::Oak);
    let wood = grow(oak).wood;
    let band = wood.points.iter().filter(|p| (0.8..1.4).contains(&p[1]));
    let widest = band.map(|p| p[0].hypot(p[2])).fold(0.0, f32::max);
    assert!(
        (0.7 * oak.girth..1.2 * oak.girth).contains(&widest),
        "widest {widest} for a girth of {}",
        oak.girth
    );
    let foot = wood.points.iter().filter(|p| p[1].abs() < 0.25);
    let flare = foot.map(|p| p[0].hypot(p[2])).fold(0.0, f32::max);
    assert!(flare > 1.2 * oak.girth, "the foot flares: {flare}");
}

/// Every triangle of a ball faces away from its middle, so a tube shows its outside.
#[test]
fn a_tube_faces_outwards() {
    let mut sheet = Sheet::default();
    let middle = Vec3::new(1.0, 2.0, 3.0);
    ball(&mut sheet, middle, (0.5, Vec3::Y), [1.0; 3]);
    assert!(sheet.tris() > 0);
    for corners in sheet.corners.as_chunks::<3>().0 {
        let [a, b, c] =
            [corners[0], corners[1], corners[2]].map(|i| Vec3::from(sheet.points[i as usize]));
        let facing = (b - a).cross(c - a).dot((a + b + c) / 3.0 - middle);
        assert!(facing >= 0.0, "a triangle faces in: {facing}");
    }
    for (p, n) in sheet.points.iter().zip(&sheet.normals) {
        assert!(Vec3::from(*n).dot(Vec3::from(*p) - middle) > 0.0);
    }
}

/// The plants of home hand out a shared near look, and props without one keep their plain mesh.
#[test]
fn stones_keep_their_plain_mesh() {
    assert!(fine_of(Plant::Rock, 0).is_none());
    assert!(fine_of(Plant::Log, 1).is_none());
    let (first, again) = (fine_of(Plant::Oak, 1), fine_of(Plant::Oak, 1));
    let (Some(first), Some(again)) = (first, again) else {
        panic!("the oak has a near look");
    };
    assert!(std::sync::Arc::ptr_eq(&first, &again), "built once");
}
