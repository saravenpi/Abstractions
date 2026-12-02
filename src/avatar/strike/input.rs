//! The hands of the local robot: the primary button swings, or stabs with a spear; the throw key
//! held draws a spear back and its release throws it; the secondary button guards; the mouse over the
//! last moment picks the side; and the number key of the held hotbar slot draws or stows the tool.

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use super::super::{Avatar, AvatarPose, Mode};
use super::act::{Act, Ask, Strike};
use super::dir::{Dir, Strokes};
use super::held::Held;
use super::moves::tune::PLUNGE_HEIGHT;
use super::moves::{Context, Family, advance, swing_phase};
use super::stop::Hitstop;
use crate::combat::tune::SWING_COST;
use crate::combat::{HitStop, Swing};
use crate::condition::Stamina;
use crate::craft::build::mass;
use crate::craft::{Pack, wield::pressed};
use crate::player::Player;
use crate::settings::{Persistent, Settings};
use crate::sim::PlayerId;

/// The button that swings, or stabs with a spear.
pub const PRIMARY: MouseButton = MouseButton::Left;

/// The button that holds a guard up.
pub const SECONDARY: MouseButton = MouseButton::Right;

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

/// Returns what the buttons and the throw key `throw` of `keys` ask of hands that are `free` to
/// strike, the mouse asking `dir`.
fn asked(
    (buttons, keys): (&ButtonInput<MouseButton>, &ButtonInput<KeyCode>),
    throw: KeyCode,
    free: bool,
    dir: Dir,
) -> Ask {
    Ask {
        strike: free && buttons.just_pressed(PRIMARY),
        throw: free && keys.just_pressed(throw),
        holding: keys.pressed(throw),
        guard: free && buttons.pressed(SECONDARY),
        charge: free && buttons.pressed(PRIMARY),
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

/// Reads the mouse and the keys into the strike of the local robot and tells every change of the
/// phase of its blow. A swing starts only when the stamina pays for it. The strike stands still during a hitstop it is in, and a tool slung over the
/// back is stowed once the stow ends.
pub fn ask(
    (time, buttons, keys): (
        Res<Time>,
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
    ),
    (motion, mut strokes, stops): (Res<AccumulatedMouseMotion>, ResMut<Strokes>, Stops),
    (robot, pack, settings, mut stamina): (
        Robot,
        Option<Res<Pack>>,
        Res<Persistent<Settings>>,
        Option<ResMut<Stamina>>,
    ),
    mut bodies: Query<(&mut Strike, &mut Held, &AvatarPose)>,
    (mut loose, mut swings): (MessageWriter<Loose>, MessageWriter<Swing>),
) {
    let now = time.elapsed_secs();
    strokes.push(now, motion.delta);
    let dir = strokes.dir(now);
    let Some(body) = robot.body() else { return };
    let Ok((mut strike, mut held, pose)) = bodies.get_mut(body) else {
        return;
    };
    toggle(pack.as_deref(), &keys, (&mut held, &mut strike));
    let has_gun = pack.as_deref().is_some_and(|p| p.held_gun().is_some());
    let moment = context(pose).filter(|_| held.out && !has_gun);
    let ask = asked(
        (&buttons, &keys),
        settings.controls.keys.throw,
        moment.is_some(),
        dir,
    );
    let dt = stilled(&stops, body, time.delta_secs());
    let (was, stowing) = (*strike, matches!(strike.act, Act::Stow(_)));
    if let Some(share) = advance(&mut strike, &held, &ask, moment.unwrap_or_default(), dt) {
        loose.write(Loose { body, share });
    }
    let begun = matches!(strike.act, Act::Windup(_)) && !matches!(was.act, Act::Windup(_));
    if begun && !stamina.as_deref_mut().is_none_or(|s| s.spend(cost(&held))) {
        *strike = was;
    }
    tell(&mut swings, body, (&was, &strike), &held);
    if stowing && !matches!(strike.act, Act::Stow(_)) {
        held.out = false;
    }
}

/// Returns the stamina a swing of `held` costs: a base and a share per kilogram of the tool.
pub fn cost(held: &Held) -> f32 {
    SWING_COST[0] + SWING_COST[1] * mass(&held.build.pieces())
}

/// The hitstops a strike stands still in: the one of the strike systems, held by the body that
/// struck, and the one of the combat, which pauses every fight.
type Stops<'w> = (Res<'w, Hitstop>, Option<Res<'w, HitStop>>);

/// Returns the seconds the strike of `body` runs this frame of `dt` seconds: none while a hitstop
/// holds it.
fn stilled((stop, pause): &Stops, body: Entity, dt: f32) -> f32 {
    let held = stop.holds(body) || pause.as_deref().is_some_and(|pause| pause.left > 0.0);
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
