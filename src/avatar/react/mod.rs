//! Reactions: how a robot shows the blows it takes and the evasions it makes, by weight and by
//! direction, laid over its pose after the strike and the stagger of the blow.
//!
//! A light blow flinches the chest and the head away from it, a heavy one or a broken guard
//! staggers the whole body with the arms flung out, a crushing one knocks it down and it gets up
//! again. A parry snaps the chest up into the blade. A dodge lays nothing over the body: its roll
//! is a pose of its own, see `hurt::dodge`, and arms swept back over it would open the tuck.
//!
//! Each reaction builds, holds and lets go back to the pose it came from ([`shape`]); a stronger
//! one takes the place of a weaker one, blending from the pose the body shows ([`blend`]), and a
//! hitstop holds it where it is. The push and the fall of the blow itself stay with the stagger of
//! [`super::hurt`], which lays the body down on a fall: a knockdown then keeps to the chest, the
//! head and the arms.

mod beast;
mod blend;
mod limbs;
mod shape;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_beast;
#[cfg(test)]
mod tests_blend;

pub use shape::{React, Reaction};

use bevy::prelude::*;

use super::hurt::Reel;
use super::own::Own;
use super::{Avatar, AvatarSet};
use crate::combat::{Evade, Hit, HitStop, Weight};
use crate::screens::playing;

/// Returns the reaction a blow of `weight` shows: a flinch for a light one or one a guard took, a
/// stagger for a heavy one or one that broke the guard or the poise, a knockdown for a crushing one.
pub fn reaction(weight: &Weight, guarded: bool, broke: bool) -> Reaction {
    let by_weight = match weight {
        Weight::Light => Reaction::Flinch,
        Weight::Heavy => Reaction::Stagger,
        Weight::Crushing => Reaction::Knockdown,
    };
    match (guarded, broke, by_weight) {
        (_, true, Reaction::Flinch) => Reaction::Stagger,
        (true, false, _) => Reaction::Flinch,
        _ => by_weight,
    }
}

/// Returns the body a blow or an evasion of `on` concerns: the body of the local player when it is
/// that player, else `on` itself.
fn body_of(on: Entity, own: &Own) -> Entity {
    match own.body() {
        Some((player, body)) if player == on => body,
        _ => on,
    }
}

/// Starts `kind` on `body`, pushed along `push` in the frame of the body, unless a stronger
/// reaction holds it. A reaction under way hands over from the pose it shows, on a body laid down
/// by its stagger or not.
fn start(
    commands: &mut Commands,
    body: Entity,
    (now, reel): (Option<&React>, Option<&Reel>),
    (kind, push): (Reaction, Vec2),
) {
    let fallen = reel.is_some_and(|reel| reel.fall);
    match now {
        Some(now) if now.yields(kind) => {
            commands.entity(body).insert(now.then(kind, push, fallen));
        }
        None => {
            commands.entity(body).insert(React::new(kind, push));
        }
        Some(_) => {}
    }
}

/// The robots that can react: where each is drawn, its reaction under way and its stagger.
type Reacting<'w, 's> = Query<
    'w,
    's,
    (
        &'static GlobalTransform,
        Option<&'static React>,
        Option<&'static Reel>,
    ),
    With<Avatar>,
>;

/// Shows every blow that landed on a robot: its reaction by weight, pushed into the body against
/// the normal of the struck surface.
pub fn struck(mut hits: MessageReader<Hit>, own: Own, bodies: Reacting, mut commands: Commands) {
    for hit in hits.read() {
        let body = body_of(hit.on, &own);
        let Ok((placed, now, reel)) = bodies.get(body) else {
            continue;
        };
        let local = placed.rotation().inverse() * -hit.normal;
        let push = Vec2::new(local.x, -local.z);
        let kind = reaction(&hit.weight, hit.guarded, hit.broke);
        start(&mut commands, body, (now, reel), (kind, push));
    }
}

/// Shows every parry as a snap of the chest. A dodge shows as its roll alone.
pub fn evaded(
    mut evasions: MessageReader<Evade>,
    own: Own,
    bodies: Query<(Option<&React>, Option<&Reel>), With<Avatar>>,
    mut commands: Commands,
) {
    for evasion in evasions.read() {
        let Evade::Parry { by, .. } = evasion else {
            continue;
        };
        let body = body_of(*by, &own);
        if let Ok(held) = bodies.get(body) {
            start(&mut commands, body, held, (Reaction::Parry, Vec2::ZERO));
        }
    }
}

/// Ages every reaction and lets it go once it is over. A hitstop holds them all where they are.
pub fn age(
    (time, stop): (Res<Time>, Option<Res<HitStop>>),
    mut commands: Commands,
    mut reacting: Query<(Entity, &mut React)>,
) {
    if stop.is_some_and(|stop| stop.left > 0.0) {
        return;
    }
    for (body, mut react) in &mut reacting {
        react.age += time.delta_secs();
        if react.age >= react.time() {
            commands.entity(body).remove::<React>();
        }
    }
}

/// Registers the reactions: read from the combat messages and aged before the body is posed.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Hit>().add_message::<Evade>();
    app.add_systems(
        Update,
        (
            struck.run_if(on_message::<Hit>),
            evaded.run_if(on_message::<Evade>),
            age.run_if(any_with_component::<React>),
            beast::jolt.run_if(on_message::<Hit>),
        )
            .chain()
            .before(AvatarSet::Animate)
            .run_if(playing),
    );
}
