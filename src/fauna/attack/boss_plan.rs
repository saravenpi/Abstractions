//! The combos of the largest animal of a planet as it fights. On the machine that steers it, once its
//! wait is over, it picks a combo by where the robot is (`super::fight::combo`), then starts each
//! step in turn: one of its own attacks, or a move of its body, which it cuts short to go on with the
//! combo. A step that does not reach the robot yet waits for it while the animal closes in, then is
//! dropped. A run starts only along clear ground. Between combos it stalks the robot close,
//! circling; it never stands off. Its attacks track the robot through their wind-up, commit by the
//! level of the "Combat" setting and aim where the robot was going. A move of its body may hold at its
//! peak or feint as the brain draws it, and an enraged animal makes the combos of its wounded phase.

use bevy::prelude::*;

use super::boss::{BossCtx, Fighting, Scene};
use super::boss_foe::{pick_special, reaches};
use super::boss_mind::{BossMind, BossSpecial};
use super::fight::brain::ground::under;
use super::fight::brain::tune::{DODGY, EARLY_TWICE, TIRED_SLOW};
use super::fight::brain::vary::{odds, vary};
use super::fight::brain::{Class, class, committed, late, special};
use super::fight::combo::{Band, Step, band, choose};
use super::fight::moves::Move;
use super::fight::plan::Plan;
use super::fight::tune::{BEHIND, LEAD, ROLL, STALK, STEP_WAIT};
use super::foe::shape;
use super::span::Drawn;
use super::timing::Attacking;
use crate::combat::{Phase, Swing};
use crate::fauna::beast::Beast;
use crate::fauna::mind::stand::Stand;
use crate::fauna::senses::Stance;
use crate::life::Species;
use crate::world::Terrain;

/// Returns the swing of the attack `special` of the animal `entity` when it entered a phase it has not
/// told yet, and marks it told: the stomp and the charge are heavy, and no special can be parried,
/// since a wave, a run or a glob has no blade to turn aside.
pub(super) fn said(entity: Entity, mind: &mut BossMind, special: BossSpecial) -> Option<Swing> {
    let (t, beat) = (mind.timer, mind.beat);
    let phase = match t {
        t if t < beat.wind => Phase::Windup,
        t if beat.striking(t) => Phase::Active,
        _ => Phase::Recover,
    };
    (mind.said != Some(phase)).then(|| {
        mind.said = Some(phase);
        let step = Step::Special(special);
        Swing {
            by: entity,
            move_id: step.code(),
            phase,
            heavy: step.big(),
            parryable: false,
        }
    })
}

/// Cuts the move `attack` of the animal `entity` short once its blow is done, when this machine steers
/// it and its combo goes on: the next step then follows after its own beat, stretched by `grit`.
fn cut(
    ctx: &mut BossCtx,
    (entity, mind): (Entity, &mut BossMind),
    attack: &Attacking,
    owned: bool,
) {
    let done = attack.left == 0 && attack.phase() == Phase::Recover;
    let Some((_, wait)) = mind.plan.next().filter(|_| owned && done) else {
        return;
    };
    ctx.commands.entity(entity).remove::<Attacking>();
    mind.special_cd = wait * ctx.rhythm.grit();
}

/// Starts the combo `beast` of `species` makes on the robot of `scene`, by where the robot is, and
/// returns true; a robot behind a body with no attack behind it gets one of those in front. An
/// enraged animal makes the combos of its wounded phase.
fn plan(mind: &mut BossMind, beast: &Beast, species: &Species, scene: &Scene) -> bool {
    let (gap, facing) = shape(beast, scene.foe.1);
    let behind = facing.dot(gap.normalize_or_zero()) < BEHIND;
    let broken = beast.wits.broken;
    let can = |step: Step| step.can(species, broken);
    let pick = |dist: f32, length: f32| pick_special(dist, length, |_| true);
    let Some(band) = band((gap.length(), species.body.length, behind), pick) else {
        return false;
    };
    let roll = (beast.motion.time * ROLL).fract();
    let phase = if mind.plan.rage.angry() {
        2
    } else {
        mind.phase
    };
    let chosen = |b: Band| choose((b, phase), mind.plan.last, roll, can);
    let found =
        chosen(band).or_else(|| (band == Band::Behind).then(|| chosen(Band::Near)).flatten());
    let Some(combo) = found else {
        return false;
    };
    mind.plan.start(combo);
    true
}

/// Returns true when the step `step` of `beast` of `species` reaches the robot of `scene` now on the
/// ground of `terrain`: a run only along ground it stands on and past no solid thing.
fn ready(
    step: Step,
    (beast, species): (&Beast, &Species),
    scene: &Scene,
    terrain: &Terrain,
) -> bool {
    let (gap, facing) = shape(beast, scene.foe.1);
    let broken = beast.wits.broken;
    let runs = match step {
        Step::Special(special) => special == BossSpecial::Charge,
        Step::Move(mv) => class(mv) == Class::Run,
    };
    let line = (beast.motion.root.at, scene.foe.1);
    let clear = || {
        under(beast, species, terrain, |floor| {
            floor.clear(line, &beast.wits.mind.solid)
        })
    };
    let reach = match step {
        Step::Special(special) => reaches(special, gap.length(), species.body.length),
        Step::Move(mv) => mv.kind().fits(&Drawn::of(beast, species), (gap, facing)),
    };
    step.can(species, broken) && reach && (!runs || clear())
}

/// Returns `mv` begun by the largest animal `beast` with `plan` in `world`, at universe second `now`,
/// after `dodged` recent dodges: held or a feint as the brain draws it, slower while tired.
fn varied(
    mv: Move,
    (beast, plan): (&Beast, &mut Plan),
    length: f32,
    world: (f32, f32),
    (now, dodged): (f64, usize),
) -> Attacking {
    let maker = (length, true);
    let slow = if plan.rage.tired() { TIRED_SLOW } else { 1.0 };
    let world = (world.0, world.1 * slow);
    let wind = Attacking::of(mv, maker, world).wind;
    let early = if dodged >= DODGY { EARLY_TWICE } else { 0 };
    let chance = odds(&plan.dial, (early, plan.rage.angry()), plan.held);
    let (hold, feint) = vary(beast.lead.key(), now, (chance, plan.dial.feint), wind);
    plan.held = hold > 0.0;
    let mut attack = Attacking::varied(mv, maker, world, (hold, feint));
    attack.recover *= slow;
    attack
}

/// Starts the step `step` of the combo of the animal `entity` when it reaches the robot, aimed ahead
/// of the robot along the way it moves; waits for it while it does not, and drops it after
/// [`STEP_WAIT`]. After the last step of a combo comes the rest between two combos.
fn start(
    ctx: &mut BossCtx,
    (entity, beast, mind): (Entity, &Beast, &mut BossMind),
    step: Step,
    species: &Species,
    scene: &Scene,
) {
    let grit = ctx.rhythm.grit();
    if !ready(step, (beast, species), scene, &ctx.terrain) {
        mind.plan.wait += scene.dt;
        if mind.plan.wait > STEP_WAIT {
            mind.plan.advance();
        }
    } else if let Step::Special(special) = step {
        let aim = scene.foe.1 + mind.plan.drift * LEAD - beast.motion.root.at;
        let beat = special.beat(species, scene.gravity).paced(grit);
        mind.begin(special, aim.with_y(0.0).normalize_or(Vec3::NEG_Z), beat);
        mind.foe = scene.foe.0;
        mind.plan.advance();
    } else if let Step::Move(mv) = step {
        let seen = (ctx.rhythm.now(), ctx.rhythm.read().dodged());
        let made = (beast, &mut mind.plan);
        let attack = varied(mv, made, species.body.length, (scene.gravity, grit), seen);
        ctx.commands.entity(entity).insert(attack);
        mind.plan.advance();
    }
    if mind.plan.combo.is_none() && mind.active.is_none() {
        mind.special_cd = mind.cooldown() * grit;
    }
}

/// Goes on with the fight of the animal of `species` when it makes none of its own attacks: it cuts
/// its move short to go on with its combo, counts its wait down, reads the level of the "Combat"
/// setting, and on the machine that steers it starts its next step, or a new combo, when it is
/// engaged and its wait is over.
pub(super) fn next(
    ctx: &mut BossCtx,
    (entity, beast, mind, attacking): Fighting,
    species: &Species,
    scene: &Scene,
) {
    let dial = ctx.rhythm.dial();
    (mind.plan.dial, mind.plan.rage.on) = (dial, dial.rage);
    if let Some(attack) = attacking {
        cut(ctx, (entity, mind), attack, scene.owned);
        return;
    }
    mind.special_cd = (mind.special_cd - scene.dt).max(0.0);
    let engaged = matches!(beast.wits.stance, Stance::Attack | Stance::Threaten);
    if !scene.owned || !engaged {
        mind.plan.end();
        return;
    }
    if mind.special_cd > 0.0 || (mind.plan.combo.is_none() && !plan(mind, beast, species, scene)) {
        return;
    }
    if let Some((step, _)) = mind.plan.next() {
        start(ctx, (entity, &*beast, mind), step, species, scene);
    }
}

/// Sets the stand of `beast`, `length` metres long, for the fight its `mind` is in: planted while it
/// winds up, strikes or rests in place, committed in a wind-up, by the level of the "Combat" setting,
/// to where the robot of `scene` is going, at its strike while a combo goes on, and stalking close
/// and circling between two combos. It always chases a robot that backs off. Its rage runs on.
pub(super) fn stand(
    (beast, length): (&mut Beast, f32),
    mind: &mut BossMind,
    attacking: Option<&Attacking>,
    scene: &Scene,
) {
    mind.plan.rage.tick(scene.dt);
    let running = mind.active == Some(BossSpecial::Charge) && mind.beat.striking(mind.timer);
    let planted =
        (mind.active.is_some() && !running) || attacking.is_some_and(|a| !a.kind.dashes());
    let dial = &mind.plan.dial;
    let fixed = match (mind.active, attacking) {
        (Some(s), _) => late(special(s), (mind.timer, mind.beat.wind), dial),
        (None, Some(a)) => committed(a, dial),
        (None, None) => false,
    };
    let ahead = scene.foe.1 + mind.plan.drift * LEAD;
    let busy = mind.active.is_some() || attacking.is_some() || mind.plan.combo.is_some();
    let way = if beast.motion.beat.seed > 0.5 {
        1.0
    } else {
        -1.0
    };
    let idle = f32::from(u8::from(!busy));
    beast.mood.stand = Stand {
        turn: true,
        still: planted,
        aim: (planted && fixed).then(|| beast.mood.stand.aim.unwrap_or(ahead)),
        hold: idle * STALK.0 * length,
        side: idle * way * STALK.1,
        chase: true,
        ..Stand::default()
    };
}
