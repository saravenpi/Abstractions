//! The commands that act on the robot: a full repair, and the way home.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use crate::condition::{Condition, Shield, Stamina};
use crate::home::Base;
use crate::player::{Others, berth};
use crate::space::{Anchor, Frame, Location, Travel};

/// Makes every part of the robot whole, as a spare body is, and fills the shield and the stamina.
pub fn heal(world: &mut World, _args: &[&str]) -> Result<String, String> {
    let mut condition = world
        .get_resource_mut::<Condition>()
        .ok_or_else(|| "No robot in this world.".to_string())?;
    *condition = Condition::default();
    if let Some(mut stamina) = world.get_resource_mut::<Stamina>() {
        *stamina = Stamina::default();
    }
    if let Some(mut shield) = world.get_resource_mut::<Shield>() {
        shield.now = shield.max;
    }
    Ok("Every part is whole again.".to_string())
}

/// What the way home reads: the base, the frame of the world and how the player travels.
type Home<'w> = (
    Option<Res<'w, Base>>,
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Location>>,
);

/// Stands the robot at the berth of the home base, as a spare body wakes, when it is on foot on
/// the planet of the base.
fn walk_home(
    mut commands: Commands,
    (base, anchor, location): Home,
    others: Query<&Transform, Others>,
) -> Result<String, String> {
    let (base, anchor) = base
        .zip(anchor)
        .ok_or_else(|| "This world has no home base yet.".to_string())?;
    if location.is_some_and(|location| location.travel != Travel::OnFoot) {
        return Err("Leave the ship first.".to_string());
    }
    if anchor.frame != Frame::Surface(base.body) {
        return Err("Home is on another planet.".to_string());
    }
    berth(
        &mut commands,
        (&anchor, &base),
        others.iter().map(|at| at.translation),
    );
    Ok("Back home.".to_string())
}

/// Takes the robot home: to the repair station of the base, on the planet of the base.
pub fn home(world: &mut World, _args: &[&str]) -> Result<String, String> {
    world
        .run_system_once(walk_home)
        .map_err(|why| why.to_string())?
}
