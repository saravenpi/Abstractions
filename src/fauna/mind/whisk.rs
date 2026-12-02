//! The whiskers: a few times a second an animal near the robot casts one ray along each way of its
//! ring, at chest height, against the solid things of the world that are not the ground (rocks, trees,
//! placed props, the base, ships), and remembers how far each way is free. Its mind closes the ways
//! that end on one before it walks into it; the collisions (`super::super::collide`) stay the last guard.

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
use crate::player::Player;
use crate::screens::playing;
use crate::space::Anchor;
use crate::world::{NOT_ANIMALS, Terrain};

/// The colliders of the world, whose shape tells the ground from the things that stand on it.
type Shapes<'w, 's> = Query<'w, 's, &'static Collider, (Without<Beast>, Without<Part>)>;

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

/// Casts the whiskers of `beast` of `species` through `cast`, which returns how far a ray from a point
/// of its frame along a unit way of it is free within some metres.
fn sweep(beast: &mut Beast, species: &Species, cast: &dyn Fn(Vec3, Vec3, f32) -> Option<f32>) {
    let body = &species.body;
    let (radius, far) = reach(species);
    let lift = (0.5 * body.height).max(radius).max(0.35);
    let from = beast.motion.root.at + Vec3::Y * lift;
    for i in 0..SLOTS {
        let dir = way(i);
        let free = cast(from, Vec3::new(dir.x, 0.0, dir.y), far);
        beast.wits.mind.solid[i] = free.unwrap_or(f32::INFINITY);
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
    mind.felt += dt;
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
    let dt = time.delta_secs().min(MAX_STEP);
    let filter = SpatialQueryFilter::from_mask(NOT_ANIMALS);
    let solid = |e: Entity| {
        e != me
            && shapes
                .get(e)
                .is_ok_and(|c| c.shape().as_trimesh().is_none())
    };
    let steered = |b: &Beast| !remote.as_deref().is_some_and(|r| r.contains(b.lead.key()));
    for mut beast in &mut beasts {
        let species = life.species.get(usize::from(beast.index));
        let Some(species) = species.filter(|_| steered(&beast)) else {
            continue;
        };
        let spot = beast.spot;
        let metres = spot.planet(beast.motion.root.at).distance(robot) as f32;
        let turn = anchor.rotation_to_render(spot.rot);
        let cast = |from: Vec3, dir: Vec3, far: f32| {
            let way = Dir3::new(turn * dir).ok()?;
            let origin = anchor.to_render(spot.planet(from));
            let hit = query.cast_ray_predicate(origin, way, far, true, &filter, &solid);
            hit.map(|h| h.distance)
        };
        if due(&mut beast, species, (metres, dt)) {
            sweep(&mut beast, species, &cast);
        }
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
