//! The shared setup of the tests of the drawn screen: an app with the page spawned and filled,
//! its keys and its clicks, and helpers that find a holder, a row and the words under a node.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::hands::{acts, choose, pick, switch};
use super::page::{Holder, spawn};
use super::paint::{redraw, stale};
use super::shelf::Entry;
use super::{Journey, View};
use crate::journey::progress::Progress;

/// Returns an app with the page spawned and filled once for `progress`, which reads its keys
/// and its clicks as the open screen does.
pub fn app(progress: Progress) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Journey>()
        .insert_resource(progress)
        .init_resource::<View>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_observer(pick)
        .add_systems(Startup, |mut commands: Commands| spawn(&mut commands))
        .add_systems(Update, (choose, switch, acts, redraw.run_if(stale)).chain());
    app.update();
    app
}

/// Presses `key` for one frame, then lets it go.
pub fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

/// Returns how many entities of `app` carry the component `C`.
pub fn count<C: Component>(app: &mut App) -> usize {
    let mut found = app.world_mut().query_filtered::<(), With<C>>();
    found.iter(app.world()).count()
}

/// Returns the entity of the holder `which`.
pub fn holder(app: &mut App, which: Holder) -> Entity {
    let mut found = app.world_mut().query::<(Entity, &Holder)>();
    let hit = found.iter(app.world()).find(|(_, h)| **h == which);
    hit.map(|(entity, _)| entity).expect("the holder")
}

/// Returns the row of the open list at `place`.
pub fn row(app: &mut App, place: usize) -> Entity {
    let mut found = app.world_mut().query::<(Entity, &Entry)>();
    let hit = found.iter(app.world()).find(|(_, entry)| entry.0 == place);
    hit.map(|(entity, _)| entity).expect("the row")
}

/// Returns `entity` and every node above it, nearest first.
pub fn line_up(world: &World, entity: Entity) -> Vec<Entity> {
    let mut chain = vec![entity];
    while let Some(up) = world.get::<ChildOf>(*chain.last().unwrap()) {
        chain.push(up.parent());
    }
    chain
}

/// Returns every text under `root`, `root` included, in the order they were spawned.
pub fn texts(world: &World, root: Entity) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(at) = stack.pop() {
        if let Some(text) = world.get::<Text>(at) {
            found.push(text.0.clone());
        }
        let kids = world.get::<Children>(at).map(|kids| kids.to_vec());
        stack.extend(kids.unwrap_or_default().into_iter().rev());
    }
    found
}
