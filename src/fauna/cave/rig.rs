//! The rig of the cave animal tests: the fauna stage on the home planet of the fauna rig, the robot at
//! the mouth of the first cave found there, and that cave put in the world as the stream puts it,
//! with the peopling, the sunk check and the bulk running after the walk.

use std::sync::Arc;

use bevy::math::{DMat3, DQuat, DVec3};
use bevy::prelude::*;

use super::InCave;
use super::people::people;
use crate::fauna::beast::Beast;
use crate::fauna::place::Spot;
use crate::fauna::rig::{START, planet, view};
use crate::fauna::stage::stage;
use crate::fauna::{bulk, sunk, walk};
use crate::space::Placed;
use crate::universe::BodyId;
use crate::world::caves::{CavePlan, Cavern, caves_near};
use crate::world::{Globe, Terrain};

/// Metres around a spot within which a cave is looked for.
const LOOK: f32 = 600.0;

/// A cave in the world of a fauna stage.
pub struct Den {
    /// The stage.
    pub app: App,
    /// The root of the cave.
    pub cave: Entity,
    /// Its plan.
    pub plan: CavePlan,
    /// Its frame, as the stream places its root.
    pub frame: Spot,
}

/// Returns the frame of a cave whose mouth is at chart position `at` of `terrain`: on the sea level
/// sphere, +Y up and +X along the chart x, as the cave stream frames it.
pub fn framed(terrain: &Terrain, at: Vec2) -> Spot {
    let up = terrain.up(at.x, at.y);
    let east = terrain.chart().east(at.x, at.y);
    Spot {
        origin: terrain.embed(at.x, 0.0, at.y),
        rot: DQuat::from_mat3(&DMat3::from_cols(east, up, east.cross(up))),
    }
}

/// Returns the first cave found near a few spots of the home planet `body` of `globe`, with its frame.
fn first(globe: &Arc<Globe>, body: BodyId) -> (CavePlan, Spot) {
    let spots = (0..24).map(|i| {
        let a = f64::from(i) * 0.7;
        DVec3::new(a.cos(), 0.3 * a.sin(), a.sin()).normalize()
    });
    spots
        .into_iter()
        .find_map(|dir| {
            let (terrain, _, ground) = view(globe, body, dir);
            let plan = caves_near(&terrain, ground.xz(), LOOK).into_iter().next()?;
            let frame = framed(&terrain, plan.entry_xz);
            Some((plan, frame))
        })
        .expect("a cave near one of the spots")
}

/// Returns the stage with the robot at the mouth of the first cave of the rig's planet, and that cave
/// in the world.
pub fn den() -> Den {
    let (body, globe, _) = planet(true);
    let (plan, frame) = first(&globe, body);
    let mut app = stage(globe, body, frame.origin.normalize(), START);
    let after = (people, sunk::check, bulk::bulk_up).chain();
    app.add_systems(Update, after.after(walk::walk));
    let placed = Placed {
        pos: frame.origin,
        rot: frame.rot,
    };
    let cave = app.world_mut().spawn((Cavern(plan.clone()), placed)).id();
    Den {
        app,
        cave,
        plan,
        frame,
    }
}

/// Returns the entities and the beasts of the animals living in a cave of `app`.
pub fn dwellers(app: &mut App) -> Vec<(Entity, Beast)> {
    let world = app.world_mut();
    let mut found = world.query_filtered::<(Entity, &Beast), With<InCave>>();
    found.iter(world).map(|(e, b)| (e, b.clone())).collect()
}
