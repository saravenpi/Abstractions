//! The spans of the attacks of the largest animal, from the size of its body and the gravity. Each
//! wind-up is a share of the wind-up of its size ([`wind`]) held within [`BOSS_WIND`]: a player reads
//! it and must answer at once; only the stomp and the quake, its big attacks, may take up to
//! [`BIG_WIND`]. Each rest is a share of that wind-up held within [`BOSS_REST`]: the opening a player
//! punishes. The strike of a stomp is the fall of its reared front, the strike of a charge the run of
//! [`CHARGE_RUN`] body lengths, and the rest of a charge is at least the time its feet take to stop it.

use super::boss_crush;
use super::boss_kick;
use super::boss_mind::BossSpecial;
use super::boss_pounce;
use super::boss_quake;
use super::boss_rift;
use super::boss_roar;
use super::fight::tune::{BIG_WIND, BOSS_REST, BOSS_WIND};
use super::timing::wind;
use super::tune::{CHARGE, CHARGE_RUN, FALL, GRIP, REAR, SPIT, STOMP};
use crate::life::Species;

/// Returns the wind-up, the strike and the rest of a stomp by a body `length` metres long under
/// `gravity`, from the wind-up `base` and the rest `open` of its size.
fn stomp((length, gravity): (f32, f32), (base, open): (f32, f32)) -> (f32, f32, f32) {
    let fall = (length * REAR[0].sin() / gravity).sqrt();
    (
        (STOMP.0 * base).min(BIG_WIND),
        fall.clamp(FALL.0, FALL.1),
        STOMP.1 * open,
    )
}

/// Returns the wind-up, the strike and the rest of a charge by a body `length` metres long whose top
/// speed is `top` under `gravity`, from the wind-up `base` and the rest `open` of its size.
fn charge((length, top, gravity): (f32, f32, f32), (base, open): (f32, f32)) -> (f32, f32, f32) {
    let run = (CHARGE_RUN.0 * length / top).clamp(CHARGE_RUN.1, CHARGE_RUN.2);
    let stop = top / (GRIP * gravity);
    (
        (CHARGE.0 * base).min(BOSS_WIND.1),
        run,
        (CHARGE.1 * open).max(stop),
    )
}

/// Returns the wind-up, the strike and the rest in seconds of `special` by a body of `species` under
/// `gravity`, at the Normal level of the "Combat" setting.
pub fn spans(special: BossSpecial, species: &Species, gravity: f32) -> (f32, f32, f32) {
    let (length, g) = (species.body.length, gravity.max(1e-3));
    let body = wind(length, g);
    let base = body.clamp(BOSS_WIND.0, BOSS_WIND.1);
    let open = body.clamp(BOSS_REST.0, BOSS_REST.1);
    let top = super::fight::top(species, g).max(0.1);
    match special {
        BossSpecial::Stomp => stomp((length, g), (base, open)),
        BossSpecial::Charge => charge((length, top, g), (base, open)),
        BossSpecial::Spit => (
            (SPIT.0 * base).min(BOSS_WIND.1),
            SPIT.1 * base,
            SPIT.2 * open,
        ),
        BossSpecial::Roar => boss_roar::spans((base, open)),
        BossSpecial::Quake => boss_quake::spans((length, g), (base, open)),
        BossSpecial::Pounce => boss_pounce::spans((length, g), (base, open)),
        BossSpecial::Crush => boss_crush::spans((length, g), (base, open)),
        BossSpecial::Kick => boss_kick::spans((base, open)),
        BossSpecial::Rift => boss_rift::spans((base, open)),
    }
}
