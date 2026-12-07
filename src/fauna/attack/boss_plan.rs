//! The combos of the largest animal of a planet as it fights. On the machine that steers it, once its
//! wait is over, it starts a combo as long as its fury asks (`super::fight::combo`), then picks each
//! step when its turn comes: among its own attacks and the moves of its body, those that reach the
//! robot now, in the zone around the body the robot is in and on ground with room for them, scored
//! by what each covers and what the player does (`super::fight::brain::score`). It cuts a move short
//! to go on with the combo. While no step reaches the robot it moves its body to bring one to bear
//! (`super::boss_stand`), and drops the step after [`STEP_WAIT`]. Its attacks track the robot
//! through their wind-up, commit by the level of the "Combat" setting and aim where the robot was
//! going. A move of its body may hold at its peak or feint as the brain draws it.

use bevy::prelude::*;

use super::boss::{BossCtx, Fighting, Scene};
use super::boss_foe::reaches;
use super::boss_mind::{BossMind, BossSpecial};
use super::boss_stand::zone_of;
use super::fight::brain::ground::felt;
use super::fight::brain::score::{Memory, choose};
use super::fight::brain::tune::{DODGY, EARLY_TWICE, TIRED_SLOW};
use super::fight::brain::vary::{breath, odds, vary};
use super::fight::brain::zone::Zone;
use super::fight::combo::{Step, chain, fury};
use super::fight::moves::Move;
use super::fight::plan::Plan;
use super::fight::tune::{LEAD, ROLL, STEP_WAIT};
use super::foe::shape;
use super::span::Drawn;
use super::timing::Attacking;
use crate::combat::{Phase, Swing};
use crate::fauna::beast::Beast;
use crate::fauna::shelter::strikes;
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
    let Some(wait) = mind.plan.next().filter(|_| owned && done) else {
        return;
    };
    ctx.commands.entity(entity).remove::<Attacking>();
    mind.special_cd = wait * ctx.rhythm.grit();
}

/// Returns true when `step` of `beast` of `species` reaches the robot of `scene`, which stands in
/// `zone` around the body, now on the ground of `terrain`, which has room for it: its shape strikes
/// that zone, a special reaches that far, a move fits where the robot is, and a run has its run.
fn ready(
    step: Step,
    (beast, species): (&Beast, &Species),
    (scene, zone): (&Scene, Zone),
    terrain: &Terrain,
) -> bool {
    if !step.shape().covers(zone) || !step.can(species, beast.wits.broken) {
        return false;
    }
    let (gap, facing) = shape(beast, scene.foe.1);
    let (drawn, g) = (Drawn::of(beast, species), scene.gravity);
    let (reach, body) = match step {
        Step::Special(s) => {
            let runs = (s == BossSpecial::Charge).then_some(Move::Charge);
            (reaches(s, gap.length(), species.body.length), runs)
        }
        Step::Move(mv) => (mv.fits(&drawn, (gap, facing), g), Some(mv)),
    };
    let at = (beast.motion.root.at, gap);
    let room = |mv: Move| felt(beast, terrain, |ground| mv.room(ground, &drawn, at, g));
    reach && body.is_none_or(room)
}

/// Returns `mv` begun by the largest animal `beast` with `plan` in `world`, at universe second `now`,
/// after `dodged` recent dodges: held or a feint as the brain draws it, else a short breath at its
/// peak, slower while tired.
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
    let key = beast.lead.key();
    let (delay, feint) = vary(key, now, (chance, plan.dial.feint), wind);
    plan.held = delay > 0.0;
    let hold = if plan.held {
        delay
    } else {
        breath(key, now, wind)
    };
    let mut attack = Attacking::varied(mv, maker, world, (hold, feint));
    attack.recover *= slow;
    attack
}

/// Starts `step` of the combo of the animal `entity`, aimed ahead of the robot along the way it moves,
/// and goes on in its combo.
fn launch(
    ctx: &mut BossCtx,
    (entity, beast, mind): (Entity, &Beast, &mut BossMind),
    step: Step,
    species: &Species,
    scene: &Scene,
) {
    let grit = ctx.rhythm.grit();
    match step {
        Step::Special(special) => {
            let aim = scene.foe.1 + mind.plan.drift * LEAD - beast.motion.root.at;
            let beat = special.beat(species, scene.gravity).paced(grit);
            mind.begin(special, aim.with_y(0.0).normalize_or(Vec3::NEG_Z), beat);
            mind.foe = scene.foe.0;
        }
        Step::Move(mv) => {
            let seen = (ctx.rhythm.now(), ctx.rhythm.read().dodged());
            let made = (beast, &mut mind.plan);
            let attack = varied(mv, made, species.body.length, (scene.gravity, grit), seen);
            ctx.commands.entity(entity).insert(attack);
        }
    }
    mind.plan.used(step);
    mind.plan.advance();
}

/// Picks and starts the next step of the combo of the animal `entity`: the one the score falls on
/// among those that reach the robot now. With none it is stuck: it waits while its body moves, and
/// drops the step after [`STEP_WAIT`], starting another combo at once. After the last step comes the
/// rest between two combos.
fn start(
    ctx: &mut BossCtx,
    (entity, beast, mind): (Entity, &Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let zone = mind.plan.zone;
    let memory = Memory::of(mind.plan.recent, &ctx.rhythm.read());
    let roll = (beast.motion.time * ROLL).fract();
    let picked = {
        let terrain = &*ctx.terrain;
        let near = Step::all().filter(|s| ready(*s, (beast, species), (scene, zone), terrain));
        choose(near, zone, &memory, roll)
    };
    mind.plan.stuck = picked.is_none();
    let Some(step) = picked else {
        mind.plan.wait += scene.dt;
        if mind.plan.wait > STEP_WAIT {
            mind.plan.advance();
        }
        return;
    };
    launch(ctx, (entity, beast, mind), step, species, scene);
    if !mind.plan.going() && mind.active.is_none() {
        mind.special_cd = mind.cooldown() * ctx.rhythm.grit();
    }
}

/// Goes on with the fight of the animal of `species` when it makes none of its own attacks: it reads
/// where the robot is around its body, cuts its move short to go on with its combo, counts its wait
/// down, reads the level of the "Combat" setting, and on the machine that steers it starts its next
/// step, or a new combo as long as its fury asks, when it is engaged and its wait is over.
pub(super) fn next(
    ctx: &mut BossCtx,
    (entity, beast, mind, attacking): Fighting,
    species: &Species,
    scene: &Scene,
) {
    let dial = ctx.rhythm.dial();
    (mind.plan.dial, mind.plan.rage.on) = (dial, dial.rage);
    mind.plan.zone = zone_of(beast, species, scene.foe.1);
    if let Some(attack) = attacking {
        cut(ctx, (entity, mind), attack, scene.owned);
        return;
    }
    mind.special_cd = (mind.special_cd - scene.dt).max(0.0);
    if !scene.owned || !strikes(beast.wits.stance, scene.sheltered) {
        mind.plan.end();
        mind.plan.stuck = false;
        return;
    }
    if mind.special_cd > 0.0 {
        return;
    }
    if !mind.plan.going() {
        let roll = (beast.motion.time * ROLL + beast.motion.beat.seed).fract();
        let (steps, gap) = chain(fury(mind.phase, mind.plan.rage.angry()), roll);
        mind.plan.start(steps, gap);
    }
    start(ctx, (entity, &*beast, mind), species, scene);
}
