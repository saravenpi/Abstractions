//! The listener: where the ears of the player are, which way they face, and what surrounds them.
//!
//! The ears turn with the camera, as the rig placed it this frame, so a sound comes from where it is
//! on screen. They sit in the head of the robot whenever it stands in the world, in first person and
//! in third alike, read from the body where the sounds of the bodies are read from too: its own
//! steps and its tool keep their distance, and a call is as far as it is from the body, not from a
//! camera that floats behind it. Seated in the ship, or with no body, the ears are the camera:
//! in the cabin with the view from the seat, outside with the chase view.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::air::Air;
use super::tune::{CAVE, DEEP, EARS};
use crate::audio::scene::AudioScene;
use crate::audio::sense::Here;
use crate::avatar::{Avatar, Own};
use crate::home::Walls;
use crate::player::above_sea;
use crate::render::{GameCamera, smoothstep};
use crate::space::{Anchor, Frame, Location, Travel, altitude, up};
use crate::view::{CameraPose, Enabled, ViewMode, ViewPrefs};
use crate::world::Terrain;

/// The ears of the player.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    /// Where they are, in render space.
    pub at: Vec3,
    /// Which way they face: the turn of the camera.
    pub turn: Quat,
    /// The way up from the ground there.
    pub up: Vec3,
    /// The centre of the listener's own body, while it stands in the world.
    pub body: Option<Vec3>,
    /// The air around them.
    pub air: Air,
    /// Whether they are under water.
    pub wet: bool,
    /// Whether they sit in the closed cabin of the ship: seated, with the view from the seat.
    pub cabin: bool,
    /// The habitat of the base, when it stands on the planet the ears are on.
    pub walls: Option<Walls>,
    /// How far they are in a cave, from 0 in the open to 1 a few metres under the ground.
    pub cave: f32,
}

impl Default for Listener {
    /// Ears at the origin facing ahead, in the air at sea level of home.
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
            up: Vec3::Y,
            body: None,
            air: Air::home(),
            wet: false,
            cabin: false,
            walls: None,
            cave: 0.0,
        }
    }
}

/// What the ears are read from.
#[derive(SystemParam)]
pub struct Ears<'w, 's> {
    /// The frame of the render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// The ground and the sea.
    terrain: Option<Res<'w, Terrain>>,
    /// Whether the player is seated.
    location: Option<Res<'w, Location>>,
    /// The game camera.
    camera: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    /// The camera the rig placed this frame, and whether the rig drives the camera.
    rig: (Option<Res<'w, CameraPose>>, Option<Res<'w, Enabled>>),
    /// The body of the player at this machine.
    own: Own<'w, 's>,
    /// Where every body is.
    bodies: Query<'w, 's, &'static GlobalTransform, With<Avatar>>,
    /// Whether the view from the seat is chosen.
    prefs: Option<Res<'w, ViewPrefs>>,
}

impl Ears<'_, '_> {
    /// Returns whether the ears are in the closed cabin of the ship, seated with the view from the
    /// seat, and where the body of the player stands while it is not seated. A chase view puts the
    /// ears outside.
    fn seat(&self) -> (bool, Option<Vec3>) {
        let seated = self
            .location
            .as_ref()
            .is_some_and(|l| l.travel == Travel::InShip);
        let first = self
            .prefs
            .as_ref()
            .is_none_or(|p| p.ship == ViewMode::First);
        let own = self
            .own
            .body()
            .and_then(|(_, body)| self.bodies.get(body).ok());
        let body = own.map(GlobalTransform::translation).filter(|_| !seated);
        (seated && first, body)
    }

    /// Returns where the camera is and how it turns this frame: the pose the rig made, which the
    /// transforms show only from the next frame, or else the camera itself.
    fn camera(&self) -> Option<Transform> {
        let driven = self.rig.1.as_deref().is_some_and(|on| on.0);
        if let Some(pose) = self.rig.0.as_deref().filter(|_| driven) {
            return Some(Transform::from_translation(pose.position).with_rotation(pose.rotation));
        }
        self.camera
            .single()
            .ok()
            .map(GlobalTransform::compute_transform)
    }

    /// Returns the air at `at` on the planet `here` says, whether it is under water, and how far it
    /// is in a cave, from how deep under the ground it is: no air in space, the air of home without
    /// a world.
    fn medium(&self, here: &Here, at: Vec3) -> (Air, bool, f32) {
        let (Some(anchor), Some(terrain)) = (self.anchor.as_deref(), self.terrain.as_deref())
        else {
            return (Air::home(), false, 0.0);
        };
        let surface = matches!(anchor.frame, Frame::Surface(_));
        let air = match (surface, here.0.as_ref()) {
            (true, Some((_, spec))) => {
                Air::of(spec, f64::from(altitude(anchor, terrain.globe(), at)))
            }
            _ => Air::VACUUM,
        };
        let wet = surface && above_sea(anchor, terrain.globe(), at) < -DEEP;
        let chart = terrain.locate(anchor.to_frame(at));
        let under = terrain.height(chart.x, chart.z) - chart.y;
        let cave = smoothstep(CAVE.0, CAVE.1, under) * f32::from(u8::from(surface));
        (air, wet, cave)
    }
}

/// Writes where the ears are, the air around them, thinner and colder up high and none in space,
/// and whether they sit in the cabin, into the listener and the scene. The habitat round them is
/// written next, by `house`.
pub(in crate::audio) fn listen(
    ears: Ears,
    here: Res<Here>,
    mut listener: ResMut<Listener>,
    mut scene: ResMut<AudioScene>,
) {
    let Some(camera) = ears.camera() else {
        return;
    };
    let (cabin, body) = ears.seat();
    let near = body.unwrap_or(camera.translation);
    let up = ears
        .anchor
        .as_deref()
        .map_or(Vec3::Y, |anchor| up(anchor, near));
    let at = body.map_or(near, |body| body + up * EARS);
    let (air, wet, cave) = ears.medium(&here, at);
    listener.set_if_neq(Listener {
        at,
        turn: camera.rotation,
        up,
        body,
        air,
        wet,
        cabin,
        cave,
        ..*listener
    });
    let inside = f32::from(u8::from(cabin));
    if (scene.absorb, scene.cabin) != (air.absorb, inside) {
        (scene.absorb, scene.cabin) = (air.absorb, inside);
    }
}
