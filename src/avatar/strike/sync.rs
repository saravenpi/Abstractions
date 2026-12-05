//! The held tool on the body: a view of the tool the hotbar holds. [`crate::craft::Held`] owns which
//! item is held; this puts it in the hands, or takes it out when the slot is empty.

use bevy::prelude::*;

use super::held::Held;
use super::input::Robot;
use crate::craft::build::Place;
use crate::craft::{Held as Chosen, Pack};
use crate::world::Terrain;

/// Returns true when the hotbar holds another tool than last frame, the pack changed, which is when
/// an edge goes dull or is dressed, or the body of the local robot is a new one. Without a hotbar
/// there is nothing to hold.
pub fn stale(
    (chosen, pack): (Option<Res<Chosen>>, Option<Res<Pack>>),
    robot: Robot,
    mut seen: Local<Option<Entity>>,
) -> bool {
    let body = robot.body();
    let new = body != *seen;
    *seen = body;
    let changed = pack.is_some_and(|pack| pack.is_changed());
    chosen.is_some_and(|chosen| chosen.is_changed() || changed) || new
}

/// Puts the tool the hotbar holds in the hands of the local robot, or empties them. The tool is
/// built from its item in the pack, for the gravity and air of the planet underfoot. A tool already
/// in the hands only learns whether its edge is dull now.
pub fn sync(
    mut commands: Commands,
    (chosen, pack, terrain): (Res<Chosen>, Res<Pack>, Res<Terrain>),
    robot: Robot,
    mut held: Query<&mut Held>,
) {
    let Some(body) = robot.body() else { return };
    let Some(hold) = chosen.0 else {
        commands.entity(body).remove::<Held>();
        return;
    };
    let Some(item) = pack.item(hold.id) else {
        return;
    };
    let place = Place::on(terrain.globe().gravity(), terrain.globe().record());
    if let Ok(mut now) = held.get_mut(body)
        && now.id == hold.id
    {
        let dull = item.dull(&place);
        if now.dull != dull {
            now.dull = dull;
        }
        return;
    }
    let tool = Held::new(item.recipe.clone(), hold.build, place);
    commands.entity(body).insert(Held {
        id: hold.id,
        ..tool
    });
}
