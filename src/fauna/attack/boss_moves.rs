//! Which part of its attack the largest animal of a planet runs on a frame: each attack has its own
//! file, and this sends the frame to it.

use super::boss::{BossCtx, Scene};
use super::boss_acts::step_stomp;
use super::boss_charge::step_charge;
use super::boss_crush::step_crush;
use super::boss_kick::step_kick;
use super::boss_mind::{BossMind, BossSpecial};
use super::boss_pounce::step_pounce;
use super::boss_quake::step_quake;
use super::boss_rift::step_rift;
use super::boss_roar::step_roar;
use super::boss_tail::swing_tail;
use super::boss_volley::fire_spit;
use crate::fauna::beast::Beast;
use crate::life::Species;

/// Runs the part of `special` of `beast` of `species` that this frame of `scene` holds: the feet of a
/// stomp and a quake, the run of a charge while it is `running` and the swing of its tail after, the
/// globs of a spit once `thrown`, the blast of a roar, the leap of a pounce, the belly of a crush, the
/// hooves of a kick and the spike line of a rift.
pub(super) fn act(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    (species, scene): (&Species, &Scene),
    (special, running, thrown): (BossSpecial, bool, bool),
) {
    match special {
        BossSpecial::Stomp => step_stomp(ctx, (&*beast, mind), species, scene),
        BossSpecial::Charge if running => step_charge(ctx, (beast, mind), species, scene),
        BossSpecial::Charge => swing_tail(ctx, (&*beast, mind), species, scene),
        BossSpecial::Spit if thrown => fire_spit(ctx, (&*beast, mind), species, scene),
        BossSpecial::Spit => {}
        BossSpecial::Roar => step_roar(ctx, (&*beast, mind), species, scene),
        BossSpecial::Quake => step_quake(ctx, (&*beast, mind), species, scene),
        BossSpecial::Pounce => step_pounce(ctx, (beast, mind), species, scene),
        BossSpecial::Crush => step_crush(ctx, (&*beast, mind), species, scene),
        BossSpecial::Kick => step_kick(ctx, (&*beast, mind), species, scene),
        BossSpecial::Rift => step_rift(ctx, (&*beast, mind), species, scene),
    }
}
