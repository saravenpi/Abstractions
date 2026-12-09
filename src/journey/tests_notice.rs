//! Tests of the rule of the guide notice: what each setting shows, how a new step and a held key
//! bring it back, and how the air, a fight and a hurry keep it away.

use super::notice::{Facts, shows};
use crate::settings::GuideHints;
use crate::ui::motion;

/// Facts of a player who walks on the ground, a step that just appeared and no key held.
fn calm(hints: GuideHints) -> Facts {
    Facts {
        hints,
        calm: true,
        since: 0.0,
        held: false,
        fight: false,
        hurry: false,
    }
}

/// Always keeps the notice up, and Never never shows it, whatever the player does.
#[test]
fn always_and_never_ignore_the_moment() {
    let late = Facts {
        since: motion::GUIDE * 10.0,
        fight: true,
        hurry: true,
        calm: false,
        ..calm(GuideHints::Always)
    };
    assert!(shows(late));
    assert!(!shows(Facts {
        hints: GuideHints::Never,
        held: true,
        ..calm(GuideHints::Never)
    }));
}

/// Briefly shows a new step, then lets it go once the time is over.
#[test]
fn briefly_shows_a_new_step_and_then_lets_it_go() {
    assert!(shows(calm(GuideHints::Briefly)));
    let later = Facts {
        since: motion::GUIDE,
        ..calm(GuideHints::Briefly)
    };
    assert!(!shows(later));
}

/// Briefly shows the notice again while the hint key is held, even once its time is over.
#[test]
fn briefly_shows_again_while_the_key_is_held() {
    let held = Facts {
        since: motion::GUIDE * 4.0,
        held: true,
        ..calm(GuideHints::Briefly)
    };
    assert!(shows(held));
}

/// Briefly stays away in the air, in a fight and in a hurry, even with the key held.
#[test]
fn briefly_stays_away_in_the_air_a_fight_or_a_hurry() {
    let busy = [
        Facts {
            calm: false,
            held: true,
            ..calm(GuideHints::Briefly)
        },
        Facts {
            fight: true,
            held: true,
            ..calm(GuideHints::Briefly)
        },
        Facts {
            hurry: true,
            held: true,
            ..calm(GuideHints::Briefly)
        },
    ];
    assert!(busy.iter().all(|facts| !shows(*facts)));
}
