//! The listener: where the ears of the player are, which way they face, and what surrounds them.
//!
//! The ears turn with the camera, so a sound comes from where it is on screen. They sit in the
//! head of the robot whenever it stands in the world, in first person and in third alike: its own
//! steps and its tool keep their distance, and a call is as far as it is from the body, not from
//! a camera that floats behind it. Seated in the ship, or with no body, the ears are the camera:
//! in the cabin with the view from the seat, outside with the chase view.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::air::Air;
use super::spot::{Between, Origin};
use super::tune::{CAVE, DEEP, EARS, SIGHT};
use crate::audio::scene::AudioScene;
use crate::audio::sense::Here;
use crate::avatar::{Avatar, Own};
use crate::home::Walls;
use crate::player::above_sea;
use crate::render::{GameCamera, smoothstep};
use crate::space::{Anchor, Frame, Location, Travel, altitude, up};
use crate::view::{ViewMode, ViewPrefs};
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
    let Ok(camera) = ears.camera.single() else {
        return;
    };
    let (cabin, body) = ears.seat();
    let near = body.unwrap_or(camera.translation());
    let up = ears
        .anchor
        .as_deref()
        .map_or(Vec3::Y, |anchor| up(anchor, near));
    let at = body.map_or(near, |body| body + up * EARS);
    let (air, wet, cave) = ears.medium(&here, at);
    listener.set_if_neq(Listener {
        at,
        turn: camera.rotation(),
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

/// The ground between a source and the listener.
#[derive(SystemParam)]
pub struct Ground<'w> {
    /// The frame of the render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// The ground and the sea.
    terrain: Option<Res<'w, Terrain>>,
}

impl Ground<'_> {
    /// Returns what lies between `from` and the `listener` when nothing hides it: whether the
    /// source is under water. A sound the body holds is in the listener's own medium.
    pub fn open(&self, from: Origin) -> Between {
        let (Some(at), Some(anchor), Some(terrain)) = (
            placed(from),
            self.anchor.as_deref(),
            self.terrain.as_deref(),
        ) else {
            return Between::default();
        };
        let surface = matches!(anchor.frame, Frame::Surface(_));
        Between {
            wet: surface && above_sea(anchor, terrain.globe(), at) < -DEEP,
            hidden: false,
        }
    }

    /// Returns `open` with whether the ground hides `from` from the `listener`: a line of terrain
    /// samples, so ask it only of a sound that is heard at all.
    pub fn hide(&self, listener: &Listener, from: Origin, open: Between) -> Between {
        let (Some(at), Some(anchor), Some(terrain)) = (
            placed(from),
            self.anchor.as_deref(),
            self.terrain.as_deref(),
        ) else {
            return open;
        };
        let surface = matches!(anchor.frame, Frame::Surface(_));
        let over = |p: Vec3| {
            let chart = terrain.locate(anchor.to_frame(p));
            chart.y - terrain.height(chart.x, chart.z)
        };
        Between {
            hidden: surface && hidden(over, listener.at, at),
            ..open
        }
    }
}

/// Returns where a source of the world is, or nothing for one with no place or one the body holds.
fn placed(from: Origin) -> Option<Vec3> {
    match from {
        Origin::At(at, _) | Origin::Arrived(at, _) => Some(at),
        Origin::Flat | Origin::Held(..) => None,
    }
}

/// Returns whether the ground hides `to` from `from`: whether a point read along the line between
/// them, away from both ends, lies under the ground. `over` gives the height of a point over it.
/// Ears under the ground stand in a cave, which the height of the ground cannot draw: a source in
/// the cave with them is open, and one over the ground is behind the rock.
pub fn hidden(over: impl Fn(Vec3) -> f32, from: Vec3, to: Vec3) -> bool {
    if over(from) < 0.0 {
        return over(to) >= 0.0;
    }
    let length = from.distance(to);
    let (points, margin) = SIGHT;
    (1..points).any(|k| {
        let along = k as f32 / points as f32;
        let metres = along * length;
        metres > margin && length - metres > margin && over(from.lerp(to, along)) < 0.0
    })
}
