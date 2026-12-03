//! Tests of the moves a click starts besides the string: a held button winds the blow up heavy, a
//! run or a jump starts its own blow, the guard drops a kept click, and a heavy blow lands more and
//! costs more than a light one.

use super::super::act::{Act, Ask, Strike};
use super::super::dir::Dir;
use super::super::pay::{cost, pay};
use super::super::stage::blade;
use super::stage::{FRAME, click, run, tick};
use super::tune::{HEAVY_COST, HOLD};
use super::{Context, Kind, advance, timed};
use crate::combat::Weight;
use crate::combat::tune::STAMINA;
use crate::condition::Stamina;

/// Energy of a thrust of the arm, in joules, as `crate::craft::build` gives every stab.
const THRUST: f32 = 60.0;

/// A tap swings light at the cocked key. The button held stops the tool at the cocked key, still
/// light, until [`HOLD`] seconds from the click; then it winds up heavy for the heavy row. Until
/// 0.15 the blow turned heavy at the cocked key, which a quick click often outlasted.
#[test]
fn a_held_button_winds_up_heavy() {
    let (held, mut tap) = (blade(), Strike::default());
    tick(&mut tap, &held, &click(Dir::Right));
    let light = timed(&tap, &held);
    run(&mut tap, &held, &Ask::default(), light.windup + FRAME);
    assert!(matches!(tap.act, Act::Swing(_)) && !tap.chain.heavy);
    let mut hold = Strike::default();
    let pressed = click(Dir::Right);
    tick(&mut hold, &held, &pressed);
    let holding = Ask {
        strike: false,
        ..pressed
    };
    run(&mut hold, &held, &holding, HOLD - 2.0 * FRAME);
    assert_eq!(hold.act, Act::Windup(light.cock));
    assert!(!hold.chain.heavy, "{hold:?}");
    run(&mut hold, &held, &holding, 3.0 * FRAME);
    assert!(
        matches!(hold.act, Act::Windup(_)) && hold.chain.heavy,
        "{hold:?}"
    );
    let heavy = timed(&hold, &held);
    let rest = heavy.windup - light.windup + 2.0 * FRAME;
    run(&mut hold, &held, &Ask::default(), rest);
    assert!(matches!(hold.act, Act::Swing(_)), "{:?}", hold.act);
}

/// A click at a run starts the running blow, and one in the air the plunge.
#[test]
fn a_run_and_a_jump_start_their_own_blow() {
    let held = blade();
    let cases = [(true, false, Kind::Running), (false, true, Kind::Plunge)];
    for (running, aloft, want) in cases {
        let mut strike = Strike::default();
        let context = Context { running, aloft };
        advance(&mut strike, &held, &click(Dir::Left), context, FRAME);
        assert_eq!(strike.chain.kind, want);
    }
}

/// The guard held keeps a click from swinging and drops any click kept.
#[test]
fn the_guard_drops_a_kept_click() {
    let (held, mut strike) = (blade(), Strike::default());
    let both = Ask {
        guard: true,
        ..click(Dir::Right)
    };
    tick(&mut strike, &held, &both);
    assert!(matches!(strike.act, Act::Guard(_)) && !strike.chain.buffered);
}

/// A heavy, finishing, running or plunging blow lands more energy than a first light one; a thrust
/// lands heavy as a heavy blow or a plunge; turning a blow heavy pays more stamina.
#[test]
fn a_heavy_blow_deals_more_than_a_light_one() {
    for kind in [Kind::Light3, Kind::Heavy, Kind::Running, Kind::Plunge] {
        assert!(kind.motion() > Kind::Light1.motion(), "{kind:?}");
    }
    assert_eq!(Weight::of(THRUST * Kind::Light1.motion()), Weight::Light);
    assert_eq!(Weight::of(THRUST * Kind::Heavy.motion()), Weight::Heavy);
    assert_eq!(Weight::of(THRUST * Kind::Plunge.motion()), Weight::Heavy);
    let held = blade();
    let was = Strike {
        act: Act::Windup(0.1),
        ..Strike::default()
    };
    let mut heavy = was;
    heavy.chain.heavy = true;
    let mut stamina = Stamina::default();
    pay(Some(&mut stamina), &held, (&was, &mut heavy));
    assert!(heavy.chain.heavy);
    assert!((STAMINA - stamina.now - HEAVY_COST * cost(&held)).abs() < 1e-3);
}
