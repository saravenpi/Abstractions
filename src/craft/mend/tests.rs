//! Tests of mending: the grammar of a field patch, its cost, the cap on it, the wait between two and
//! the reach of the repair station.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::field::{patch, refusal, setting, supply};
use super::station::at_station;
use super::tune::{PATCH_CAP, PLATE_MASS, SETTING};
use crate::condition::{Condition, Part};
use crate::craft::matter::{Class, Mineral};
use crate::craft::pack::Pack;
use crate::craft::stage::{pack, stone, tissue};
use crate::home::Base;
use crate::space::{Anchor, Frame};
use crate::universe::BodyId;

/// A joint takes a binding and a plate takes something hard; wood and hide patch no plate.
#[test]
fn joints_take_bindings_and_plates_take_hardness() {
    let carried = pack();
    let (bind, _) = supply(&carried, true).expect("hide binds");
    let (plate, _) = supply(&carried, false).expect("bone or stone is hard");
    assert_ne!(bind, plate);
    let mut soft = Pack::default();
    soft.stow(tissue(Class::Wood, 0, 2.0), f32::INFINITY);
    assert!(supply(&soft, true).is_none() && supply(&soft, false).is_none());
}

/// A patch spends material, mends the worst part it can supply and stops at the cap.
#[test]
fn a_patch_spends_material_and_stops_at_the_cap() {
    let mut carried = pack();
    let mass = carried.mass();
    let mut body = Condition::default();
    body.hurt(Part::LegL, 1.0e6, true);
    let before = body.of(Part::LegL);
    assert_eq!(patch(&mut body, &mut carried), Some(Part::LegL));
    assert!(body.of(Part::LegL) > before && carried.mass() < mass);
    for _ in 0..10 {
        patch(&mut body, &mut carried);
    }
    assert!((body.of(Part::LegL) - PATCH_CAP).abs() < 1e-4);
}

/// With nothing to patch with, a hurt body stays hurt.
#[test]
fn no_material_no_patch() {
    let mut body = Condition::default();
    body.hurt(Part::Head, 100.0, true);
    assert_eq!(patch(&mut body, &mut Pack::default()), None);
}

/// Where the cradle of the repair station stands in the frame of a base at the origin with +x east
/// and +z south: 6.8 m west and 6.2 m south of its centre, as `home::tune::REPAIR` says.
const CRADLE: Vec3 = Vec3::new(-6.8, 0.0, 6.2);

/// The repair station reaches a robot in its cradle and nowhere else: not a step beside it, not at
/// the centre of the base, not anywhere in the 18 m circle that used to mend by standing near, not
/// on the roof above the cradle and not while the anchor is the flat frame of space.
#[test]
fn the_station_reaches_only_its_cradle() {
    let base = Base {
        body: BodyId::default(),
        centre: DVec3::ZERO,
        up: DVec3::Y,
        east: DVec3::X,
        north: DVec3::NEG_Z,
        wake: DVec3::ZERO,
        pad: DVec3::ZERO,
        heading: DVec3::X,
        door: DVec3::ZERO,
    };
    let anchor = Anchor {
        frame: Frame::Surface(base.body),
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    };
    assert!(
        [Vec3::ZERO, Vec3::X * 0.8].map(|by| at_station(&anchor, &base, CRADLE + by)) == [true; 2]
    );
    for away in [Vec3::X * 2.0, Vec3::Z * -2.0, Vec3::Y * 4.0, -CRADLE] {
        assert!(!at_station(&anchor, &base, CRADLE + away), "{away}");
    }
    for ring in 0..36 {
        let at = Quat::from_rotation_y(ring as f32 * 0.1745) * Vec3::X * 12.0;
        assert!(!at_station(&anchor, &base, at), "{at}");
    }
    let flat = true;
    assert!(!at_station(&Anchor { flat, ..anchor }, &base, CRADLE));
}

/// The mend key with nothing to patch says why: every part whole, a part past what a patch reaches,
/// or a hurt part and nothing to mend it with.
#[test]
fn mending_nothing_says_why() {
    let mut body = Condition::default();
    assert_eq!(refusal(&body).0, "Nothing to mend");
    body.hurt(Part::ArmL, 540.0, true);
    assert_eq!(refusal(&body).0, "Nothing to mend with");
    assert!(refusal(&body).1.contains("hard stone"));
    body.mend(Part::ArmL, 0.85, 0.9);
    assert!(body.of(Part::ArmL) > PATCH_CAP);
    assert_eq!(refusal(&body).0, "A patch reaches no further");
}

/// A plate patch takes a kilogram of hard stone, between three and four units of basalt at 300 g
/// each, so three units patch nothing and four patch once and are gone.
#[test]
fn a_patch_costs_whole_units() {
    let unit = Mineral::Basalt.unit_mass();
    assert!(
        3.0 * unit < PLATE_MASS && PLATE_MASS <= 4.0 * unit,
        "{unit}"
    );
    let mut body = Condition::default();
    body.hurt(Part::Head, 1.0e6, true);
    let mut few = Pack::default();
    few.stow(stone(Mineral::Basalt, 3.0 * unit), f32::INFINITY);
    assert_eq!(patch(&mut body, &mut few), None);
    let mut enough = Pack::default();
    enough.stow(stone(Mineral::Basalt, 4.0 * unit), f32::INFINITY);
    assert_eq!(patch(&mut body, &mut enough), Some(Part::Head));
    assert_eq!(patch(&mut body, &mut enough), None);
}

/// A patch sets for three seconds: none sets before the first, the next is refused one second
/// after it and goes on once the three seconds have passed.
#[test]
fn a_patch_sets_before_the_next() {
    assert!((SETTING - 3.0).abs() < 1e-6);
    assert!(!setting(None, 0.0));
    assert!(setting(Some(10.0), 11.0));
    assert!(!setting(Some(10.0), 13.0));
}
