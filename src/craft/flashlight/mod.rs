//! The hand flashlight: a real spot light the robot holds, switched on and off with the right
//! mouse button while it is the held hotbar slot, burning the lead cells of the pack.
//!
//! The light is one entity with a [`SpotLight`], spawned while the flashlight is lit. The avatar
//! puts it in the robot's hand and points it along the aim, see `avatar::flashlight`.

mod power;
pub mod tune;

#[cfg(test)]
mod tests;

use std::f32::consts::PI;

use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;

pub use power::{Beam, PERCENT_JOULES, charged, drawn, held, spend, switched};
use tune::{FLOOR_LUX, HALF_ANGLE, HOT_SPOT, LENS_RADIUS, LUMENS};

use crate::craft::Pack;
use crate::player::{SECONDARY, Secondary, hand};
use crate::screens::{Screen, in_control};
use crate::space::{Location, Travel, on_foot};

/// Marks the light of the flashlight.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Flashlight;

/// Returns the power Bevy takes for a spot light whose beam carries `lumens` in a cone of half
/// angle `half` radians: Bevy wants the power of the point light the cone is cut from, which keeps
/// the share `(1 - cos half) / 2` of it.
pub fn point_power(lumens: f32, half: f32) -> f32 {
    lumens * 2.0 / (1.0 - half.cos()).max(1.0e-6)
}

/// Returns the light of the lit flashlight: [`LUMENS`] in a cone of [`HALF_ANGLE`], white as an
/// LED, reaching as far as the inverse square law keeps its middle over [`FLOOR_LUX`].
pub fn spot() -> SpotLight {
    let intensity = point_power(LUMENS, HALF_ANGLE);
    let candela = intensity / (4.0 * PI);
    SpotLight {
        color: Color::srgb(1.0, 0.96, 0.9),
        intensity,
        range: (candela / FLOOR_LUX).sqrt(),
        radius: LENS_RADIUS,
        outer_angle: HALF_ANGLE,
        inner_angle: HALF_ANGLE * HOT_SPOT,
        shadow_maps_enabled: false,
        ..default()
    }
}

/// Lights or puts out the held flashlight when the right mouse button went down with nothing to
/// use under the crosshair.
fn toggle(secondary: Option<Res<Secondary>>, mut beam: ResMut<Beam>, mut pack: ResMut<Pack>) {
    if !hand(secondary.as_deref()) || !held(&pack) {
        return;
    }
    let on = switched(beam.on, &mut pack);
    beam.set_if_neq(Beam { on });
}

/// Draws the power of the lit flashlight from its cell, and puts it out once it leaves the hand
/// or no cell has charge. The pack changes only when a whole percent is spent.
fn burn(time: Res<Time>, mut spent: Local<f32>, mut beam: ResMut<Beam>, mut pack: ResMut<Pack>) {
    if !held(&pack) {
        beam.set_if_neq(Beam { on: false });
        return;
    }
    *spent += drawn(time.delta_secs());
    if *spent >= PERCENT_JOULES && !spend(&mut spent, &mut pack) {
        beam.set_if_neq(Beam { on: false });
    }
}

/// Spawns the light while the flashlight is lit and takes it away when it goes out.
fn show(beam: Res<Beam>, lights: Query<Entity, With<Flashlight>>, mut commands: Commands) {
    match (beam.on, lights.is_empty()) {
        (true, true) => {
            commands.spawn((Name::new("Flashlight"), Flashlight, spot()));
        }
        (false, false) => lights
            .iter()
            .for_each(|light| commands.entity(light).despawn()),
        _ => {}
    }
}

/// Returns true while the flashlight is lit.
fn lit(beam: Res<Beam>) -> bool {
    beam.on
}

/// Puts the flashlight out when the player boards a ship or leaves gameplay.
fn douse(
    mut beam: ResMut<Beam>,
    screen: Option<Res<State<Screen>>>,
    location: Option<Res<Location>>,
) {
    let off_world = screen.is_some_and(|s| *s.get() != Screen::Gameplay);
    let in_ship = location.is_some_and(|l| l.travel != Travel::OnFoot);
    if off_world || in_ship {
        beam.set_if_neq(Beam { on: false });
    }
}

/// Registers the switch, the drain and the light of the flashlight.
pub(super) fn plugin(app: &mut App) {
    let pressed = input_just_pressed(SECONDARY)
        .and_then(in_control)
        .and_then(on_foot);
    app.init_resource::<Beam>().add_systems(
        Update,
        (
            douse.run_if(lit),
            toggle.run_if(pressed),
            burn.run_if(lit),
            show.run_if(resource_changed::<Beam>),
        )
            .chain(),
    );
}
