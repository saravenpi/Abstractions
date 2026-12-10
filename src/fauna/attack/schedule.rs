//! The systems of the attacks in their order: the harm of blows, the pursuit of a fight and the grit of the
//! robot. Each registers in the schedule with the sets and run conditions that place it.

use bevy::prelude::*;

use super::{
    Attacking, BossMind, BossSlain, Grit, boss, boss_fx, boss_loot, carve, fight, gesture, harm,
    pounce, raise, slam, slump, startle, wave,
};
use crate::fauna::beast::Beast;
use crate::fauna::gate::living;
use crate::fauna::scan::scan;
use crate::fauna::senses::sense;
use crate::fauna::walk::walk;
use crate::screens::{in_control, playing};

/// Registers the grit of the robot, which follows the settings the player saves.
pub(super) fn grit(app: &mut App) {
    app.init_resource::<Grit>().add_systems(
        Update,
        fight::follow
            .run_if(resource_changed::<crate::settings::Persistent<crate::settings::Settings>>),
    );
}

/// Registers the harm of blows and the bosses' drops, and the raise and the first moves of the fights.
pub(super) fn blows(app: &mut App) {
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
                .after(sense)
                .before(walk)
                .run_if(living)
                .run_if(any_with_component::<Beast>),
            boss::think
                .after(sense)
                .after(pounce::attack)
                .before(walk)
                .run_if(living)
                .run_if(any_with_component::<BossMind>),
        )
            .run_if(playing),
    );
}

/// Registers the slam, the waves and the shots of the bosses, the gestures, the collapse and the carving,
/// and the startle of a miss.
pub(super) fn pursuits(app: &mut App) {
    app.add_systems(
        Update,
        (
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
