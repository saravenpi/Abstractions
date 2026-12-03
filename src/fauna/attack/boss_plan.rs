//! The combos of the largest animal of a planet as it fights. On the machine that steers it, once its
//! wait is over, it picks a combo by where the robot is (`super::fight::combo`), then starts each
//! step in turn: one of its own attacks, or a move of its body, which it cuts short to go on with the
//! combo. A step that does not reach the robot yet waits for it while the animal closes in, then is
//! dropped. Between combos it stalks the robot close, circling; it never stands off. Its attacks
//! stop tracking the robot late in their wind-up and aim where the robot was going.

use bevy::prelude::*;

use super::boss::{BossCtx, Fighting, Scene};
use super::boss_foe::{pick_special, reaches};
use super::boss_mind::{BossMind, BossSpecial};
use super::fight::combo::{Band, Step, band, choose};
use super::fight::tune::{BEHIND, LEAD, ROLL, STALK, STEP_WAIT};
use super::fight::turns::committed;
use super::foe::shape;
use super::span::Drawn;
use super::timing::Attacking;
use crate::combat::{Phase, Swing};
use crate::fauna::beast::Beast;
use crate::fauna::mind::stand::Stand;
use crate::fauna::senses::Stance;
use crate::life::Species;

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
/// returns true; a robot behind a body with no attack behind it gets one of those in front.
fn plan(mind: &mut BossMind, beast: &Beast, species: &Species, scene: &Scene) -> bool {
    let (gap, facing) = shape(beast, scene.foe.1);
    let behind = facing.dot(gap.normalize_or_zero()) < BEHIND;
    let broken = beast.wits.broken;
    let can = |step: Step| match step {
        Step::Special(special) => special.can(species, broken),
        Step::Move(mv) => mv.can(species, broken),
    };
    let pick = |dist: f32, length: f32| pick_special(dist, length, |_| true);
    let Some(band) = band((gap.length(), species.body.length, behind), pick) else {
        return false;
    };
    let roll = (beast.motion.time * ROLL).fract();
    let chosen = |b: Band| choose((b, mind.phase), mind.plan.last, roll, &can);
    let found =
        chosen(band).or_else(|| (band == Band::Behind).then(|| chosen(Band::Near)).flatten());
    let Some(combo) = found else {
        return false;
    };
    mind.plan.start(combo);
    true
}

/// Returns true when the step `step` of `beast` of `species` reaches the robot of `scene` now.
fn ready(step: Step, (beast, species): (&Beast, &Species), scene: &Scene) -> bool {
    let (gap, facing) = shape(beast, scene.foe.1);
    let broken = beast.wits.broken;
    match step {
        Step::Special(special) => {
            special.can(species, broken) && reaches(special, gap.length(), species.body.length)
        }
        Step::Move(mv) => {
            let drawn = Drawn::of(beast, species);
            mv.can(species, broken) && mv.kind().fits(&drawn, (gap, facing))
        }
    }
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
    if !ready(step, (beast, species), scene) {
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
        let maker = (species.body.length, true);
        let attack = Attacking::of(mv, maker, (scene.gravity, grit));
        ctx.commands.entity(entity).insert(attack);
        mind.plan.advance();
    }
    if mind.plan.combo.is_none() && mind.active.is_none() {
        mind.special_cd = mind.cooldown() * grit;
    }
}

/// Goes on with the fight of the animal of `species` when it makes none of its own attacks: it cuts
/// its move short to go on with its combo, counts its wait down, and on the machine that steers it
/// starts its next step, or a new combo, when it is engaged and its wait is over.
pub(super) fn next(
    ctx: &mut BossCtx,
    (entity, beast, mind, attacking): Fighting,
    species: &Species,
    scene: &Scene,
) {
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
/// winds up, strikes or rests in place, committed late in a wind-up to where the robot of `scene` is
/// going, at its strike while a combo goes on, and stalking close and circling between two combos. It
/// always chases a robot that backs off.
pub(super) fn stand(
    (beast, length): (&mut Beast, f32),
    mind: &BossMind,
    attacking: Option<&Attacking>,
    scene: &Scene,
) {
    let running = mind.active == Some(BossSpecial::Charge) && mind.beat.striking(mind.timer);
    let planted =
        (mind.active.is_some() && !running) || attacking.is_some_and(|a| !a.kind.dashes());
    let late = match (mind.active, attacking) {
        (Some(_), _) => committed(mind.timer, mind.beat.wind),
        (None, Some(a)) => committed(a.t, a.wind),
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
        aim: (planted && late).then(|| beast.mood.stand.aim.unwrap_or(ahead)),
        hold: idle * STALK.0 * length,
        side: idle * way * STALK.1,
        chase: true,
        ..Stand::default()
    };
}
