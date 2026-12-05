//! The shadows of the lights of a cave. The few lights nearest the camera cast them, through a twin
//! light with shadows at the same place: the twin takes over the share of the light from the light
//! without shadows over [`SHADOW_FADE`] seconds, and hands it back as the player walks on, so a shadow
//! fades in and out and no light pops. The others keep no shadow and stop short of the rock.

use bevy::prelude::*;

use super::lights::{CaveLight, pulse_cave_lights};
use super::tune::{SHADOW_FADE, SHADOW_REACH, SHADOWED};
use crate::render::GameCamera;
use crate::screens::Screen;
use crate::settings::{Persistent, Settings};

/// How far a light of a cave has handed its light to its twin with shadows.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Shadowed {
    /// Share of the light the twin gives, from 0 (none) to 1 (all).
    pub share: f32,
    /// True while the light is among the nearest to the camera.
    pub wanted: bool,
    /// The twin with shadows, once spawned.
    pub twin: Option<Entity>,
}

/// Marks the twin with shadows of a light of a cave.
#[derive(Component, Debug)]
pub struct Twin;

/// Marks the [`SHADOWED`] lights nearest the camera within [`SHADOW_REACH`] as wanted, and every
/// other light that has a twin as not wanted. With the sun's shadows off in the settings, none is.
pub fn choose(
    mut commands: Commands,
    settings: Option<Res<Persistent<Settings>>>,
    camera: Single<&GlobalTransform, With<GameCamera>>,
    mut lights: Query<(Entity, &GlobalTransform, Option<&mut Shadowed>), With<CaveLight>>,
    mut near: Local<Vec<(f32, Entity)>>,
) {
    let eye = camera.translation();
    near.clear();
    near.extend(
        lights
            .iter()
            .map(|(entity, at, _)| (at.translation().distance(eye), entity)),
    );
    let allowed = settings.is_none_or(|settings| settings.graphics.shadows);
    near.retain(|(distance, _)| allowed && *distance <= SHADOW_REACH);
    near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(SHADOWED);
    for (entity, _, shadowed) in &mut lights {
        let wanted = near.iter().any(|(_, picked)| *picked == entity);
        match shadowed {
            Some(mut shadowed) => shadowed.wanted = wanted,
            None if wanted => {
                let fresh = Shadowed {
                    wanted,
                    ..default()
                };
                commands.entity(entity).insert(fresh);
            }
            None => {}
        }
    }
}

/// Moves the share of each light toward its twin while wanted and back while not, spawns the twin
/// with shadows when the share starts to rise, and takes it away once the share is back at 0.
pub fn hand(
    time: Res<Time>,
    mut commands: Commands,
    mut lights: Query<(Entity, &mut Shadowed, &PointLight), Without<Twin>>,
) {
    let step = time.delta_secs() / SHADOW_FADE;
    for (entity, mut shadowed, light) in &mut lights {
        let goal = f32::from(u8::from(shadowed.wanted));
        shadowed.share = shadowed.share + (goal - shadowed.share).clamp(-step, step);
        if shadowed.twin.is_none() && shadowed.wanted {
            let twin = PointLight {
                intensity: 0.0,
                shadow_maps_enabled: true,
                ..*light
            };
            let spawned = commands.spawn((Twin, twin, Transform::default(), ChildOf(entity)));
            shadowed.twin = Some(spawned.id());
        }
        if !shadowed.wanted && shadowed.share <= 0.0 {
            if let Some(twin) = shadowed.twin {
                commands.entity(twin).despawn();
            }
            commands.entity(entity).remove::<Shadowed>();
        }
    }
}

/// Registers the hand-over of the shadows, before the lights pulse, while a cave light is near.
pub(super) fn plugin(app: &mut App) {
    let handing = hand.run_if(any_with_component::<Shadowed>);
    app.add_systems(
        Update,
        (choose, handing)
            .chain()
            .before(pulse_cave_lights)
            .run_if(any_with_component::<CaveLight>)
            .run_if(in_state(Screen::Gameplay)),
    );
}
