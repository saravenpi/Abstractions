//! Tests of the blasting charge: the powder factor rises from soft rock to granite as the blasting
//! tables give it, one charge breaks under half a cubic metre of basalt and more of soil, its heaps
//! weigh the rock it broke, the hole it carves holds that volume under the face, and its blast hurts
//! out to where its overpressure falls to 35 kPa.

use bevy::prelude::*;

use super::rock::{anfo, bore, broken, heaps, hurt, powder_factor};
use super::tune::{HURT_Z, POWDER_FACTOR, POWDER_RE, UNDER};
use crate::audio::Outer;
use crate::craft::matter::{Mineral, blast_mass};

/// Returns the peak overpressure of Kinney and Graham at scaled distance `z`, in kilopascals.
fn overpressure(z: f32) -> f32 {
    let root = |scale: f32| (1.0 + (z / scale).powi(2)).sqrt();
    101.3 * 808.0 * (1.0 + (z / 4.5).powi(2)) / (root(0.048) * root(0.32) * root(1.35))
}

/// The line of the powder factor gives about 0.30 kg/m³ at 50 MPa, 0.45 at 100 and 0.75 at 200,
/// inside the soft, medium and hard bands; basalt is hard rock, soil softer and corundum harder.
#[test]
fn the_powder_factor_follows_the_strength_of_the_rock() {
    let line = |mpa: f32| POWDER_FACTOR.0 + POWDER_FACTOR.1 * mpa;
    assert!((0.25..=0.35).contains(&line(50.0)));
    assert!((0.4..=0.5).contains(&line(100.0)));
    assert!((0.7..=0.8).contains(&line(200.0)));
    let basalt = powder_factor(Outer::Stone, Mineral::Basalt);
    assert!((0.7..=1.0).contains(&basalt), "{basalt}");
    assert!(powder_factor(Outer::Soil, Mineral::Basalt) < basalt);
    assert!(powder_factor(Outer::Crystal, Mineral::Corundum) > basalt);
}

/// One charge holds the energy of about 0.4 kg of ANFO, breaks about 0.45 cubic metres of basalt
/// and about two of soil, and its heaps weigh the basalt it broke, about 1.3 tonnes.
#[test]
fn a_charge_breaks_half_a_cubic_metre_of_basalt() {
    let kilograms = blast_mass();
    assert!(
        (0.35..0.45).contains(&anfo(kilograms)),
        "{}",
        anfo(kilograms)
    );
    let basalt = broken(kilograms, (Outer::Stone, Mineral::Basalt));
    assert!((0.4..0.5).contains(&basalt), "{basalt}");
    let soil = broken(kilograms, (Outer::Soil, Mineral::Basalt));
    assert!((1.8..2.2).contains(&soil), "{soil}");
    let thrown = heaps(
        (Vec3::ZERO, Vec3::Y),
        bore(basalt),
        (basalt, Outer::Stone, Mineral::Basalt),
    );
    let mass: f32 = thrown.iter().map(|spill| spill.stack.mass).sum();
    assert!((mass - basalt * 3000.0).abs() < 1.0, "{mass}");
    assert!(thrown.iter().all(|spill| spill.at.length() > bore(basalt)));
}

/// The sphere carved for a volume holds that volume under the face it is sunk half its radius
/// below.
#[test]
fn the_hole_holds_the_volume_broken() {
    let radius = bore(0.6);
    let under = UNDER * 4.0 / 3.0 * std::f32::consts::PI * radius.powi(3);
    assert!((under - 0.6).abs() < 1e-4, "{under}");
}

/// The blast falls to 35 kPa at [`HURT_Z`], and a charge hurts out to about three metres.
#[test]
fn the_blast_hurts_where_its_overpressure_bursts_an_eardrum() {
    assert!(
        (overpressure(HURT_Z) - 35.0).abs() < 0.5,
        "{}",
        overpressure(HURT_Z)
    );
    let reach = hurt(blast_mass());
    let tnt = blast_mass() * POWDER_RE;
    assert!((reach - HURT_Z * tnt.cbrt()).abs() < 1e-5);
    assert!((3.0..3.6).contains(&reach), "{reach}");
}
