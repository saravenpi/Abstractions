//! The rift of the largest animal of a planet. It rears and drives its forefeet into the ground: a line
//! of the ground erupts from there toward where the robot is going, running at [`RIFT_SPEED`], each
//! [`RIFT_STEP`] of it thrown up as a burst of rock and dust, its cracks laid on the ground. Where its
//! head passes a robot within [`RIFT_WIDE`] of its line, the ground rises under it higher than any jump
//! lifts it, so a jump does not save it: a step aside does.

use bevy::ecs::system::SystemParam;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss::{BossCtx, Scene};
use super::boss_acts::{forefeet, thump};
use super::boss_dust::{ground_colour, thud};
use super::boss_fx::chamber;
use super::boss_mind::BossMind;
use super::fight::tune::BOSS_WIND;
use super::kit::apex;
use super::kit::tune::{
    RIFT, RIFT_HARM, RIFT_HIGH, RIFT_REACH, RIFT_ROCK, RIFT_SPEED, RIFT_STEP, RIFT_WIDE,
};
use super::tune::FALL;
use crate::audio::Impact;
use crate::avatar::blow::Blow;
use crate::effects::{Quake, Shock};
use crate::fauna::beast::Beast;
use crate::fauna::cave::{CaveBound, floor_or};
use crate::fauna::place::Spot;
use crate::fauna::senses::tune::ROBOT_KG;
use crate::fauna::shelter::Struck;
use crate::fauna::tune::MAX_STEP;
use crate::life::Species;
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::screens::{Screen, playing};
use crate::space::Anchor;
use crate::world::Terrain;

/// A line of the ground erupting out from where the forefeet of a rift went in.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Rift {
    /// The flat frame it runs in, the frame of the animal.
    pub spot: Spot,
    /// Where it starts, `(x, z)` in that frame.
    pub from: Vec2,
    /// The flat unit way it runs.
    pub way: Vec2,
    /// Metres from its start its head has run.
    pub run: f32,
    /// Metres from its start at which it ends.
    pub reach: f32,
    /// Metres the ground rises at its head.
    pub high: f32,
    /// Metres from its start of its next burst.
    pub next: f32,
    /// True once it struck the robot.
    pub struck: bool,
}

/// What the rifts read and write.
#[derive(SystemParam)]
pub struct Rifts<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    terrain: Res<'w, Terrain>,
    anchor: Res<'w, Anchor>,
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    blows: Struck<'w, 's>,
    quakes: MessageWriter<'w, Quake>,
    sounds: MessageWriter<'w, Impact>,
    beasts: Query<'w, 's, &'static Beast>,
}

/// Returns the wind-up, the drive of the forefeet and the rest in seconds of a rift, from the wind-up
/// `base` and the rest `open` of the size of the body.
pub fn spans((base, open): (f32, f32)) -> (f32, f32, f32) {
    ((RIFT.0 * base).min(BOSS_WIND.1), FALL.0, RIFT.1 * open)
}

/// Returns true when the head of `rift`, `was` metres out a frame ago, passes a robot whose middle is
/// at `robot` in its frame over ground `floor` high: the robot stands within [`RIFT_WIDE`] of its line,
/// between where its head was and is, its soles under the height the ground rises to.
pub fn erupts(rift: &Rift, was: f32, robot: Vec3, floor: f32) -> bool {
    let gap = robot.xz() - rift.from;
    let along = gap.dot(rift.way);
    let side = (gap - rift.way * along).length();
    let soles = robot.y - 0.5 * BODY_LENGTH - BODY_RADIUS;
    let passed = along >= was - BODY_RADIUS && along <= rift.run + BODY_RADIUS;
    passed && side <= RIFT_WIDE + BODY_RADIUS && soles - floor <= rift.high
}

/// Returns the height of the ground under `(x, z)` of the frame `spot` on `terrain`: the floor of
/// `cave` when the animal lives in one.
fn floor(terrain: &Terrain, (spot, cave): (&Spot, Option<&CaveBound>), at: Vec2) -> f32 {
    floor_or(cave, at, |q| spot.ground(terrain, q))
}

/// Throws the ground up at `at` in the frame of `rift`, under `gravity`: its cracks, rock and dust in
/// the colour of the ground, and the thud of it.
fn erupt(r: &mut Rifts, rift: &Rift, at: Vec3, gravity: f32) {
    let pos = rift.spot.planet(at);
    let (place, up) = (
        r.anchor.to_render(pos),
        r.anchor.rotation_to_render(rift.spot.rot) * Vec3::Y,
    );
    let colour = ground_colour(&r.terrain, pos);
    let rise = 2.0 * gravity * rift.high;
    r.sounds
        .write(thud(place, 0.5 * RIFT_ROCK.1 * rise, (RIFT_ROCK.1, false)));
    r.quakes.write(Quake {
        at: place,
        up,
        size: RIFT_ROCK.0,
        colour,
        shock: Shock::Stomp,
        ground: Some((place, up)),
    });
}

/// Sends the blow of the ground rising under the robot at render position `robot`, under `gravity`,
/// once, when the head of `rift`, `was` metres out a frame ago, passes it: thrown up at the speed the
/// ground rises to its height.
fn strike(
    r: &mut Rifts,
    rift: &mut Rift,
    (was, robot): (f32, Vec3),
    (ground, gravity): (f32, f32),
) {
    let local = rift.spot.local(r.anchor.to_frame(robot));
    if rift.struck || !erupts(rift, was, local, ground) {
        return;
    }
    rift.struck = true;
    let speed = (2.0 * gravity * rift.high).sqrt();
    r.blows.write(Blow {
        at: robot,
        joules: RIFT_HARM * 0.5 * ROBOT_KG * speed * speed,
        cut: false,
        dir: r.anchor.rotation_to_render(rift.spot.rot) * Vec3::Y,
        momentum: ROBOT_KG * speed,
        by: None,
        kind: crate::combat::Blow::Blast,
        parryable: false,
    });
}

/// Runs every rift out at [`RIFT_SPEED`], throws the ground up every [`RIFT_STEP`] its head passes,
/// strikes the robot of this machine where it passes it, and takes away a rift that reached its end.
pub fn run(mut r: Rifts, mut rifts: Query<(Entity, &mut Rift)>) {
    let dt = r.time.delta_secs().min(MAX_STEP);
    let gravity = r.terrain.globe().gravity() as f32;
    let robot = r.robot.single().ok().map(|t| t.translation);
    for (entity, mut rift) in &mut rifts {
        if rift.run >= rift.reach {
            r.commands.entity(entity).despawn();
            continue;
        }
        let was = rift.run;
        rift.run = (was + RIFT_SPEED * dt).min(rift.reach);
        let spot = rift.spot;
        let cave = chamber(r.beasts.iter(), &spot);
        let place = (&spot, cave.as_ref());
        while rift.next <= rift.run {
            let at = rift.from + rift.way * rift.next;
            let under = Vec3::new(at.x, floor(&r.terrain, place, at), at.y);
            erupt(&mut r, &rift, under, gravity);
            rift.next += RIFT_STEP;
        }
        if let Some(robot) = robot {
            let local = spot.local(r.anchor.to_frame(robot)).xz();
            let ground = floor(&r.terrain, place, local);
            strike(&mut r, &mut rift, (was, robot), (ground, gravity));
        }
    }
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Rift`]: as the forefeet go in at the end of
/// its strike the ground thumps, and a rift runs out toward where the robot of `scene` will be when
/// its head gets there.
pub(super) fn step_rift(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    if mind.timer < mind.beat.wind + mind.beat.strike || mind.sent {
        return;
    }
    mind.sent = true;
    let feet = forefeet(&beast.motion, &species.body);
    thump(ctx, (beast, species), (feet, scene.gravity));
    let ahead = scene.foe.1.xz()
        + mind.plan.drift.xz() * (scene.foe.1.xz().distance(feet.xz()) / RIFT_SPEED);
    let rift = Rift {
        spot: beast.spot,
        from: feet.xz(),
        way: (ahead - feet.xz()).normalize_or(mind.target_dir.xz()),
        run: 0.0,
        reach: RIFT_REACH * species.body.length,
        high: RIFT_HIGH * apex(scene.gravity),
        next: 0.0,
        struck: false,
    };
    ctx.commands
        .spawn((Name::new("Rift"), rift, DespawnOnEnter(Screen::Title)));
}

/// Registers the run of the rifts while the game plays.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        run.run_if(any_with_component::<Rift>).run_if(playing),
    );
}
