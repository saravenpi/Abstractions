//! What the body sounds read from the game: the health of the robot of this machine and whether
//! the repair station works on it, handed straight to the audio thread when either changes. Out
//! of a world the body is whole and nothing mends it.

use bevy::prelude::*;

use super::super::feed::Bridge;
use super::super::shared::{Param, Shared, unit};
use crate::condition::Condition;
use crate::home::Bay;
use crate::screens::Screen;

impl Shared {
    /// Stores what the body sounds follow: the health of the robot and whether it is mended.
    pub(in crate::audio) fn publish_body(&self, health: f32, mending: bool) {
        self.set(Param::Health, unit(health));
        self.set(Param::Mending, f32::from(u8::from(mending)));
    }
}

/// Hands the health of the robot and the work of the repair station to the audio thread.
fn sense_body(condition: Res<Condition>, bay: Option<Res<Bay>>, bridge: Res<Bridge>) {
    let mending = bay.is_some_and(|bay| bay.working);
    bridge.0.publish_body(condition.health(), mending);
}

/// Hands a whole body that nothing mends to the audio thread, out of a world.
fn rest(bridge: Res<Bridge>) {
    bridge.0.publish_body(1.0, false);
}

/// Run condition: the body or the repair station changed.
fn moved(condition: Res<Condition>, bay: Option<Res<Bay>>) -> bool {
    condition.is_changed() || bay.is_some_and(|bay| bay.is_changed())
}

/// Registers the sensing of the body while a world is on screen.
pub(in crate::audio) fn plugin(app: &mut App) {
    app.init_resource::<Condition>()
        .init_resource::<Bridge>()
        .add_systems(OnExit(Screen::Gameplay), rest)
        .add_systems(
            Update,
            sense_body.run_if(moved).run_if(in_state(Screen::Gameplay)),
        );
}
