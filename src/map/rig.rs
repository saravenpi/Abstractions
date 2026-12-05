//! Test setup of the map screen: the screen, its levels and its pins without the pictures of
//! the planet, for tests that drive its keys in an app without a renderer.

use bevy::prelude::*;

use crate::computer::Computer;

/// Registers the map screen and what it keeps, without the flat map of a planet.
pub fn bare(app: &mut App) {
    super::resources(app);
    app.add_plugins(super::screen::plugin)
        .add_systems(OnEnter(Computer::Open), super::level::open);
}
