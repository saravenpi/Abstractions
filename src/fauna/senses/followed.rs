//! The senses of an animal another machine steers. Every machine lets every animal it draws sense,
//! so its meter, its focus and its blood are ready the moment it takes the animal over. But what the
//! animal does is decided by the machine that steers it alone: here its stance stays the one that
//! machine sent, and it raises no alarm in its herd, so nothing this machine senses changes what it
//! draws for an animal it does not steer, nor what the animals it does steer do about it.

use bevy::math::DVec3;

use super::Blood;
use super::flight::temper;
use super::judge::{Ctx, judge};
use crate::fauna::beast::Beast;
use crate::fauna::sync::RemoteFauna;
use crate::life::Species;

/// Senses the threats of `beast` of `species` as [`judge`] does, then, when another machine steers
/// it by `remote`, gives it back the stance it had and takes back the alarm it raised. An animal this
/// machine steers has its stance fitted to its temperament instead ([`temper`]), so the flight
/// distance and the warning before an attack are decided once, and reach the others as its stance.
pub fn judged(
    ctx: &Ctx,
    (beast, species): (&mut Beast, &Species),
    (raised, blood): (&mut Vec<(u64, DVec3)>, &mut Blood),
    remote: Option<&RemoteFauna>,
) {
    let kept = (beast.wits.stance, raised.len());
    judge(ctx, (&mut *beast, species), (&mut *raised, &mut *blood));
    if remote.is_some_and(|r| r.contains(beast.lead.key())) {
        beast.wits.stance = kept.0;
        raised.truncate(kept.1);
    } else {
        temper(beast, species, kept.0, ctx.dt);
    }
}
