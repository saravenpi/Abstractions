//! Paying for a strike with stamina: a swing pays as it winds up, a blow held into a heavy one pays
//! more as it turns heavy, and a raised guard slows the stamina coming back.

use super::act::{Act, Strike};
use super::held::Held;
use super::moves::tune::HEAVY_COST;
use crate::combat::tune::SWING_COST;
use crate::condition::Stamina;
use crate::craft::build::mass;

/// Returns the stamina a swing of `held` costs: a base and a share per kilogram of the tool.
pub fn cost(held: &Held) -> f32 {
    SWING_COST[0] + SWING_COST[1] * mass(&held.build.pieces())
}

/// Charges `stamina` for what `strike` of `held` began since `was`: a new wind-up its cost, a blow
/// turned heavy [`HEAVY_COST`] of it more. A wind-up the stamina cannot pay is undone, and a blow it
/// cannot make heavy stays light. With no stamina kept every act is free.
pub fn pay(stamina: Option<&mut Stamina>, held: &Held, (was, strike): (&Strike, &mut Strike)) {
    let Some(stamina) = stamina else { return };
    stamina.guarding = matches!(strike.act, Act::Guard(_));
    let begun = matches!(strike.act, Act::Windup(_)) && !matches!(was.act, Act::Windup(_));
    if begun && !stamina.spend(cost(held)) {
        *strike = *was;
        return;
    }
    let heavier = strike.chain.heavy && !was.chain.heavy;
    if heavier && !stamina.spend(HEAVY_COST * cost(held)) {
        strike.chain.heavy = false;
    }
}
