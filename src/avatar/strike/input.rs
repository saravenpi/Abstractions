//! The hands of the local robot: the primary button swings, or stabs with a spear, unless it
//! breaks the rock, the ground or the placed thing aimed at (see `Interact::digs`); the secondary
//! button held guards, or draws a spear made to be thrown back and its release throws it, as a
//! trident in Minecraft; the mouse over the last moment picks the side; and the number key of the
//! held hotbar slot draws or stows the tool. The secondary button is the hand's only when its press
//! used nothing the robot aims at, see [`crate::player::Secondary`].

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use super::super::hurt::Dodging;
use super::super::{Avatar, AvatarPose, Mode};
use super::act::{Act, Ask, Strike};
use super::dir::{Dir, Strokes};
use super::held::Held;
use super::moves::tune::PLUNGE_HEIGHT;
use super::moves::{Context, Family, advance, swing_phase};
use super::pay::pay;
use crate::combat::{HitStop, Swing};
use crate::condition::Stamina;
use crate::craft::{Pack, wield::pressed};
use crate::player::{Interact, Player, Secondary, hand};
use crate::sim::PlayerId;

#[cfg(test)]
#[path = "tests_hands.rs"]
mod tests_hands;

/// The button that swings, or stabs with a spear.
pub const PRIMARY: MouseButton = crate::player::PRIMARY;

/// The button that holds a guard up, or draws a spear back.
pub const SECONDARY: MouseButton = crate::player::SECONDARY;

/// A spear let go by `body` after a draw of `share` of a full one.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Loose {
    /// Root of the body that threw it.
    pub body: Entity,
    /// Share of a full draw, 0 to 1.
    pub share: f32,
}

/// Finds the body of the local robot and its player.
#[derive(SystemParam)]
pub struct Robot<'w, 's> {
    /// Every body, with its player.
    bodies: Query<'w, 's, (Entity, &'static ChildOf), With<Avatar>>,
    /// Every player.
    players: Query<'w, 's, &'static PlayerId, With<Player>>,
}

impl Robot<'_, '_> {
    /// Returns the body of the local robot and its player entity.
    pub fn pair(&self) -> Option<(Entity, Entity)> {
        let local = |(_, of): &(Entity, &ChildOf)| {
            self.players
                .get(of.parent())
                .is_ok_and(|id| *id == PlayerId::LOCAL)
        };
        self.bodies
            .iter()
            .find(local)
            .map(|(body, of)| (body, of.parent()))
    }

    /// Returns the body of the local robot.
    pub fn body(&self) -> Option<Entity> {
        self.pair().map(|(body, _)| body)
    }
}

/// Returns the moment a body posed by `pose` strikes in, or nothing when it may not use its
/// hands: on its feet it swings, at a run it runs a blow in, and high enough in a jump or a fall
/// it plunges.
fn context(pose: &AvatarPose) -> Option<Context> {
    let aloft = matches!(pose.mode, Mode::Jump | Mode::Fall) && pose.clearance > PLUNGE_HEIGHT;
    let standing = matches!(pose.mode, Mode::Idle | Mode::Walk | Mode::Run | Mode::Land);
    (standing || aloft).then_some(Context {
        running: pose.mode == Mode::Run,
        aloft,
    })
}

/// What the buttons may do this frame: whether each button is the hand's, and whether the held
/// tool is made to be thrown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Claims {
    /// The primary button breaks nothing the robot aims at: it swings.
    pub primary: bool,
    /// The press of the secondary button used nothing the robot aims at.
    pub secondary: bool,
    /// The held tool is made to be thrown: the secondary button draws it instead of guarding.
    pub thrown: bool,
}

/// Returns what the buttons ask of hands that are `free` to strike under `claims`, the mouse
/// asking `dir`. A tool made to be thrown has no guard: the secondary button draws it back, and
/// its release throws it.
pub fn asked(buttons: &ButtonInput<MouseButton>, claims: Claims, free: bool, dir: Dir) -> Ask {
    let hold = claims.secondary && buttons.pressed(SECONDARY);
    Ask {
        strike: free && claims.primary && buttons.just_pressed(PRIMARY),
        throw: free && claims.thrown && claims.secondary && buttons.just_pressed(SECONDARY),
        holding: claims.thrown && hold,
        guard: free && !claims.thrown && hold,
        charge: free && claims.primary && buttons.pressed(PRIMARY),
        dir,
    }
}

/// Tells the other systems when the blow of `body` with `held` changes phase or turns heavy, from
/// what its strike was, `was`, to what it is.
fn tell(
    swings: &mut MessageWriter<Swing>,
    body: Entity,
    (was, now): (&Strike, &Strike),
    held: &Held,
) {
    let phase = swing_phase(now.act);
    let same = swing_phase(was.act) == phase && was.chain.heavy == now.chain.heavy;
    let Some(phase) = phase.filter(|_| !same) else {
        return;
    };
    swings.write(Swing {
        by: body,
        move_id: now.chain.id(Family::of_shape(held)),
        phase,
        heavy: now.chain.heavy,
        parryable: true,
    });
}

/// The local robot, its pack, what the buttons do in context and the stamina that pays for a
/// swing.
type Wielder<'w, 's> = (
    Robot<'w, 's>,
    Option<Res<'w, Pack>>,
    (Option<Res<'w, Interact>>, Option<Res<'w, Secondary>>),
    Option<ResMut<'w, Stamina>>,
);

/// Reads the mouse and the keys into the strike of the local robot and tells every change of the
/// phase of its blow. A swing starts, and turns heavy, only when the stamina pays for it, and never
/// inside the invulnerability of a dodge. The strike stands still during a hitstop, and a tool
/// slung over the back is stowed once the stow ends.
pub fn ask(
    (time, buttons, keys): (
        Res<Time>,
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
    ),
    (motion, mut strokes, stops): (Res<AccumulatedMouseMotion>, ResMut<Strokes>, Stops),
    (robot, pack, (interact, secondary), mut stamina): Wielder,
    mut bodies: Query<(&mut Strike, &mut Held, &AvatarPose, Option<&Dodging>)>,
    (mut loose, mut swings): (MessageWriter<Loose>, MessageWriter<Swing>),
) {
    let now = time.elapsed_secs();
    strokes.push(now, motion.delta);
    let dir = strokes.dir(now);
    let Some(body) = robot.body() else { return };
    let Ok((mut strike, mut held, pose, dodge)) = bodies.get_mut(body) else {
        return;
    };
    toggle(pack.as_deref(), &keys, (&mut held, &mut strike));
    let has_gun = pack.as_deref().is_some_and(|p| p.held_gun().is_some());
    let dashing = dodge.is_some_and(Dodging::untouchable);
    let moment = context(pose).filter(|_| held.out && !has_gun && !dashing);
    let claims = Claims {
        primary: interact.is_none_or(|interact| !interact.digs()),
        secondary: hand(secondary.as_deref()),
        thrown: held.thrown(),
    };
    let ask = asked(&buttons, claims, moment.is_some(), dir);
    let dt = stilled(&stops, time.delta_secs());
    let (was, stowing) = (*strike, matches!(strike.act, Act::Stow(_)));
    if let Some(share) = advance(&mut strike, &held, &ask, moment.unwrap_or_default(), dt) {
        loose.write(Loose { body, share });
    }
    pay(stamina.as_deref_mut(), &held, (&was, &mut *strike));
    tell(&mut swings, body, (&was, &strike), &held);
    if stowing && !matches!(strike.act, Act::Stow(_)) {
        held.out = false;
    }
}

/// The one hit-stop of the fight, which pauses every strike.
type Stops<'w> = Option<Res<'w, HitStop>>;

/// Returns the seconds a strike runs this frame of `dt` seconds: none while the hit-stop holds the
/// fight.
fn stilled(pause: &Stops, dt: f32) -> f32 {
    let held = pause.as_deref().is_some_and(|pause| pause.left > 0.0);
    if held { 0.0 } else { dt }
}

/// Draws or stows the tool of `held` when the number key of its hotbar slot goes down, which leaves
/// `strike` ready.
fn toggle(
    pack: Option<&Pack>,
    keys: &ButtonInput<KeyCode>,
    (held, strike): (&mut Mut<Held>, &mut Mut<Strike>),
) {
    if pack.is_some_and(|p| pressed(keys) == Some(p.bar.held)) {
        held.out = !held.out;
        strike.act = Act::Ready;
    }
}
