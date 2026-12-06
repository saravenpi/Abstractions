//! Tests of the mining laser on the ship: the march finds the ground along the beam, the coolant
//! loop warms past what the radiators shed and cuts the laser out, the rig reads the lasers of the
//! hold and where they aim, and a bite waits for its rock.

use abstractions_net::chest::{ChestItem, HOLD_CARGO, PlaceableKind, PlacedProp};
use bevy::math::DVec3;

use super::Laser;
use super::fire::spall;
use super::heat::{left, tripped, warmed};
use super::meet::march;
use super::rig::rig_of;
use super::tune::{COOLANT, RESUME, TRIP};
use crate::craft::chest::{ChestWorld, codec};
use crate::craft::fit::Fitting;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::{Pack, SlotEntry};
use crate::universe::BodyId;

/// Slot of the nose mount in a hold, a fixed mount.
const NOSE: usize = HOLD_CARGO;

/// Slot of the belly mount in a hold, a fixed mount.
const BELLY: usize = HOLD_CARGO + 1;

/// Slot of the dorsal mount in a hold, a turret.
const DORSAL: usize = HOLD_CARGO + 4;

/// Returns a hold with `fittings` on the mounts of their slots.
fn hold(fittings: &[(usize, Fitting)]) -> PlacedProp {
    let mut world = ChestWorld::default();
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, PlaceableKind::Hold);
    let mut prop = placed.expect("a hold").clone();
    for (slot, fitting) in fittings {
        let entry = SlotEntry::Stack {
            stuff: Stuff::Fitting(*fitting),
            material: Mineral::Ironstone.material(),
            count: 1,
        };
        let item: ChestItem = codec::encode_slot(&entry, &Pack::default()).expect("encodes");
        prop.slots[*slot] = Some(item);
    }
    prop
}

/// A beam pointed down at a flat ground 100 m below meets it within a centimetre; one pointed up
/// meets nothing.
#[test]
fn the_march_finds_the_ground_along_the_beam() {
    let gap = |at: DVec3| at.y;
    let from = DVec3::new(0.0, 100.0, 0.0);
    let slant = DVec3::new(1.0, -1.0, 0.0).normalize();
    let met = march(gap, (from, slant), (0.0, 1_000.0)).expect("meets the ground");
    assert!((met - 100.0 * 2f64.sqrt()).abs() < 0.01, "{met}");
    assert_eq!(march(gap, (from, DVec3::Y), (0.0, 1_000.0)), None);
    assert_eq!(march(gap, (from, slant), (0.0, 50.0)), None);
}

/// The loop warms by the heat made over what is shed, never cools below its working temperature,
/// cuts the laser out at the trip and lets it fire again only under the resume.
#[test]
fn the_coolant_loop_cuts_the_laser_out_and_back_in() {
    assert!((warmed(0.0, COOLANT, 1.0) - 1.0).abs() < 1e-5);
    assert_eq!(warmed(1.0, -COOLANT, 5.0), 0.0);
    assert!(tripped(false, TRIP));
    assert!(!tripped(false, TRIP - 0.1));
    assert!(tripped(true, RESUME + 0.1));
    assert!(!tripped(true, RESUME));
    let seconds = left(0.0, COOLANT).expect("it warms");
    assert!((seconds - TRIP).abs() < 1e-3);
    assert_eq!(left(3.0, -1.0), None);
}

/// A laser on the nose fires along it; one on a turret takes over and the nose rests. Alone on a
/// bare hull it heats the ship while it fires, which a radiator sheds; two lasers ask more than
/// the reactor gives.
#[test]
fn the_rig_reads_the_lasers_and_their_budgets() {
    let nose = rig_of(&hold(&[(NOSE, Fitting::MiningLaser)]));
    assert_eq!(
        (nose.lasers, nose.turret, nose.collector),
        (1, false, false)
    );
    assert!(nose.firing > 0.0 && nose.idle < 0.0, "{nose:?}");
    assert_eq!(nose.short, 0.0);
    let both = rig_of(&hold(&[
        (NOSE, Fitting::MiningLaser),
        (DORSAL, Fitting::MiningLaser),
    ]));
    assert_eq!((both.lasers, both.turret), (1, true));
    let cooled = rig_of(&hold(&[
        (NOSE, Fitting::MiningLaser),
        (BELLY, Fitting::Radiator),
    ]));
    assert!(cooled.firing < 0.0, "{cooled:?}");
    let twin = rig_of(&hold(&[
        (NOSE, Fitting::MiningLaser),
        (BELLY, Fitting::MiningLaser),
    ]));
    assert_eq!(twin.lasers, 2);
    assert!(twin.short > 0.0);
    let collector = rig_of(&hold(&[(BELLY, Fitting::Collector)]));
    assert!(collector.collector && collector.lasers == 0);
}

/// Rock spalled on one spot adds up to a bite and keeps the rest; a spot moved starts afresh.
#[test]
fn a_bite_waits_for_its_rock() {
    let mut laser = Laser::default();
    let here = DVec3::new(0.0, 1_000.0, 0.0);
    assert!(!spall(&mut laser, here, 0.6, 1.0));
    assert!(spall(&mut laser, here, 0.6, 1.0));
    assert!((laser.spalled - 0.2).abs() < 1e-5);
    let there = here + DVec3::X * 5.0;
    assert!(!spall(&mut laser, there, 0.6, 1.0));
    assert!((laser.spalled - 0.6).abs() < 1e-5);
}
