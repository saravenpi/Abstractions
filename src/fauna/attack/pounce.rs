//! The attacks of the animals. The animals that fight a robot share turns to attack it (see
//! `super::fight::turns`): one that holds a turn picks one of the moves its body and its distance
//! allow, not always the same, winds up where the robot can see it, stops tracking the robot late in
//! the wind-up, and lands a [`Blow`] when the part that strikes, as it is drawn, touches the robot as
//! the blow arrives. The others circle and wait. Every phase goes out as a swing.

use bevy::ecs::system::SystemParam;
use bevy::math::{DVec3, Vec3Swizzles};
use bevy::prelude::*;

use super::Dead;
use super::boss_mind::BossMind;
use super::brace::hold;
use super::fight::Rhythm;
use super::fight::moves::Move;
use super::fight::tune::ROLL;
use super::fight::turns::{Seat, committed, share};
use super::foe::{Foe, foe_of, shape};
use super::land::advance;
use super::span::Drawn;
use super::timing::Attacking;
use super::touch::{Rod, framed};
use super::tune::RUN_SLACK;
use crate::audio::Impact;
use crate::avatar::Avatar;
use crate::avatar::blow::Blow;
use crate::avatar::hurt::Hurtboxes;
use crate::avatar::hurt::plates::PLATES;
use crate::combat::Ailing;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;
use crate::fauna::mind::stand::Stand;
use crate::fauna::senses::Stance;
use crate::fauna::senses::tune::ALARM;
use crate::fauna::sync::RemoteFauna;
use crate::fauna::tune::MAX_STEP;
use crate::life::Species;
use crate::player::Player;
use crate::space::Anchor;
use crate::world::Terrain;

/// The robots of the other players standing free on the planet.
type Remotes<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform), (With<Avatar>, Without<ChildOf>, Without<Player>)>;

/// What the attacks read and write.
#[derive(SystemParam)]
pub struct Fight<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    terrain: Res<'w, Terrain>,
    anchor: Res<'w, Anchor>,
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    remotes: Remotes<'w, 's>,
    remote: Option<Res<'w, RemoteFauna>>,
    blows: MessageWriter<'w, Blow>,
    sounds: MessageWriter<'w, Impact>,
    rhythm: Rhythm<'w>,
    hurt: Hurtboxes<'w, 's>,
}

/// The robot an animal goes for: as the animal sees it, true when it is the local robot, and the
/// puppet of another player or nothing for the local robot.
type Target = (Foe, bool, Option<Entity>);

/// The local robot, its place in the frame of the anchor and its hurtboxes there.
type Robot<'a> = (&'a Transform, DVec3, Option<&'a [Rod; PLATES]>);

/// Returns true when `beast` fights the robot `foe`: it attacks or stands its ground, and is aware of
/// the robot where it stands.
fn fights(beast: &Beast, foe: &Foe) -> bool {
    let stance = matches!(beast.wits.stance, Stance::Attack | Stance::Threaten);
    let aware = beast
        .wits
        .focus
        .is_some_and(|f| f.aware >= ALARM && f.at.distance(foe.local) < 3.0);
    stance && aware
}

/// Starts one of the moves `beast` of `species` can make at `foe` under `gravity`, its wind-up
/// stretched by `grit`: among those its body has and its distance fits, the one its clock rolls. A
/// charge or a trample runs long enough to cover the distance at its top speed, [`RUN_SLACK`] times
/// over, so one opened from far off reaches the robot instead of stopping short.
fn open(
    commands: &mut Commands,
    (entity, beast): (Entity, &Beast),
    species: &Species,
    (foe, gravity, grit): (&Foe, f32, f32),
) {
    let (shape, drawn) = (shape(beast, foe.local), Drawn::of(beast, species));
    let broken = beast.wits.broken;
    let fits = |m: &Move| m.can(species, broken) && m.kind().fits(&drawn, shape);
    let count = Move::CODES.into_iter().filter(fits).count();
    let roll = (beast.motion.time * ROLL + beast.motion.beat.seed).fract();
    let pick = ((roll * count as f32) as usize).min(count.saturating_sub(1));
    if let Some(mv) = Move::CODES.into_iter().filter(fits).nth(pick) {
        let maker = (species.body.length, species.boss);
        let mut begun = Attacking::of(mv, maker, (gravity, grit));
        if mv.kind().dashes() {
            let run = RUN_SLACK * shape.0.length() / species.history.speed.max(0.1);
            begun.active = begun.active.max(run);
        }
        commands.entity(entity).insert(begun);
    }
}

/// Returns the robot an attacking `beast` goes for: the one nearest what it watches.
fn target(f: &Fight, beast: &Beast, (robot, here, _): Robot) -> Target {
    let aim = beast.wits.focus.map_or_else(
        || beast.spot.planet(beast.motion.root.at),
        |focus| beast.spot.planet(focus.at),
    );
    let others = f
        .remotes
        .iter()
        .map(|(e, t)| (t, f.anchor.to_frame(t.translation), Some(e)));
    let (picked, pos, key) = others
        .chain(std::iter::once((robot, here, None)))
        .min_by(|a, b| {
            a.1.distance_squared(aim)
                .total_cmp(&b.1.distance_squared(aim))
        })
        .unwrap_or((robot, here, None));
    (foe_of(&f.anchor, beast, (picked, pos)), key.is_none(), key)
}

/// Returns the seat of the animal `entity` of `species` in the sharing of the turns: whether it sits
/// out, as a largest animal and a stunned or sleeping one do, and the attack it makes.
fn seat(
    f: &Fight,
    (entity, beast, going, out): (Entity, &Beast, Option<&Attacking>, bool),
    species: &Species,
    robot: Robot,
) -> Seat {
    let (foe, _, key) = target(f, beast, robot);
    let steers = !f
        .remote
        .as_deref()
        .is_some_and(|r| r.contains(beast.lead.key()));
    Seat {
        entity,
        foe: key,
        dist: (foe.local - beast.motion.root.at).xz().length(),
        length: species.body.length,
        engaged: steers && !out && fights(beast, &foe),
        elsewhere: !steers && !out && going.is_some(),
        attack: going.map(|a| (a.kind.dashes(), committed(a.t, a.wind))),
        at: foe.local,
        seed: beast.motion.beat.seed,
        stand: beast.mood.stand,
    }
}

/// A living animal, the attack it is making and whether it is a largest animal.
type Acting<'a> = (Entity, &'a mut Beast, Option<Mut<'a, Attacking>>, bool);

/// Gives `beast` of `species` the `stand` it was shared, then lets it recover, strike or wind up, or
/// open a move when it holds a turn. A largest animal keeps the stand its combos give it.
fn act(
    f: &mut Fight,
    (entity, beast, going, boss): Acting,
    species: &Species,
    (stand, robot, gravity, dt): (Stand, Robot, f32, f32),
) {
    if !boss {
        beast.mood.stand = stand;
    }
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
                let grit = f.rhythm.grit();
                open(
                    &mut f.commands,
                    (entity, &*beast),
                    species,
                    (&foe, gravity, grit),
                );
            }
        }
    }
}

/// Filter of the animals that can act: not dead and not held still.
type Alive = (Without<Dead>, Without<Frozen>);

/// A living animal, the attack it is making, its mind when it is a boss and its ailments.
type Fighter = (
    Entity,
    &'static mut Beast,
    Option<&'static mut Attacking>,
    Option<&'static BossMind>,
    Option<&'static Ailing>,
);

/// Shares the turns among the animals that fight a robot, every wait stretched by the grit of the
/// "Combat" setting, then lets every one wind up, strike and recover. An animal a hitstop holds
/// waits with it, as its walk does; a stunned or sleeping one takes no turn; a largest animal takes
/// no turns and opens no move here: its combos start them (see `super::boss`).
pub fn attack(mut f: Fight, mut beasts: Query<Fighter, Alive>, mut seats: Local<Vec<Seat>>) {
    let globe = f.terrain.globe().clone();
    let (Some(life), Some(robot)) = (globe.life(), f.robot.single().ok().copied()) else {
        return;
    };
    let (gravity, dt) = (globe.gravity() as f32, f.time.delta_secs().min(MAX_STEP));
    let (here, boxes) = (f.anchor.to_frame(robot.translation), f.hurt.local());
    seats.clear();
    for (entity, beast, going, mind, ail) in &beasts {
        if let Some(sp) = life.species.get(usize::from(beast.index)) {
            let out = mind.is_some() || ail.is_some_and(Ailing::held);
            let seen = (entity, beast, going, out);
            seats.push(seat(&f, seen, sp, (&robot, here, boxes.as_ref())));
        }
    }
    share(&mut seats, dt / f.rhythm.grit().max(f32::EPSILON));
    for s in seats.iter() {
        let Ok((entity, mut beast, going, mind, _)) = beasts.get_mut(s.entity) else {
            continue;
        };
        let Some(sp) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let acting = (entity, &mut *beast, going, mind.is_some());
        let at = (&robot, here, boxes.as_ref());
        act(&mut f, acting, sp, (s.stand, at, gravity, dt));
    }
}
