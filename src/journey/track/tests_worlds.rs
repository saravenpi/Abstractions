//! Tests of the deeds of variety: a walk on each class of ground, credited again from the
//! worlds a saved journey walked on, a skim through the air of a gas giant and a flight in
//! another galaxy.

use bevy::math::{DQuat, DVec3, IVec3};
use bevy::prelude::*;

use super::flight::{beyond, deeds_beyond};
use super::places::walk;
use super::rig::{app, level};
use super::worlds::{class_deed, revisit};
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::ship::ShipTelemetry;
use crate::space::{Anchor, Frame, Location, Travel};
use crate::universe::{BodyId, GalaxyId, PlanetClass, Universe};

/// Returns a universe, its home planet, and a planet of the home system with ground that is
/// not home, with the deed a walk on it proves. The home planet itself proves none.
fn solid() -> (Universe, BodyId, BodyId, Deed) {
    let found = (1..=16).find_map(|seed| {
        let universe = Universe::new(seed);
        let home = universe.home();
        let planets = universe.system(home.star).planets;
        let sea = |class| class_deed(class, true).is_none();
        let plain = planets
            .iter()
            .any(|planet| planet.id == home && sea(planet.record.class));
        let other = planets.iter().filter(|planet| planet.id != home);
        let mut walks =
            other.filter_map(|planet| Some((planet.id, class_deed(planet.record.class, false)?)));
        let (id, deed) = walks.next().filter(|_| plain)?;
        Some((universe, home, id, deed))
    });
    found.expect("a home system with a second planet that has ground")
}

/// Each class of ground has its own deed, an ocean or island world counts only away from home,
/// and a gas giant has none.
#[test]
fn each_class_of_ground_has_a_deed() {
    use PlanetClass::{Barren, Desert, GasGiant, Ice, Island, Lava, Ocean};
    let away = [Desert, Ice, Barren, Lava, Ocean, Island].map(|class| class_deed(class, false));
    let deeds = [
        Deed::Desert,
        Deed::Ice,
        Deed::Barren,
        Deed::Lava,
        Deed::Shore,
        Deed::Shore,
    ];
    assert_eq!(away, deeds.map(Some));
    assert_eq!(class_deed(Island, true), None);
    assert_eq!(class_deed(Ocean, true), None);
    assert_eq!(class_deed(Desert, true), Some(Deed::Desert));
    assert_eq!(class_deed(GasGiant, false), None);
}

/// A walk on the home planet proves no far shore, and the first walk on another world with
/// ground proves the deed of its class.
#[test]
fn a_walk_proves_the_class_of_the_world() {
    let (universe, home, other, deed) = solid();
    let mut app = app();
    app.insert_resource(universe).add_systems(Update, walk);
    for body in [home, other] {
        app.insert_resource(Location {
            body,
            travel: Travel::OnFoot,
        });
        app.insert_resource(Anchor {
            frame: Frame::Surface(body),
            origin: DVec3::ZERO,
            rotation: DQuat::IDENTITY,
            flat: false,
        });
        app.update();
        let proven = [0, 1][usize::from(body == other)];
        assert_eq!(level(&app, deed), proven, "{deed:?} on {body:?}");
    }
    assert_eq!(level(&app, Deed::Worlds), 2);
}

/// A journey that walked on a world before these deeds existed is credited from its list of
/// worlds.
#[test]
fn a_saved_journey_is_credited_with_its_worlds() {
    let (universe, home, other, deed) = solid();
    let mut app = app();
    app.insert_resource(universe).add_systems(Update, revisit);
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress.walked = vec![home, other];
    app.update();
    assert_eq!(level(&app, deed), 1);
}

/// The air of a gas giant proves the skim, the air of another world does not, and a galaxy
/// that is not home proves the far galaxy.
#[test]
fn the_frame_of_the_ship_proves_a_skim_and_a_far_galaxy() {
    let home = GalaxyId(IVec3::ZERO);
    let far = GalaxyId(IVec3::X);
    let skim = deeds_beyond(Some(PlanetClass::GasGiant), home, home);
    assert_eq!(skim, [Some(Deed::Giant), None]);
    assert_eq!(deeds_beyond(Some(PlanetClass::Ice), home, home), [None; 2]);
    assert_eq!(deeds_beyond(None, home, home), [None; 2]);
    assert_eq!(deeds_beyond(None, far, home), [None, Some(Deed::Galaxy)]);
}

/// A ship that flies in the frame of another galaxy raises the deed, and one in its home galaxy
/// does not.
#[test]
fn a_flight_in_another_galaxy_is_read() {
    let universe = Universe::new(3);
    let home = universe.home().star.galaxy;
    let mut app = app();
    app.insert_resource(universe)
        .insert_resource(ShipTelemetry {
            frame: Frame::Galaxy(home),
            ..default()
        })
        .add_systems(Update, beyond);
    app.update();
    assert_eq!(level(&app, Deed::Galaxy), 0);
    app.world_mut().resource_mut::<ShipTelemetry>().frame =
        Frame::Galaxy(GalaxyId(home.0 + IVec3::X));
    app.update();
    assert_eq!(level(&app, Deed::Galaxy), 1);
    assert_eq!(level(&app, Deed::Giant), 0);
}
