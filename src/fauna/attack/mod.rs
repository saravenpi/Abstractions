//! Attacks on and by animals, and what is left of an animal that died.
//!
//! The robot's blows hurt an animal ([`harm`]), push and may break the part they struck ([`limbs`]),
//! and a kill makes it fall ([`slump`]) and stay as a carcass ([`slay`]) that scavengers come to and
//! that decays into bones. The robot cuts parts from the carcass ([`carve`]). Animals that fight or
//! hunt the robot take turns to attack it, circling while they wait ([`fight`]), pick a move from
//! their body ([`kinds`], [`fight`]), wind up with a telegraph that grows with their size ([`timing`],
//! [`brace`]) and send a [`crate::avatar::blow::Blow`] when it lands ([`pounce`], [`land`]). A blow
//! lands only where the part that strikes, as it is drawn, touches the robot ([`touch`]), and an
//! animal goes for what its drawn body reaches ([`span`]). The largest animal of a planet strings its
//! attacks into combos ([`boss_plan`]) and adds nine of its own ([`boss`]): a stomp of two slams, a
//! charge that ends in a tail swing ([`boss_tail`]), a volley of spit ([`boss_volley`]), a roar
//! ([`boss_roar`]), a quake ([`boss_quake`]), a pounce ([`boss_pounce`]), a crush ([`boss_crush`]), a
//! kick ([`boss_kick`]) and a rift ([`boss_rift`]), each a gesture of its body with a wind-up, a strike
//! and a rest ([`boss_special`], [`boss_pose`]). The kit of every move, its reach, its wait and the one
//! answer that beats it, is one table ([`kit`]). A slam and a rear
//! strike the disc of ground they shake ([`slam`], [`area`]), and a fast blow is swept along its way
//! ([`trail`]). Each
//! phase of every attack goes out as a [`crate::combat::Swing`]. Each harms only in its strike and only
//! through what the player sees: the forefeet and the ring of dust they raise ([`wave`]), the head end
//! of a body that runs and turns only as its feet grip ([`boss_charge`]), the globs of a spit on
//! their arc ([`boss_arc`]). Its feet and its spit throw up the ground and a splash ([`boss_dust`]).
//! Heavy footfalls and stomps shake the ground for the marks of a fight ([`tread`]).

mod aim;
mod anatomy;
mod area;
mod boss;
mod boss_acts;
mod boss_arc;
mod boss_beat;
mod boss_charge;
mod boss_crush;
mod boss_dust;
mod boss_foe;
mod boss_fx;
mod boss_kick;
mod boss_loot;
mod boss_mind;
mod boss_moves;
mod boss_plan;
mod boss_pose;
mod boss_pounce;
mod boss_quake;
mod boss_rift;
mod boss_roar;
mod boss_special;
mod boss_stand;
mod boss_tail;
mod boss_told;
mod boss_volley;
mod brace;
mod brace_moves;
mod buck;
mod carve;
mod downed;
mod fight;
mod foe;
mod force;
mod fracture;
mod gesture;
mod harm;
mod hold;
mod kinds;
pub mod kit;
mod knock;
mod land;
mod limbs;
mod poised;
mod pounce;
mod raise;
mod rest;
#[cfg(test)]
mod rig;
mod ring;
mod slam;
mod slay;
mod slump;
mod span;
mod startle;
mod timing;
mod touch;
mod trail;
mod tread;
pub mod tune;
mod wave;

#[cfg(test)]
mod tests_aim;
#[cfg(test)]
mod tests_area;
#[cfg(test)]
mod tests_attack;
#[cfg(test)]
mod tests_blow;
#[cfg(test)]
mod tests_boss_arc;
#[cfg(test)]
mod tests_boss_beat;
#[cfg(test)]
mod tests_boss_body;
#[cfg(test)]
mod tests_boss_loot;
#[cfg(test)]
mod tests_brace;
#[cfg(test)]
mod tests_break;
#[cfg(test)]
mod tests_close;
#[cfg(test)]
mod tests_fit;
#[cfg(test)]
mod tests_flinch;
#[cfg(test)]
mod tests_harm;
#[cfg(test)]
mod tests_kit;
#[cfg(test)]
mod tests_kit_boss;
#[cfg(test)]
mod tests_kit_ring;
#[cfg(test)]
mod tests_kit_small;
#[cfg(test)]
mod tests_knock;
#[cfg(test)]
mod tests_limbs;
#[cfg(test)]
mod tests_moves_ground;
#[cfg(test)]
mod tests_pose;
#[cfg(test)]
mod tests_pounce;
#[cfg(test)]
mod tests_reach;
#[cfg(test)]
mod tests_rest;
#[cfg(test)]
mod tests_touch;
#[cfg(test)]
mod tests_wave;

use bevy::prelude::*;

pub use boss::{BossMind, BossSpecial};
pub use boss_dust::ground_colour;
pub use boss_loot::BossSlain;
#[cfg(test)]
pub(crate) use boss_loot::drop_trophy;
pub use boss_told::{BossTold, boss_hear};
pub use brace::moved;
pub use fight::moves::Move;
pub use fight::{Grit, top};
pub use harm::{Dead, harm};
pub use kinds::Kind;
pub use limbs::Broken;
pub use poised::Battered;
pub(in crate::fauna) use poised::{break_off, stagger, steered};
pub use rest::Lain;
pub use slay::{Carved, slay};
#[cfg(test)]
pub(in crate::fauna) use slump::framed;
pub use span::Drawn;
pub use timing::Attacking;
pub(in crate::fauna) use touch::nearest;
pub use tune::RETELL;

use crate::screens::{in_control, playing};

/// Registers the harm of blows: before the scan, so a kill leaves the scan's wants at once. The attacks
/// run after the senses set the stances and before the walk, the flinches before the walk poses the
/// parts, the collapse and the carving beside them, and the carcasses laid on the ground after the collapse.
pub(super) fn plugin(app: &mut App) {
    let (scan, walk) = (super::scan::scan, super::walk::walk);
    crate::player::interacting(app);
    phases(app);
    tread::plugin(app);
    app.init_resource::<Grit>().add_systems(
        Update,
        fight::follow
            .run_if(resource_changed::<crate::settings::Persistent<crate::settings::Settings>>),
    );
    app.add_observer(raise::aimable);
    app.add_message::<BossSlain>().add_systems(
        Update,
        (
            harm::harm
                .run_if(on_message::<crate::avatar::strike::Hit>)
                .before(scan),
            boss_loot::drop_trophy
                .run_if(on_message::<BossSlain>)
                .after(harm::harm),
            raise::raise.after(scan),
            pounce::attack
                .after(super::senses::sense)
                .before(walk)
                .run_if(super::gate::living)
                .run_if(any_with_component::<super::beast::Beast>),
            boss::think
                .after(super::senses::sense)
                .after(pounce::attack)
                .before(walk)
                .run_if(super::gate::living)
                .run_if(any_with_component::<BossMind>),
            slam::slam
                .after(pounce::attack)
                .before(walk)
                .run_if(any_with_component::<Attacking>),
            wave::spread.run_if(any_with_component::<wave::Wave>),
            boss_fx::tick_projectiles.run_if(any_with_component::<boss_fx::BossProjectile>),
            gesture::gesture
                .before(walk)
                .run_if(any_with_component::<gesture::Flinch>),
            slump::slump
                .after(walk)
                .run_if(any_with_component::<slump::Slump>),
            carve::carve
                .run_if(in_control.and_then(crate::space::on_foot))
                .run_if(any_with_component::<harm::Dead>),
            startle::startle.run_if(on_message::<crate::avatar::strike::Missed>),
        )
            .run_if(playing),
    );
}

/// Registers the rest of animals and their poise: a blow told by the hunt drains it and a parry
/// staggers the animal. The phases of their attacks are told where the attacks run.
fn phases(app: &mut App) {
    rest::plugin(app);
    downed::plugin(app);
    boss_rift::plugin(app);
    boss_fx::plugin(app);
    app.add_message::<crate::combat::Hit>()
        .add_message::<crate::combat::Evade>()
        .add_message::<crate::combat::Swing>()
        .add_systems(
            Update,
            (
                poised::batter.run_if(any_with_component::<Battered>),
                poised::parried
                    .run_if(on_message::<crate::combat::Evade>)
                    .before(pounce::attack),
            )
                .run_if(playing),
        );
}
