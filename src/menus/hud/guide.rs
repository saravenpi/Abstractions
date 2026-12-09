//! The guide notice of the HUD: the timers and the keys that [`notice::shows`] reads, and the gate
//! that fades the quest tracker in and out with its answer. The rule itself lives in the journey.

use bevy::prelude::*;

use super::Step;
use super::context::{Context, Where};
use super::fade::{self, Quiet};
use crate::combat::Hit;
use crate::journey::hud::Body;
use crate::journey::notice::{self, FIGHT, Facts};
use crate::journey::progress::Progress;
use crate::journey::quest;
use crate::screens::Screen;
use crate::settings::{GuideHints, Keymap, Persistent, Settings};

/// The timers the rule reads: seconds since the current step appeared, seconds left of the
/// fight, and the step the count is for.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Timers {
    /// Seconds since the current step appeared.
    since: f32,
    /// Seconds left of the fight that the last blow began.
    fight: f32,
    /// The id of the step the count is for.
    step: Option<&'static str>,
}

/// Counts the timers: a new step starts its count at zero, and every blow that lands starts
/// the fight again.
pub(super) fn tick(
    time: Res<Time>,
    progress: Option<Res<Progress>>,
    mut hits: MessageReader<Hit>,
    mut timers: ResMut<Timers>,
) {
    let step = progress.and_then(|progress| quest::current(&progress).map(|step| step.node));
    if timers.step != step {
        timers.step = step;
        timers.since = 0.0;
    }
    let dt = time.delta_secs();
    timers.since += dt;
    timers.fight = (timers.fight - dt).max(0.0);
    if hits.read().count() > 0 {
        timers.fight = FIGHT;
    }
}

/// Closes the gate of the quest tracker while the rule keeps the notice down, so the HUD fades
/// it out, and opens it again when the rule says so.
pub(super) fn quiet(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Option<Res<Persistent<Settings>>>,
    now: Res<Where>,
    timers: Res<Timers>,
    mut bodies: Query<&mut Quiet, With<Body>>,
) {
    let (hints, bound) = settings.map_or((GuideHints::default(), Keymap::default()), |settings| {
        (settings.gameplay.guide_hints, settings.controls.keys)
    });
    let facts = Facts {
        hints,
        calm: matches!(
            now.0,
            Context::OnFoot | Context::Swimming | Context::ShipLanded
        ),
        since: timers.since,
        held: keys.pressed(bound.computer),
        fight: timers.fight > 0.0,
        hurry: keys.pressed(bound.sprint),
    };
    let quiet = Quiet(!notice::shows(facts));
    for mut gate in &mut bodies {
        gate.set_if_neq(quiet);
    }
}

/// Registers the timers and the gate of the guide notice, in the fade step and before it.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Timers>().add_systems(
        Update,
        (tick, quiet)
            .chain()
            .before(fade::step)
            .in_set(Step::Fade)
            .run_if(in_state(Screen::Gameplay)),
    );
}
