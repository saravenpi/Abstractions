//! The whiskers: a few times a second an animal near the robot casts its ball along each way of its
//! ring against the solid things of the world that are not the ground (rocks, trees, placed props, the
//! base, ships), and remembers how far each way is free. The ball is the one its collisions
//! (`super::super::collide`) sweep, so it feels every solid thing that can stop it, a crate lower than its
//! chest too. Its mind closes the ways that end on one before it walks into it; the collisions stay the
//! last guard.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::guide::medium;
use super::level::Tier;
use super::probe::Medium;
use super::ring::{SLOTS, way};
use super::tune::{AHEAD, STRIDE, STRIDE_MIN};
use crate::fauna::beast::{Beast, Part};
use crate::fauna::bulk::capsule;
use crate::fauna::sync::RemoteFauna;
use crate::fauna::tune::MAX_STEP;
use crate::fauna::want::Lead;
use crate::fauna::{Dead, Frozen, gate, walk};
use crate::life::Species;
use crate::life::body::Body;
use crate::player::Player;
use crate::screens::playing;
use crate::space::Anchor;
use crate::world::{NOT_ANIMALS, Terrain, is_ground};

/// The colliders of the world, whose shape and layers tell the ground from the things on it.
type Shapes<'w, 's> = Query<
    'w,
    's,
    (&'static Collider, Option<&'static CollisionLayers>),
    (Without<Beast>, Without<Part>),
>;

/// The living animals that move.
type Movers<'w, 's> = Query<'w, 's, &'static mut Beast, (Without<Frozen>, Without<Dead>)>;

/// Returns the metres the whiskers of an animal of `species` reach: its body, a stride, and two probes
/// at its top speed.
fn reach(species: &Species) -> (f32, f32) {
    let body = &species.body;
    let radius = capsule(body.length, body.height).0;
    let near = (STRIDE * body.height).max(STRIDE_MIN);
    (
        radius,
        radius + near + 2.0 * near.max(AHEAD * species.history.speed),
    )
}

/// Returns the radius in metres of the ball an animal of `body` meets solid things with, and the height
/// of its middle over the root: its collisions sweep it and its whiskers cast it.
pub fn ball(body: &Body) -> (f32, f32) {
    let radius = capsule(body.length, body.height).0.max(0.2);
    (radius, (0.5 * body.height).max(radius).max(0.35))
}

/// Casts the whiskers of `beast` of `species` through `cast`, which returns how far its ball from a point
/// of its frame along a unit way of it is free within some metres.
fn sweep(beast: &mut Beast, species: &Species, cast: &dyn Fn(Vec3, Vec3, f32) -> Option<f32>) {
    let (_, far) = reach(species);
    let from = beast.motion.root.at + Vec3::Y * ball(&species.body).1;
    for (i, solid) in beast.wits.mind.solid.iter_mut().enumerate() {
        let dir = way(i);
        let free = cast(from, Vec3::new(dir.x, 0.0, dir.y), far);
        *solid = free.unwrap_or(f32::INFINITY);
    }
}

/// Returns true when the whiskers of `beast` of `species` are due, `metres` from the robot, after `dt`
/// more seconds: never for a carcass or a body of the air, and an animal too far for whiskers forgets
/// what they felt.
fn due(beast: &mut Beast, species: &Species, (metres, dt): (f32, f32)) -> bool {
    if matches!(beast.lead, Lead::Carcass { .. }) || medium(species) == Medium::Air {
        return false;
    }
    let tier = Tier::at(metres, species.body.length);
    let mind = &mut beast.wits.mind;
    mind.felt += dt.min(MAX_STEP);
    if !tier.whisk.is_finite() {
        mind.solid = [f32::INFINITY; SLOTS];
        return false;
    }
    let due = mind.felt >= tier.whisk;
    if due {
        mind.felt = 0.0;
    }
    due
}

/// Returns the free metres in front of the ball `shape` of `radius` metres cast by `query` from the render
/// position `origin` along `way` within `far` metres, to the first solid thing `solid` keeps.
pub(super) fn free(
    query: &SpatialQuery,
    (shape, radius): (&Collider, f32),
    (origin, way, far): (Vec3, Dir3, f32),
    solid: &dyn Fn(Entity) -> bool,
) -> Option<f32> {
    let filter = SpatialQueryFilter::from_mask(NOT_ANIMALS);
    let config = ShapeCastConfig {
        ignore_origin_penetration: true,
        ..ShapeCastConfig::from_max_distance(far)
    };
    let hit =
        query.cast_shape_predicate(shape, origin, Quat::IDENTITY, way, &config, &filter, solid);
    hit.map(|h| h.distance + radius)
}

/// Casts the whiskers of every living drawn animal this machine steers whose turn it is.
pub fn feel(
    (terrain, anchor, time): (Res<Terrain>, Res<Anchor>, Res<Time>),
    (query, shapes): (SpatialQuery, Shapes),
    player: Query<(Entity, &Transform), With<Player>>,
    remote: Option<Res<RemoteFauna>>,
    mut beasts: Movers,
) {
    let (Some(life), Ok((me, robot))) = (terrain.globe().life(), player.single()) else {
        return;
    };
    let robot = anchor.to_frame(robot.translation);
    let solid = |e: Entity| e != me && shapes.get(e).is_ok_and(|(c, layers)| !is_ground(c, layers));
    let steered = |b: &Beast| !remote.as_deref().is_some_and(|r| r.contains(b.lead.key()));
    for mut beast in &mut beasts {
        let species = life.species.get(usize::from(beast.index));
        let Some(species) = species.filter(|_| steered(&beast)) else {
            continue;
        };
        let spot = beast.spot;
        let metres = spot.planet(beast.motion.root.at).distance(robot) as f32;
        if !due(&mut beast, species, (metres, time.delta_secs())) {
            continue;
        }
        let (turn, radius) = (anchor.rotation_to_render(spot.rot), ball(&species.body).0);
        let shape = Collider::sphere(radius);
        let cast = |from: Vec3, dir: Vec3, far: f32| {
            let way = Dir3::new(turn * dir).ok()?;
            free(
                &query,
                (&shape, radius),
                (anchor.to_render(spot.planet(from)), way, far),
                &solid,
            )
        };
        sweep(&mut beast, species, &cast);
    }
}

/// Registers the whiskers: before the walk, in play on a living planet, once the colliders are known.
pub(in crate::fauna) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        feel.before(walk::walk)
            .run_if(playing)
            .run_if(gate::living)
            .run_if(resource_exists::<avian3d::collider_tree::ColliderTrees>)
            .run_if(any_with_component::<Beast>),
    );
}
