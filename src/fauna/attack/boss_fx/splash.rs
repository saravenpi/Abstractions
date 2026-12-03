//! The end of a glob of spit: its blow on the robot it struck, the wet sound of it, the drops it throws
//! off the surface it met along its flight mirrored off that surface, a mist of it, and the wet mark it
//! leaves there, lying on the surface whichever way it faces.

use std::f32::consts::TAU;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::BossProjectile;
use super::floor::rendered;
use super::meet::{Met, rebound};
use super::tune::{DROP, MARK, MARK_TONE, SCATTER, SHED_LOOK};
use crate::audio::Impact;
use crate::avatar::blow::Blow;
use crate::effects::{Fling, Look, Puff, Quake, Shock};
use crate::fauna::attack::boss_arc::force;
use crate::fauna::attack::boss_dust::{count, thud};
use crate::fauna::attack::tune::{FLECKS, SPLASH_REACH};
use crate::fauna::cave::CaveBound;
use crate::fauna::shelter::Struck;
use crate::settings::{Persistent, Settings};
use crate::space::Anchor;

/// What a glob in flight or at its end writes to, and the setting that asks for less motion.
#[derive(SystemParam)]
pub struct Ends<'w, 's> {
    blows: Struck<'w, 's>,
    sounds: MessageWriter<'w, Impact>,
    /// The drops a glob sheds and throws.
    pub flings: MessageWriter<'w, Fling>,
    quakes: MessageWriter<'w, Quake>,
    puffs: MessageWriter<'w, Puff>,
    settings: Option<Res<'w, Persistent<Settings>>>,
}

impl Ends<'_, '_> {
    /// Returns true when the player asked for less motion.
    pub fn calm(&self) -> bool {
        self.settings
            .as_deref()
            .is_some_and(|s| s.gameplay.reduce_motion)
    }
}

/// Returns the drop `glob` sheds off its back, flying on a little slower and a little off its way,
/// to fall on `ground`, a point and its unit up in render space, or on the drawn terrain when nothing.
pub fn drop(anchor: &Anchor, glob: &BossProjectile, ground: Option<(Vec3, Vec3)>) -> Fling {
    let turn = anchor.rotation_to_render(glob.spot.rot);
    let way = glob.vel.normalize_or(Vec3::NEG_Y);
    let (u, v) = way.any_orthonormal_pair();
    let angle = glob.age * 37.0 % TAU;
    let lean = (u * angle.cos() + v * angle.sin()) * SHED_LOOK.1 * glob.vel.length();
    Fling {
        at: anchor.to_render(glob.spot.planet(glob.at - way * glob.radius)),
        velocity: turn * (glob.vel * SHED_LOOK.0 + lean),
        radius: DROP * glob.radius,
        colour: glob.colour,
        wet: true,
        tag: None,
        ground,
    }
}

/// Ends `glob` on the surface `met`, in its frame, through `anchor`: its blow on the robot when it
/// `hit` it, the wet sound, the drops off the surface, a mist and the wet mark it leaves. In `cave`
/// the drops fall to its floor.
pub fn end(
    out: &mut Ends,
    (anchor, cave): (&Anchor, Option<&CaveBound>),
    glob: &BossProjectile,
    (hit, met): (bool, Met),
) {
    let turn = anchor.rotation_to_render(glob.spot.rot);
    let (at, normal) = (
        anchor.to_render(glob.spot.planet(met.at)),
        turn * met.normal,
    );
    let (joules, momentum) = force(glob.radius, glob.vel.length());
    if hit {
        out.blows
            .write(blow(at, turn * glob.vel, (joules, momentum)));
    }
    out.sounds.write(thud(at, joules, (momentum, true)));
    let floor = cave.map(|cave| rendered(cave, &glob.spot, anchor));
    let thrown = turn * rebound(glob.vel, met.normal);
    for i in 0..count(FLECKS.2, out.calm()) {
        out.flings
            .write(spatter(glob, (at, normal, thrown), (i, floor)));
    }
    out.puffs.write(mark(glob, at, normal));
    out.quakes.write(Quake {
        at,
        up: normal,
        size: SPLASH_REACH * glob.radius,
        colour: glob.colour,
        shock: Shock::Splash,
        ground: Some((at, normal)),
    });
}

/// Returns the blow of a glob that struck the robot at `at` flying along `vel` in render space, with
/// its `joules` and its `momentum`.
fn blow(at: Vec3, vel: Vec3, (joules, momentum): (f32, f32)) -> Blow {
    Blow {
        at,
        joules,
        cut: false,
        dir: vel.normalize_or(Vec3::NEG_Y),
        momentum,
        by: None,
        kind: crate::combat::Blow::Spit,
        parryable: false,
    }
}

/// Returns drop `i` of the splash of `glob` on the surface at `at` of unit `normal`, all in render
/// space: it leaves along `thrown`, the flight mirrored off the surface, leaning [`SCATTER`] of that
/// speed out of the surface round a ring, sized so no two look alike; it falls on `floor` when set.
fn spatter(
    glob: &BossProjectile,
    (at, normal, thrown): (Vec3, Vec3, Vec3),
    (i, floor): (usize, Option<(Vec3, Vec3)>),
) -> Fling {
    let (u, v) = normal.any_orthonormal_pair();
    let angle = (i as f32 + 0.37) * TAU / FLECKS.2 as f32;
    let speed = thrown.length().max(1.0);
    let out = (u * angle.cos() + v * angle.sin() + normal) * SCATTER * speed;
    let radius = DROP * glob.radius * (0.6 + 0.2 * (i % 4) as f32);
    Fling {
        at: at + normal * (glob.radius + radius),
        velocity: thrown + out * (0.5 + 0.15 * (i % 3) as f32),
        radius,
        colour: glob.colour,
        wet: true,
        tag: None,
        ground: floor,
    }
}

/// Returns the wet mark `glob` leaves on the surface at `at` of unit `normal`, in render space: a
/// darker soft stain of its spit lying on that surface, spreading a little, then drying away.
fn mark(glob: &BossProjectile, at: Vec3, normal: Vec3) -> Puff {
    let (life, alpha) = (MARK.2, MARK.3);
    Puff {
        at,
        velocity: Vec3::ZERO,
        radius: MARK.0 * glob.radius,
        grow: MARK.1,
        life,
        colour: glob.colour.map(|c| c * MARK_TONE),
        alpha,
        ground: (at, normal),
        look: Look::Laid(1.0),
    }
}
