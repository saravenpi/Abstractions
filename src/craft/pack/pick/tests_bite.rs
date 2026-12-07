//! Tests of what one blow on the ground removes: litres of soil, tens of cubic centimetres of basalt
//! and a few of corundum for a blow of 100 J; a harder pick puts more of its blow in; the rubble
//! weighs what it was; the work on a pit adds up until it opens; a freeform blow works on a solid
//! lattice point beside it; and a crater stamped instead removes the same volume.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::bite::{bite, fracture, meets, rubble_mass, telling};
use super::hollow::{Hollow, Pit};
use super::mode::{DigMode, pit};
use super::tune::PITS;
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::{DIG_RADIUS, Digs, dented};
use crate::world::globe::Grain;
use crate::world::vox::tune::CELL;
use crate::world::vox::{Vox, locate, point};

/// Returns the cubic centimetres a blow of 100 J breaks off where it meets `outer` over `stone`.
fn cubic_cm(outer: Outer, stone: Mineral) -> f32 {
    bite(100.0, (outer, stone)) * 1.0e6
}

/// A blow of 100 J loosens two litres of soil, about 33 cubic centimetres of basalt, under 2 of
/// corundum and under 1 of lonsdaleite; ice, weak as it is, gives up half a litre.
#[test]
fn a_blow_takes_litres_of_soil_and_crumbs_of_hard_stone() {
    assert!((cubic_cm(Outer::Soil, Mineral::Basalt) - 2000.0).abs() < 1.0);
    let basalt = cubic_cm(Outer::Stone, Mineral::Basalt);
    assert!((30.0..40.0).contains(&basalt), "{basalt}");
    let corundum = cubic_cm(Outer::Crystal, Mineral::Corundum);
    assert!((1.0..2.0).contains(&corundum), "{corundum}");
    assert!(cubic_cm(Outer::Crystal, Mineral::Lonsdaleite) < 1.0);
    assert!(cubic_cm(Outer::Crystal, Mineral::Ice) > 400.0);
    assert_eq!(
        fracture(Outer::Soil, Mineral::Corundum),
        fracture(Outer::Soil, Mineral::Ice)
    );
}

/// Soil lies above the soil depth whatever the stone under it, and crystal rings as crystal.
#[test]
fn a_blow_meets_soil_then_stone() {
    assert_eq!(meets(0.3, Mineral::Basalt), Outer::Soil);
    assert_eq!(meets(1.0, Mineral::Basalt), Outer::Stone);
    assert_eq!(meets(1.0, Mineral::Quartz), Outer::Crystal);
}

/// Each tier a pick stands above the stone puts half its blow more into the ground, and the rubble
/// of a litre weighs a litre of the stone, or of loose soil.
#[test]
fn a_harder_pick_bites_more_and_rubble_weighs_its_volume() {
    assert_eq!(telling(100.0, 0), 100.0);
    assert_eq!(telling(100.0, 2), 200.0);
    let litre = 1.0e-3;
    assert!((rubble_mass(litre, (Outer::Stone, Mineral::Basalt)) - 3.0).abs() < 1e-4);
    assert!((rubble_mass(litre, (Outer::Soil, Mineral::Basalt)) - 1.6).abs() < 1e-4);
}

/// Returns pit `n` of the test, on a region of the home body.
fn pit_at(n: i32) -> Pit {
    let (key, _) = locate(DVec3::Y * 1000.0, (6, 1000.0));
    Pit {
        body: BodyId::default(),
        key,
        at: IVec3::new(n, 0, 0),
        mode: DigMode::Free,
    }
}

/// The work on a pit adds up blow after blow and opens it on the blow that completes it; the pit is
/// then forgotten, and another pit keeps its own work. Past the most pits kept, the oldest goes.
#[test]
fn the_work_on_a_pit_adds_up_until_it_opens() {
    let mut hollow = Hollow::default();
    let (a, b) = (pit_at(0), pit_at(1));
    assert_eq!(hollow.work(a, 4.0, 10.0), (0.4, false));
    assert_eq!(hollow.work(b, 5.0, 10.0), (0.5, false));
    assert_eq!(hollow.work(a, 4.0, 10.0), (0.8, false));
    assert_eq!(hollow.work(a, 4.0, 10.0), (1.0, true));
    assert_eq!(hollow.work(a, 1.0, 10.0), (0.1, false));
    assert_eq!(hollow.work(b, 1.0, 10.0), (0.6, false));
    for n in 2..(PITS as i32 + 2) {
        hollow.work(pit_at(n), 1.0, 10.0);
    }
    assert_eq!(hollow.work(a, 1.0, 10.0), (0.1, false));
}

/// A freeform blow on undug ground works on a lattice point of solid ground within a cell of it,
/// whose opening removes between half a cell and a cell and takes at least the energy of that much
/// soil.
#[test]
fn a_blow_works_on_a_solid_point_beside_it() {
    let globe = Globe::new(9, 6000.0, 22.0);
    let (digs, vox, body) = (Digs::default(), Vox::default(), BodyId::default());
    let dir = DVec3::new(0.02, 1.0, 0.03).normalize();
    let ground = globe.radius() + f64::from(globe.height_seen(dir, Grain::Fine));
    let at = dir * ground;
    let dent = pit(&globe, &digs, (&vox, None), (body, at));
    let scale = (globe.leaf_level(), globe.radius());
    let there = point(dent.pit.key, scale, dent.pit.at.as_vec3());
    let own = globe.radius() + f64::from(globe.height_seen(there.normalize(), Grain::Fine));
    assert!(
        there.length() <= own + 1e-3,
        "{} over {own}",
        there.length()
    );
    assert!(
        there.distance(at) < 2.0 * f64::from(CELL),
        "{}",
        there.distance(at)
    );
    let cell = CELL.powi(3);
    assert!(
        dent.volume >= cell * 0.5 && dent.volume <= cell,
        "{}",
        dent.volume
    );
    let soil = dent.volume * fracture(Outer::Soil, Mineral::Basalt);
    assert!(dent.need >= soil * 0.999, "{} {soil}", dent.need);
}

/// A crater stamped where no region may stand removes the volume it is given: the cosine bowl of
/// [`DIG_RADIUS`] summed ring by ring holds it.
#[test]
fn a_crater_removes_the_volume_given() {
    let volume = CELL.powi(3);
    let depth = dented(volume);
    let rings = 2000;
    let step = DIG_RADIUS / rings as f32;
    let held: f32 = (0..rings)
        .map(|k| (k as f32 + 0.5) * step)
        .map(|r| {
            let w = 0.5 * (1.0 + (std::f32::consts::PI * r / DIG_RADIUS).cos());
            w * depth * std::f32::consts::TAU * r * step
        })
        .sum();
    assert!((held - volume).abs() < volume * 1e-3, "{held} {volume}");
    assert!(depth < 0.05, "{depth}");
}
