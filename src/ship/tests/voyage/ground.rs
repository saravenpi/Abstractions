//! The start of the voyage: awake at the home base on the home planet, and into the seat of the ship.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{here, key};
use crate::audio::AudioScene;
use crate::avatar::Shown;
use crate::home::Base;
use crate::player::place;
use crate::ship::landing::GEAR_DROP;
use crate::ship::tests::rig::{Game, Log};
use crate::ship::{Hatch, ShipEvent};
use crate::space::{Anchor, Location, Placed, Travel};
use crate::universe::Universe;
use crate::view::{ViewMode, ViewPrefs};

/// A new game wakes the player inside the habitat of the home base, on the pad of the repair
/// station, and parks the ship on its pad, nose along the pad heading.
pub fn starts_at_the_base(game: &mut Game) {
    let (base, ship, walker) = (game.get::<Base>(), game.ship(), game.walker());
    let up = base.pad.normalize();
    assert_eq!(base.body, game.get::<Universe>().home());
    assert!(ship.landed && ship.pos.distance(base.pad + up * GEAR_DROP) < 1e-6);
    assert!(ship.forward().dot(base.heading) > 0.9999 && (ship.rot * DVec3::Y).dot(up) > 0.9999);
    let from_berth = walker.at - base.berth(&[]).0;
    let aside = (from_berth - base.up * from_berth.dot(base.up)).length();
    assert!(aside < 0.5, "the player woke {aside} m from the pad");
    assert!(
        base.indoors(walker.at),
        "the player woke outside the habitat"
    );
}

/// A new game puts the player on foot on the ground of the home planet, or on the floor of the
/// habitat of its base, which stands over the ground.
pub fn stands_on_home(game: &mut Game) {
    let (body, planet) = here(game);
    assert_eq!(body, game.get::<Universe>().home());
    assert_eq!(game.get::<Location>().travel, Travel::OnFoot);
    game.until("the player to stand", 300, |game| game.walker().grounded);
    let walker = game.walker();
    assert_eq!(walker.body, Some(body));
    let base = game.app.world().get_resource::<Base>().copied();
    let indoors =
        base.is_some_and(|base| walker.body == Some(base.body) && base.indoors(walker.at));
    let on_ground = walker.gap > -0.3 && (walker.gap < 1.5 || indoors);
    assert!(on_ground, "feet {} m off the ground", walker.gap);
    assert!(walker.at.length() > planet.radius, "under the sea");
    assert!(!walker.seated);
}

/// Stands the player at the hatch of the landed ship, facing the hull, as boarding asks it to be
/// aimed at.
pub fn at_the_hatch(game: &mut Game) {
    let anchor = game.get::<Anchor>();
    let world = game.app.world_mut();
    let mut ships = world.query_filtered::<&Placed, With<crate::ship::Ship>>();
    let hull = *ships.single(world).expect("one ship");
    let beside = hull.pos + hull.rot * DVec3::new(-2.6, -1.2, -1.8);
    let (feet, toward) = (anchor.to_render(beside), anchor.to_render(hull.pos));
    place(world, feet, toward - feet);
    game.step(2);
    assert!(game.get::<Hatch>().near, "the hatch is out of reach");
}

/// Standing at the hatch of the landed ship, the board key seats the player.
pub fn boards(game: &mut Game) {
    at_the_hatch(game);
    game.press(key(game, |keys| keys.ship.board));
    game.step(1);
    game.release(key(game, |keys| keys.ship.board));
    game.step(2);
    assert_eq!(game.get::<Location>().travel, Travel::InShip);
    assert!(game.walker().seated && !game.get::<Hatch>().near);
    assert!(game.get::<Log>().ship.contains(&ShipEvent::Boarded));
    assert_eq!(game.get::<AudioScene>().cabin, 1.0);
}

/// In the seat, the view key moves the camera behind the ship, which it shows whole with the
/// pilot drawn in the seat, and the camera stays above the ground the landed ship stands on.
pub fn looks_from_behind(game: &mut Game) {
    assert_eq!(game.get::<ViewPrefs>().ship, ViewMode::First);
    game.press(key(game, |keys| keys.view));
    game.step(1);
    game.release(key(game, |keys| keys.view));
    assert_eq!(game.get::<ViewPrefs>().ship, ViewMode::Third);
    assert_eq!(game.get::<ViewPrefs>().on_foot, ViewMode::Third);
    for _ in 0..60 {
        game.step(1);
        let height = game.camera_height();
        assert!(height > 0.3, "the camera is {height} m over the ground");
    }
    assert!(game.hull_in_view(), "the landed ship is not all in view");
    assert_eq!(game.get::<Shown>(), Shown::Full);
}
