//! The interface knows when the HUD shows: while the player controls the game, so it takes the
//! HUD size then, and not once the game is left, so the menus of the title keep their own size.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::shown::{forget, show};
use crate::ui::HudShown;

/// Showing the HUD raises the flag, hiding it for a menu drops it, and leaving the game drops it.
#[test]
fn the_interface_follows_the_hud() {
    let mut world = World::new();
    world.init_resource::<HudShown>();
    world.run_system_once_with(show, true).unwrap();
    assert_eq!(*world.resource::<HudShown>(), HudShown(true));
    world.run_system_once_with(show, false).unwrap();
    assert_eq!(*world.resource::<HudShown>(), HudShown(false));
    world.run_system_once_with(show, true).unwrap();
    world.run_system_once(forget).unwrap();
    assert_eq!(*world.resource::<HudShown>(), HudShown(false));
}
