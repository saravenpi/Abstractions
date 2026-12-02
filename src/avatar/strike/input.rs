//! The hands of the local robot: the primary button swings, or stabs with a spear; the throw key
//! held draws a spear back and its release throws it; the secondary button guards; the mouse over the
//! last moment picks the side; and the number key of the held hotbar slot draws or stows the tool.

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use super::super::{Avatar, AvatarPose, Mode};
use super::act::{Act, Ask, Strike, Timing, next};
use super::dir::{Dir, Strokes};
use super::held::Held;
use super::outcome::Outcome;
use super::path::Path;
use super::stop::Hitstop;
use crate::combat::tune::SWING_COST;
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

/// Returns true when a body in `mode` stands on its feet and may use its hands.
fn standing(mode: Mode) -> bool {
    matches!(mode, Mode::Idle | Mode::Walk | Mode::Run | Mode::Land)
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
        dir,
    }
}

/// Returns the stamina a swing of `held` costs: a base and a share per kilogram of the tool.
pub fn cost(held: &Held) -> f32 {
    SWING_COST[0] + SWING_COST[1] * mass(&held.build.pieces())
}

/// Steps `strike` of `held` under `ask` by `dt` seconds and returns the share of a draw let go.
/// A new act takes the side the mouse asks; a new swing has landed nothing yet, and starts only
/// when `stamina` pays for it.
fn step(
    strike: &mut Strike,
    held: &Held,
    ask: &Ask,
    dt: f32,
    stamina: Option<&mut Stamina>,
) -> Option<f32> {
    if strike.act == Act::Ready {
        strike.dir = ask.dir;
    }
    let path = Path::of(held.style, strike.dir);
    let timing = Timing::of(held, &path)
        .felt(&strike.hurt)
        .braked(strike.result);
    let (mut act, loosed) = next(strike.act, ask, &timing, held.thrown(), dt);
    let begun = matches!(act, Act::Windup(_)) && !matches!(strike.act, Act::Windup(_));
    if begun && !stamina.is_none_or(|s| s.spend(cost(held))) {
        act = strike.act;
    } else if begun {
        strike.landed = false;
        strike.result = Outcome::Miss;
    }
    strike.act = act;
    loosed
}

/// Reads the mouse and the keys into the strike of the local robot. The strike stands still
/// during a hitstop it is in, and a tool slung over the back is stowed once the stow ends.
pub fn ask(
    (time, buttons, keys): (
        Res<Time>,
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
    ),
    (motion, mut strokes, stop): (Res<AccumulatedMouseMotion>, ResMut<Strokes>, Res<Hitstop>),
    (robot, pack, settings, mut stamina): (
        Robot,
        Option<Res<Pack>>,
        Res<Persistent<Settings>>,
        Option<ResMut<Stamina>>,
    ),
    mut bodies: Query<(&mut Strike, &mut Held, &AvatarPose)>,
    mut loose: MessageWriter<Loose>,
) {
    let now = time.elapsed_secs();
    strokes.push(now, motion.delta);
    let dir = strokes.dir(now);
    let Some(body) = robot.body() else { return };
    let Ok((mut strike, mut held, pose)) = bodies.get_mut(body) else {
        return;
    };
    let toggle = pack
        .as_deref()
        .is_some_and(|p| pressed(&keys) == Some(p.bar.held));
    if toggle {
        held.out = !held.out;
        strike.act = Act::Ready;
    }
    let has_gun = pack.as_deref().is_some_and(|p| p.held_gun().is_some());
    let free = held.out && standing(pose.mode) && !has_gun;
    let ask = asked((&buttons, &keys), settings.controls.keys.throw, free, dir);
    let dt = if stop.holds(body) {
        0.0
    } else {
        time.delta_secs()
    };
    let stowing = matches!(strike.act, Act::Stow(_));
    if let Some(share) = step(&mut strike, &held, &ask, dt, stamina.as_deref_mut()) {
        loose.write(Loose { body, share });
    }
    if stowing && !matches!(strike.act, Act::Stow(_)) {
        held.out = false;
    }
}
