//! A ship left in the air of the planet the robot walks on is boarded from the ground with the
//! right mouse button while nothing is aimed at, and only while the hand holds nothing that takes
//! that button: with a gun or a drawn tool in the hand the button is theirs, so boarding is neither
//! offered nor done; stones or a slung tool leave it free.

use super::leaving::tap_board;
use super::rig::Game;
use crate::craft::Pack;
use crate::craft::gun::GunKind;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::SlotEntry;
use crate::home::Base;
use crate::player::{Interact, Verb, place};
use crate::space::{Anchor, Location, Travel};
use crate::world::Planet;

/// Metres the ship is lifted over the ground it stood on.
const LIFT: f64 = 40.0;

/// Puts `entry` in the held slot of the hotbar: a gun, or nothing for an empty hand.
fn hold(game: &mut Game, entry: Option<SlotEntry>) {
    let mut pack = game.app.world_mut().resource_mut::<Pack>();
    let held = pack.bar.held;
    pack.grid[held] = entry;
    pack.sync_views();
}

/// Returns the entry of a new gun kept in the pack, taken out of the slot it was kept in.
fn gun(game: &mut Game) -> Option<SlotEntry> {
    let mut pack = game.app.world_mut().resource_mut::<Pack>();
    let id = pack.keep_gun(GunKind::MineralRifle, Mineral::Ironstone)?;
    let kept = pack
        .grid
        .iter()
        .position(|e| *e == Some(SlotEntry::Gun(id)))?;
    pack.grid[kept].take()
}

/// Returns a stack of sixteen basalt stones, which take no mouse button.
fn stones() -> Option<SlotEntry> {
    Some(SlotEntry::Stack {
        stuff: Stuff::Mineral(Mineral::Basalt),
        material: Mineral::Basalt.material(),
        count: 16,
    })
}

/// Leaves the ship hanging in the air over where it stood, and stands the robot 30 m from the
/// base, looking away from it, with nothing to aim at.
fn adrift(game: &mut Game) {
    game.with_ship(|ship| {
        ship.pos += ship.pos.normalize() * LIFT;
        (ship.landed, ship.assist, ship.vel) = (false, true, bevy::math::DVec3::ZERO);
    });
    let (anchor, base) = (game.get::<Anchor>(), game.get::<Base>());
    let dir = (base.centre + (base.east * 0.6 - base.north) * 30.0).normalize();
    let globe = &game.app.world().resource::<Planet>().globe;
    let from = dir * (globe.radius() + f64::from(globe.height(dir).max(0.0)) + 1.0);
    let feet = anchor.to_render(from);
    let away = anchor.to_render(from + (from - base.centre));
    place(game.app.world_mut(), feet, away - feet);
}

/// Returns true when the right mouse button would board the ship this frame.
fn offered(game: &Game) -> bool {
    game.app.world().resource::<Interact>().is(Verb::Board)
}

/// With a gun in hand the ship left in the air is not offered and a right click leaves the robot
/// on its feet; with stones in the hand boarding is offered, and the same click seats the robot.
#[test]
fn a_ship_left_aloft_is_boarded_with_a_free_right_button_only() {
    let mut game = Game::full("adrift");
    game.start("Adrift", None);
    game.until("the player to stand", 300, |game| game.walker().grounded);
    adrift(&mut game);
    let rifle = gun(&mut game);
    assert!(rifle.is_some(), "no room for a gun in the pack");
    hold(&mut game, rifle);
    game.step(10);
    assert!(!offered(&game), "boarding offered with a gun in hand");
    tap_board(&mut game);
    assert_eq!(game.get::<Location>().travel, Travel::OnFoot);
    hold(&mut game, stones());
    game.step(10);
    assert!(offered(&game), "boarding not offered with stones in hand");
    tap_board(&mut game);
    assert_eq!(game.get::<Location>().travel, Travel::InShip);
}

/// A tool in the hand keeps the right mouse button only while it is drawn: slung on the back it
/// strikes nothing, so a ship left in the air may still be boarded with it.
#[test]
fn a_tool_takes_the_right_button_only_when_drawn() {
    let mut pack = Pack::default();
    let held = pack.bar.held;
    pack.grid[held] = Some(SlotEntry::Tool(1));
    assert!(
        pack.held_takes_right(true),
        "a drawn tool left the button free"
    );
    assert!(
        !pack.held_takes_right(false),
        "a slung tool kept the button"
    );
    pack.grid[held] = stones();
    assert!(!pack.held_takes_right(true), "stones kept the button");
}
