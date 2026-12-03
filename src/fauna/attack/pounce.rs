//! The attacks of the animals. Those that fight a robot share its tokens (see `super::fight::turns`).
//! One that holds a turn lets its brain pick, hold or feint a move (see `super::fight::brain`), tracks
//! the robot until it commits, and lands a [`Blow`] when its striking part, as drawn, touches the
//! robot. The others circle and wait. Every phase goes out as a swing.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Dead;
use super::boss_mind::BossMind;
use super::brace::hold;
use super::fight::Rhythm;
use super::fight::brain::Brain;
use super::fight::brain::ground::under;
use super::fight::brain::open::{Start, open, roar};
use super::fight::brain::read::Watch;
use super::fight::seat::{Robot, seat, target};
use super::fight::turns::{Seat, share};
use super::foe::shape;
use super::land::advance;
use super::timing::Attacking;
use super::touch::framed;
use crate::audio::{Impact, Sound};
use crate::avatar::Avatar;
use crate::avatar::blow::Blow;
use crate::avatar::hurt::Hurtboxes;
use crate::combat::Ailing;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;
use crate::fauna::mind::stand::Stand;
use crate::fauna::sync::RemoteFauna;
use crate::fauna::tune::MAX_STEP;
use crate::life::{Life, Rung, Species};
use crate::player::Player;
use crate::space::Anchor;
use crate::world::Terrain;

/// The robots of the other players standing free on the planet.
type Remotes<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform), (With<Avatar>, Without<ChildOf>, Without<Player>)>;

/// What the attacks read and write.
#[derive(SystemParam)]
pub struct Fight<'w, 's> {
    /// Starts and ends the attacks.
    pub(super) commands: Commands<'w, 's>,
    /// Frame clock.
    pub(super) time: Res<'w, Time>,
    /// The planet the animals stand on.
    pub(super) terrain: Res<'w, Terrain>,
    /// Current render anchor.
    pub(super) anchor: Res<'w, Anchor>,
    /// The local robot.
    pub(super) robot: Query<'w, 's, &'static Transform, With<Player>>,
    /// The robots of the other players.
    pub(super) remotes: Remotes<'w, 's>,
    /// The animals another machine steers, in a session.
    pub(super) remote: Option<Res<'w, RemoteFauna>>,
    /// Blows on the local robot.
    pub(super) blows: MessageWriter<'w, Blow>,
    /// Sounds of the blows.
    pub(super) sounds: MessageWriter<'w, Impact>,
    /// The swings the attacks tell, the level of the fights and what the animals saw.
    pub(super) rhythm: Rhythm<'w>,
    /// The hurtboxes of the local robot.
    pub(super) hurt: Hurtboxes<'w, 's>,
    /// What the animals watch of the player.
    pub(super) watch: Watch<'w, 's>,
    /// The roar of an animal that grows enraged.
    pub(super) calls: MessageWriter<'w, Sound>,
}

/// A living animal, the attack it is making, its brain and whether it is a largest animal.
type Acting<'a> = (
    Entity,
    &'a mut Beast,
    Option<Mut<'a, Attacking>>,
    &'a mut Brain,
    bool,
);

/// Lets the brain of `beast` of `species` on a planet where life reached `rung` watch the robot at
/// `foe` in its frame over `dt` seconds, while it makes `going`: its rage runs on, and it roars as
/// it grows enraged.
fn heed(
    f: &mut Fight,
    (beast, brain): (&Beast, &mut Brain),
    (species, rung): (&Species, Rung),
    (foe, going, dt): (Vec3, Option<&Attacking>, f32),
) {
    brain.rage.on = f.rhythm.dial().rage;
    brain.rage.tick(dt);
    if brain.rage.wake(beast.wits.health.share()) {
        roar(&mut f.calls, &f.anchor, beast, (species, rung));
    }
    let (gap, facing) = shape(beast, foe);
    let winding = going.is_some_and(|a| a.t < a.wind + a.hold);
    let read = f.rhythm.read();
    brain.watch(facing.dot(gap.normalize_or_zero()), (&read, winding), dt);
}

/// Opens a move of `beast` of `species` with `brain`, the animal `entity`, at the robot at `foe` in
/// its frame under `gravity`, when its brain finds one.
fn begin(
    f: &mut Fight,
    (entity, beast, brain): (Entity, &Beast, &mut Brain),
    species: &Species,
    (foe, gravity): (Vec3, f32),
) {
    let start = Start {
        gravity,
        grit: f.rhythm.grit(),
        now: f.rhythm.now(),
        dial: f.rhythm.dial(),
        read: f.rhythm.read(),
    };
    let commands = &mut f.commands;
    under(beast, species, &f.terrain, |floor| {
        open(
            commands,
            (entity, beast, brain),
            species,
            (foe, floor),
            &start,
        );
    });
}

/// Lets `beast` of `species` recover, strike or wind up, or open a move when its `stand` holds a turn.
/// A largest animal opens no move here: its combos start them.
fn act(
    f: &mut Fight,
    (entity, beast, going, brain, boss): Acting,
    species: &Species,
    (stand, robot, gravity, dt): (Stand, Robot, f32, f32),
) {
    let (foe, local, _) = target(f, beast, robot);
    let hurt = framed(robot.2.filter(|_| local), |p| {
        beast.spot.local(f.anchor.to_frame(p))
    });
    let length = species.body.length;
    match going {
        Some(a) if a.over() => {
            f.commands.entity(entity).remove::<Attacking>();
            hold(beast, None, (length, Vec3::ZERO));
        }
        Some(mut a) => {
            let out = (&mut f.blows, &mut f.sounds, &mut f.rhythm);
            let at = ((&foe, hurt.as_ref().map(|h| &h[..])), local, dt, gravity);
            advance((entity, &mut *beast, &mut *a), species, at, out);
            hold(beast, Some(&*a), (length, foe.local));
        }
        None => {
            hold(beast, None, (length, foe.local));
            if stand.turn && !boss {
                begin(f, (entity, &*beast, brain), species, (foe.local, gravity));
            }
        }
    }
}

/// Filter of the animals that can act: not dead and not held still.
type Alive = (Without<Dead>, Without<Frozen>);

/// A living animal, the attack it is making, its mind when it is a boss, its ailments and its
/// brain.
type Fighter = (
    Entity,
    &'static mut Beast,
    Option<&'static mut Attacking>,
    Option<&'static BossMind>,
    Option<&'static Ailing>,
    Option<&'static mut Brain>,
);

/// Fills `seats` with the seat of every animal of `life` that fights a robot, at the level the
/// rhythm of `f` reads.
fn sit(
    f: &Fight,
    beasts: &Query<Fighter, Alive>,
    seats: &mut Vec<Seat>,
    (species, robot): (&[Species], Robot),
) {
    let dial = f.rhythm.dial();
    seats.clear();
    for (entity, beast, going, mind, ail, brain) in beasts {
        if let Some(sp) = species.get(usize::from(beast.index)) {
            let held = ail.is_some_and(Ailing::held);
            let me = (entity, beast, going, (mind, held, brain));
            seats.push(seat(f, me, sp, (robot, &dial)));
        }
    }
}

/// Moves the animal of `seat` of `life` on a frame against `robot`: one that is not a largest animal
/// takes the stand it was shared and lets its brain watch, then it acts. It gets a brain the first
/// time.
fn one(
    f: &mut Fight,
    beasts: &mut Query<Fighter, Alive>,
    seat: &Seat,
    (life, robot): (&Life, Robot),
    at: (f32, f32),
) {
    let Ok((entity, mut beast, going, mind, _, brain)) = beasts.get_mut(seat.entity) else {
        return;
    };
    let Some(sp) = life.species.get(usize::from(beast.index)) else {
        return;
    };
    let (missing, mut fresh) = (brain.is_none(), Brain::default());
    let brain = brain.map_or(&mut fresh, Mut::into_inner);
    if mind.is_none() {
        beast.mood.stand = seat.stand;
        let (foe, _, _) = target(f, &beast, robot);
        heed(
            f,
            (&*beast, &mut *brain),
            (sp, life.rung),
            (foe.local, going.as_deref(), at.1),
        );
    }
    let acting = (entity, &mut *beast, going, brain, mind.is_some());
    act(f, acting, sp, (seat.stand, robot, at.0, at.1));
    if missing {
        f.commands.entity(entity).insert(fresh);
    }
}

/// Shares the turns among the animals that fight a robot, every wait stretched by the grit of the
/// "Combat" setting, then lets every one wind up, strike and recover. An animal a hitstop holds
/// waits with it, as its walk does; a stunned or sleeping one takes no turn; a largest animal takes
/// no turns and opens no move here: its combos start them (see `super::boss`).
pub fn attack(mut f: Fight, mut beasts: Query<Fighter, Alive>, mut seats: Local<Vec<Seat>>) {
    let globe = f.terrain.globe().clone();
    let (Some(life), Some(me)) = (globe.life(), f.robot.single().ok().copied()) else {
        return;
    };
    let (gravity, dt) = (globe.gravity() as f32, f.time.delta_secs().min(MAX_STEP));
    let (here, boxes) = (f.anchor.to_frame(me.translation), f.hurt.local());
    let seen = f.watch.look();
    f.rhythm.note(seen, dt);
    let robot = (&me, here, boxes.as_ref());
    sit(&f, &beasts, &mut seats, (&life.species, robot));
    let pace = dt / f.rhythm.grit().max(f32::EPSILON);
    share(&mut seats, &f.rhythm.dial(), pace);
    for seat in seats.iter() {
        one(&mut f, &mut beasts, seat, (life, robot), (gravity, dt));
    }
}
