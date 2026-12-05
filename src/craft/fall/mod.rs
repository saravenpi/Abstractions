//! The fall of the robot: a body whose head or torso is gone is destroyed. The robot wakes in a
//! spare body at the home base, on the pad of the repair station inside the habitat, whole again,
//! and the gear it carried waits where it fell until it comes back for it.

mod cache;
mod health;
mod show;
#[cfg(test)]
mod tests;

pub use cache::{Cache, Left};

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Pack;
use super::pack::MAX_SLOTS;
use crate::avatar::hurt::Scars;
use crate::condition::Condition;
use crate::home::Base;
use crate::player::{Others, Player, berth};
use crate::screens::playing;
use crate::space::{Anchor, Frame};
use crate::ui::{Icon, Toast, Weight};

/// Run condition: the head or the torso of the robot is gone.
fn destroyed(condition: Res<Condition>) -> bool {
    condition.ruined()
}

/// Puts everything `pack` carries into the cache `left` at `at`, in the frame of `body`, with what
/// it already held: tools, firearms, armour, the armour and the backpack that were worn, and every
/// stack. A robot that carried nothing leaves no cache. The tools that are out in the world stay
/// where they are, and stay the robot's, and the spare body gets no second kit: the first waits in
/// the cache. A cache holds [`MAX_SLOTS`] slots: what a later fall cannot add stays in the pack.
pub fn leave(left: &mut Left, pack: &mut Pack, (body, at): (crate::universe::BodyId, DVec3)) {
    let mut cache = left.0.take().unwrap_or(Cache {
        body,
        at: at.to_array(),
        pack: Pack::default(),
    });
    let room = cache.pack.grid.len().max(MAX_SLOTS);
    cache.pack.grid.resize(room, None);
    cache.pack.pour(pack);
    left.0 = (!cache.pack.bare()).then_some(cache);
}

/// Returns the toast of a fall: the robot was destroyed, and where its gear is when it left a
/// cache.
pub fn fallen(cached: bool) -> Toast {
    let toast = Toast::note(Icon::Danger, "Your robot was destroyed").weighing(Weight::Warn);
    match cached {
        true => toast.with_detail("Your gear waits where it fell"),
        false => toast,
    }
}

/// Replaces a destroyed robot with a spare one: the gear it carried goes into the cache where it
/// fell, every part is whole again, and the body stands on the pad of the repair station of the
/// base, or beside it when another player stands there, when the planet it fell on is the one the
/// base stands on. A toast says so, once.
pub(crate) fn wake(
    mut commands: Commands,
    (mut condition, mut pack, mut left): (ResMut<Condition>, ResMut<Pack>, ResMut<Left>),
    (anchor, base): (Res<Anchor>, Option<Res<Base>>),
    (player, others): (Query<&Transform, With<Player>>, Query<&Transform, Others>),
    mut toasts: Option<MessageWriter<Toast>>,
) {
    let mut cached = false;
    if let (Ok(body), Frame::Surface(planet)) = (player.single(), anchor.frame) {
        let at = anchor.to_frame(body.translation);
        leave(&mut left, &mut pack, (planet, at));
        cached = left.0.is_some();
    }
    if let Some(toasts) = toasts.as_mut() {
        toasts.write(fallen(cached));
    }
    *condition = Condition::default();
    let Some(base) = base.filter(|base| anchor.frame == Frame::Surface(base.body)) else {
        return;
    };
    let others = others.iter().map(|at| at.translation);
    berth(&mut commands, (&anchor, &base), others);
}

/// Registers the fall, the cache and the way back to it.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Left>().add_systems(
        Update,
        (
            (cache::load, health::load),
            cache::store.run_if(resource_changed::<Left>),
            health::store.run_if(resource_changed::<Condition>),
            wake.run_if(destroyed).run_if(playing),
            show::show.run_if(show::wanted.and_then(resource_exists::<Scars>)),
            show::recover.run_if(any_with_component::<show::Waiting>),
        )
            .chain(),
    );
}
