//! The walk: every frame, each drawn animal heads for its place at universe time, or its den when
//! wounded, acts on the stance its senses set, steps its motion on the drawn ground and poses its
//! parts. A poisoned or sleepy animal walks slower and a stunned one stands. An animal that lives in
//! a cave walks the floor of its chamber and stays in it.

mod aim;

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use self::aim::{aim, pace};
use super::cave::{floor_or, walled_or};
use super::collide::actor::axis;
use super::herds::{Herds, Land};
use super::steer::Pace;
use super::sync::RemoteFauna;
use super::tune::{DRIFT, MAX_STEP};
use super::urge::{Minds, Place};
use super::{
    Frozen,
    beast::{Beast, Part},
    gate::{Spec, footing},
    ground::Heights,
    want::Lead,
};
use crate::avatar::Avatar;
use crate::combat::Ailing;
use crate::home::Base;
use crate::life::{Species, herd::Herd, hunt::Hunt};
use crate::player::Player;
use crate::space::{Anchor, Clock, Placed};
use crate::world::{Chunks, Solid, SolidGround, Terrain};

#[cfg(test)]
pub(super) use self::aim::close;

/// What the walk reads and writes.
#[derive(SystemParam)]
pub struct Walk<'w, 's> {
    clock: Res<'w, Clock>,
    time: Res<'w, Time>,
    terrain: Res<'w, Terrain>,
    ground: SolidGround<'w>,
    chunks: Option<Res<'w, Chunks>>,
    anchor: Res<'w, Anchor>,
    spec: Res<'w, Spec>,
    base: Option<Res<'w, Base>>,
    herds: ResMut<'w, Herds>,
    remote: Option<Res<'w, RemoteFauna>>,
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    remotes: Remotes<'w, 's>,
    beasts: Beasts<'w, 's>,
    parts: Parts<'w, 's>,
}

/// Drawn unfrozen beasts with what ails them.
type Beasts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Beast,
        &'static mut Placed,
        Option<&'static Ailing>,
    ),
    Without<Frozen>,
>;

/// The robots of the other players standing free on the planet.
type Remotes<'w, 's> =
    Query<'w, 's, &'static Transform, (With<Avatar>, Without<ChildOf>, Without<Player>)>;

/// The drawn parts of the animals.
type Parts<'w, 's> =
    Query<'w, 's, &'static mut Transform, (With<Part>, Without<Player>, Without<Avatar>)>;

/// What the walk keeps from frame to frame, so it never allocates once warm.
#[derive(Default)]
pub struct Scratch {
    /// Herds of the drawn animals at this frame's time, by identity.
    herds: Vec<(u64, Option<Herd>)>,
    /// Heights of the drawn ground read so far.
    heights: Heights,
    /// Planet positions of the local and remote robots this frame.
    robots: Vec<DVec3>,
    /// What the minds of the drawn animals share this frame.
    minds: Minds,
}

/// What every animal reads this frame.
struct Ctx<'a> {
    solid: Solid<'a>,
    chunks: Option<&'a Chunks>,
    time: f64,
    dt: f32,
    robots: &'a [DVec3],
    scratch: &'a Scratch,
    hunts: &'a [Hunt],
    remote: Option<&'a RemoteFauna>,
}

/// Steps every drawn animal and poses its parts.
pub fn walk(mut w: Walk, mut scratch: Local<Scratch>) {
    let globe = w.terrain.globe().clone();
    let (Some(life), Some(planet), Ok(robot)) =
        (globe.life(), w.spec.planet.clone(), w.robot.single())
    else {
        return;
    };
    let at = w.anchor.to_frame(robot.translation);
    let land = Land {
        globe: &globe,
        life,
        planet: &planet,
    };
    gather(&mut scratch, &mut w, land, at);
    let ctx = Ctx {
        solid: w.ground.solid(),
        chunks: w.chunks.as_deref(),
        time: w.clock.seconds,
        dt: w.time.delta_secs().min(MAX_STEP),
        robots: &scratch.robots,
        scratch: &scratch,
        hunts: &w.herds.hunts,
        remote: w.remote.as_deref(),
    };
    for (mut beast, mut placed, ailing) in &mut w.beasts {
        let species = life.species.get(usize::from(beast.index));
        if let Some(species) = species.filter(|_| !matches!(beast.lead, Lead::Carcass { .. })) {
            let ill = (species, ailing.map_or(1.0, Ailing::pace));
            step(&ctx, (&mut beast, &mut placed), ill, &mut w.parts);
        }
    }
}

/// Readies the scratch for this frame: fills it with the robots and herds of the drawn animals, those
/// of the caves left out as they belong to no herd of the planet, forgets which grid each chunk is
/// drawn on, and every height read when the terrain changed or a hole was dug.
fn gather(scratch: &mut Scratch, w: &mut Walk, land: Land, robot: DVec3) {
    if w.ground.changed() {
        scratch.heights.clear();
        scratch.minds.clear();
    }
    scratch.heights.regrid();
    scratch.robots.clear();
    scratch.robots.push(robot);
    scratch
        .robots
        .extend(w.remotes.iter().map(|t| w.anchor.to_frame(t.translation)));
    let time = w.clock.seconds;
    scratch.herds.clear();
    scratch.minds.bodies.clear();
    scratch.minds.house = house(w);
    for (beast, _, _) in &w.beasts {
        let species = land.life.species.get(usize::from(beast.index));
        let here = beast.spot.planet(beast.motion.root.at);
        let (ends, radius) = species.map_or(((here, here), 0.2), |s| axis(beast, s));
        scratch.minds.bodies.push((beast.lead.key(), ends, radius));
        let (Lead::Herd { id, .. }, None) = (beast.lead, beast.cave) else {
            continue;
        };
        if !scratch.herds.iter().any(|(h, _)| *h == id) {
            scratch.herds.push((id, w.herds.herd(land, id, time)));
        }
    }
}

/// Returns the grounds of the habitat of the base, their middle and their radius in metres, when the
/// base stands on the planet the animals walk.
fn house(w: &Walk) -> Option<(DVec3, f32)> {
    let base = w
        .base
        .as_deref()
        .filter(|b| footing(&w.anchor) == Some(b.body))?;
    let (at, radius) = base.grounds();
    Some((at, radius as f32))
}

/// Steps one animal of `species` and poses its parts. The machine that steers it slows it to the
/// share `slow` of its pace that what ails it leaves: none while it is stunned. An animal of a cave
/// is held inside its chamber, on its floor.
fn step(
    ctx: &Ctx,
    (beast, placed): (&mut Beast, &mut Placed),
    (species, slow): (&Species, f32),
    parts: &mut Parts,
) {
    let pace = pace(ctx, beast, species);
    if let Some(target) = ctx.remote.and_then(|r| r.get(beast.lead.key())) {
        let src = (&ctx.solid, ctx.chunks, &ctx.scratch.heights);
        let when = (target, ctx.time, ctx.dt);
        super::sync::follow(src, (beast, placed), (species, parts), when, pace);
        return;
    }
    let pace = Pace {
        top: pace.top * slow,
        ..pace
    };
    stride(ctx, beast, species, pace);
    if let Some(cave) = beast.cave {
        let at = cave.hold(beast.motion.root.at.xz());
        beast.motion.root.at = Vec3::new(at.x, cave.floor(at), at.y);
    } else if beast.motion.root.at.xz().length() > DRIFT {
        super::sync::refit(ctx.solid.terrain(), (beast, placed));
    }
    pose(beast, species, parts);
}

/// Moves `beast` of `species` one step at `pace` towards its aim, through its mood and its mind, on
/// the drawn ground, or on the floor of its cave. The mind of an animal of a cave judges its way on
/// the walled floor, so it turns along the edge of its chamber instead of pushing into it.
fn stride(ctx: &Ctx, beast: &mut Beast, species: &Species, pace: Pace) {
    let aim = aim(ctx, beast, species);
    let sensed = beast.wits.focus.map(|f| (f.at, beast.wits.stance));
    let temper = beast.temper;
    beast.mood.feel(&temper, sensed, ctx.dt);
    let (spot, cave, heights) = (beast.spot, beast.cave, &ctx.scratch.heights);
    let slant = spot.slant(ctx.solid.terrain(), beast.motion.root.at.xz());
    let drawn = |x: f32, z: f32| heights.drawn(&ctx.solid, ctx.chunks, x, z);
    let surface = |p: Vec2| spot.ground_near(ctx.solid.terrain(), (&slant, p), drawn);
    let ground = |p: Vec2| floor_or(cave.as_ref(), p, surface);
    let walled = |p: Vec2| walled_or(cave.as_ref(), p, surface);
    let place = Place {
        terrain: ctx.solid.terrain(),
        slant: &slant,
        caved: cave.is_some(),
        dt: ctx.dt,
    };
    let minds = &ctx.scratch.minds;
    let drive = minds.urge(&place, (&mut *beast, species), (&aim, pace), &walled);
    beast.motion.step(&species.body, &drive, &ground, ctx.dt);
}

/// Poses the drawn parts of `beast` of `species` as its motion stands.
fn pose(beast: &Beast, species: &Species, parts: &mut Parts) {
    for (part, (at, turn, scale)) in beast.parts.iter().zip(beast.motion.pose(&species.body)) {
        if let Some(mut t) = part.and_then(|p| parts.get_mut(p).ok()) {
            t.set_if_neq(
                Transform::from_translation(at)
                    .with_rotation(turn)
                    .with_scale(scale),
            );
        }
    }
}
