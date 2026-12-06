//! Where the largest animal of a planet keeps its body in a fight. It plants its feet while it winds
//! up, strikes or rests in place, and commits in a wind-up, by the level of the "Combat" setting, to
//! where the robot is going. Between two combos it stalks the robot close, circling. While none of its
//! steps reaches the robot it moves to bring one to bear: from a robot under its belly or on its back
//! it backs off and steps aside until the robot is in front of it, and round a robot on its flank or
//! behind it, turning as its heading allows, so a flank is a real opening but never a safe place. It
//! always chases a robot that backs off.

use bevy::math::Vec3;

use super::boss::Scene;
use super::boss_mind::{BossMind, BossSpecial};
use super::fight::brain::zone::{Zone, zone};
use super::fight::brain::{committed, late, special};
use super::fight::plan::Plan;
use super::fight::tune::{LEAD, PIVOT, STALK, UNDER_BACK};
use super::foe::shape;
use super::span::Drawn;
use super::timing::Attacking;
use crate::fauna::beast::Beast;
use crate::fauna::mind::stand::Stand;
use crate::life::Species;
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// Returns the zone around the body of `beast` of `species` the robot whose middle is at `foe` in its
/// frame stands in, by the height of its soles, half its length and its radius under its middle.
pub(super) fn zone_of(beast: &Beast, species: &Species, foe: Vec3) -> Zone {
    let soles = foe.y - 0.5 * BODY_LENGTH - BODY_RADIUS;
    let rise = soles - beast.motion.root.at.y;
    zone(&Drawn::of(beast, species), shape(beast, foe), rise)
}

/// Returns the metres past its strike the animal of `plan`, `length` metres long, keeps from the
/// robot and the share of its top speed it circles at, `way` round, `busy` in a combo: it backs off
/// and steps aside from a robot under it or on its back, steps round one on its flank or behind it,
/// and closes on one in front, while none of its steps reaches the robot; otherwise it keeps close
/// in a combo and stalks between two.
pub(super) fn shift(plan: &Plan, (busy, way): (bool, f32), length: f32) -> (f32, f32) {
    match (plan.stuck, plan.zone) {
        (true, Zone::Under | Zone::Back) => (UNDER_BACK.0 * length, way * UNDER_BACK.1),
        (true, Zone::Side | Zone::Behind) => (STALK.0 * length, way * PIVOT),
        (true, Zone::Front) => (0.0, 0.0),
        (false, _) if busy => (0.0, 0.0),
        (false, _) => (STALK.0 * length, way * STALK.1),
    }
}

/// Sets the stand of `beast`, `length` metres long, for the fight its `mind` is in, against the
/// robot of `scene`: planted while it winds up, strikes or rests in place, committed late in a
/// wind-up to where the robot is going, and elsewhere where [`shift`] keeps it. Its rage runs on.
pub(super) fn stand(
    (beast, length): (&mut Beast, f32),
    mind: &mut BossMind,
    attacking: Option<&Attacking>,
    scene: &Scene,
) {
    mind.plan.rage.tick(scene.dt);
    let running = mind.active == Some(BossSpecial::Charge) && mind.beat.striking(mind.timer);
    let planted = (mind.active.is_some() && !running) || attacking.is_some_and(|a| !a.mv.dashes());
    let dial = &mind.plan.dial;
    let fixed = match (mind.active, attacking) {
        (Some(s), _) => late(special(s), (mind.timer, mind.beat.wind), dial),
        (None, Some(a)) => committed(a, dial),
        (None, None) => false,
    };
    let ahead = scene.foe.1 + mind.plan.drift * LEAD;
    let busy = mind.active.is_some() || attacking.is_some() || mind.plan.going();
    let way = if beast.motion.beat.seed > 0.5 {
        1.0
    } else {
        -1.0
    };
    let (hold, side) = shift(&mind.plan, (busy, way), length);
    beast.mood.stand = Stand {
        turn: true,
        still: planted,
        aim: (planted && fixed).then(|| beast.mood.stand.aim.unwrap_or(ahead)),
        hold,
        side,
        chase: true,
        ..Stand::default()
    };
}
