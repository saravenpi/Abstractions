//! The flight of the groups each frame: their fade, the pull of the robot, of lamps at night and of
//! flowers by day, one step of their members and the rewrite of their meshes.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::draw::{Strip, View, fill, write};
use super::habit::Habit;
use super::swarm::{Pull, Swarm};
use super::tune::{BLOOM_REACH, FADE, LAMP_REACH, NIGHT};
use crate::effects::eye::Eye;
use crate::effects::sense::Sensed;
use crate::effects::shed::Source;
use crate::render::{DayClock, daylight};
use crate::space::{Anchor, Clock, up};
use crate::view::Target;
use crate::wind::Wind;

/// Seconds a flutterer or a pollinator stays at one flower before the next.
const VISIT: f32 = 6.0;

/// One group of the pool, with its mesh, its place and whether it shows.
type Group = (
    &'static mut Swarm,
    &'static Mesh3d,
    &'static mut Transform,
    &'static mut Visibility,
);

/// What the flight reads and writes.
#[derive(SystemParam)]
pub struct Flight<'w, 's> {
    /// Game time, for the length of the frame.
    time: Res<'w, Time>,
    /// The shared clock.
    clock: Res<'w, Clock>,
    /// The hour of the day.
    day: Res<'w, DayClock>,
    /// The frame everything is rendered in.
    anchor: Res<'w, Anchor>,
    /// The camera this frame.
    eye: Res<'w, Eye>,
    /// The wind at the camera.
    wind: Res<'w, Wind>,
    /// The plants around the camera.
    sensed: Res<'w, Sensed>,
    /// The robot, when the camera follows one.
    target: Option<Res<'w, Target>>,
    /// The lamps of the world.
    lamps: Lamps<'w, 's>,
    /// The meshes of the groups.
    meshes: ResMut<'w, Assets<Mesh>>,
}

/// Run condition: some group is drawn.
pub fn drawn(pool: Query<&Swarm>) -> bool {
    pool.iter().any(|swarm| swarm.key != 0)
}

/// Fades `swarm` by `dt` seconds, and frees its slot once it has faded out. Returns true while it
/// shows.
fn fade(swarm: &mut Swarm, dt: f32) -> bool {
    let way = if swarm.leaving { -1.0 } else { 1.0 };
    swarm.fade = (swarm.fade + way * dt / FADE).clamp(0.0, 1.0);
    if swarm.leaving && swarm.fade <= 0.0 {
        swarm.key = 0;
        swarm.leaving = false;
        return false;
    }
    true
}

/// The lamps of the world: every point and spot light, the robot's and the ship's among them.
type Lamps<'w, 's> =
    Query<'w, 's, &'static GlobalTransform, Or<(With<PointLight>, With<SpotLight>)>>;

/// What draws the members of a group away from its centre: lamps at night, flowers by day.
struct Lure<'a, 'w, 's> {
    /// The lamps of the world.
    lamps: &'a Lamps<'w, 's>,
    /// The plants near the camera.
    sources: &'a [Source],
    /// The frame everything is rendered in.
    anchor: &'a Anchor,
    /// True at night, when lamps draw flyers.
    night: bool,
}

impl Lure<'_, '_, '_> {
    /// Returns the nearest lamp within [`LAMP_REACH`] of the home of a group, given in its frame
    /// by `local`. The lamp is read where it stood at the end of the last frame: it moves little.
    fn lamp(&self, local: &impl Fn(Vec3) -> Vec3) -> Option<Vec3> {
        self.lamps
            .iter()
            .map(|light| local(light.translation()))
            .filter(|at| at.length() < LAMP_REACH)
            .min_by(|a, b| a.length().total_cmp(&b.length()))
    }

    /// Returns the flower a group of `key` visits at `time`, among those within [`BLOOM_REACH`] of
    /// its home, given in its frame by `local`: each in turn for [`VISIT`] seconds.
    fn bloom(&self, key: u64, time: f32, local: &impl Fn(Vec3) -> Vec3) -> Option<Vec3> {
        let near = || {
            self.sources
                .iter()
                .filter(|s| s.shed.flower.is_some())
                .map(|s| local(self.anchor.to_render(s.at)) + Vec3::Y * 0.8 * s.height)
                .filter(|at| at.length() < BLOOM_REACH)
        };
        let count = near().count();
        let turn = (time / VISIT) as usize + (key % 7) as usize;
        near().nth(turn % count.max(1))
    }

    /// Returns what the members of a group of `habit` and `key` gather at instead of its centre: a
    /// lamp at night for flyers but glows and flies of carrion, a flower by day for flutterers and
    /// pollinators.
    fn goal(
        &self,
        (habit, key): (Habit, u64),
        time: f32,
        local: &impl Fn(Vec3) -> Vec3,
    ) -> Option<Vec3> {
        match habit {
            Habit::Cloud | Habit::Flutter | Habit::Hover if self.night => self.lamp(local),
            Habit::Flutter | Habit::Hover => self.bloom(key, time, local),
            _ => None,
        }
    }
}

/// Moves the group `swarm` one frame of `dt` seconds at `time` of the shared clock under `f` and
/// `lure`, and fills `strip` with it. Returns where its home is and how it stands, for its entity.
fn glide(
    swarm: &mut Swarm,
    f: &Flight,
    lure: &Lure,
    (time, dt): (f32, f32),
    strip: &mut Strip,
) -> Transform {
    let home = f.anchor.to_render(swarm.home);
    let tilt = Quat::from_rotation_arc(Vec3::Y, up(&f.anchor, home));
    let local = |at: Vec3| tilt.inverse() * (at - home);
    let pull = Pull {
        centre: swarm.centre(time),
        wind: f.wind.velocity(),
        robot: f.target.as_deref().map(|target| local(target.position)),
        goal: lure.goal((swarm.habit, swarm.key), time, &local),
        time,
        dt,
    };
    swarm.step(&pull);
    let turn = tilt.inverse() * f.eye.rot;
    let view = View {
        eye: local(f.eye.at),
        right: turn * Vec3::X,
        up: turn * Vec3::Y,
        time,
    };
    fill(swarm, &view, strip);
    Transform::from_translation(home).with_rotation(tilt)
}

/// Moves every drawn group one frame and rewrites its mesh around its home, through `strip`.
pub fn fly(mut f: Flight, mut groups: Query<Group>, mut strip: Local<Strip>) {
    let dt = f.time.delta_secs().min(0.1);
    let time = f.clock.phase();
    let lure = Lure {
        lamps: &f.lamps,
        sources: &f.sensed.shed.sources,
        anchor: &f.anchor,
        night: daylight(f.day.phase) < NIGHT,
    };
    for (mut swarm, mesh, mut place, mut shown) in &mut groups {
        if swarm.key == 0 || !fade(&mut swarm, dt) {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        }
        *place = glide(&mut swarm, &f, &lure, (time, dt), &mut strip);
        if let Some(mut buffer) = f.meshes.get_mut(&mesh.0) {
            write(&mut buffer, &strip);
        }
        shown.set_if_neq(Visibility::Inherited);
    }
}
