//! Tests of the moves a click starts besides the string: a held button winds the blow up heavy, a
//! run or a jump starts its own blow, and the guard drops a kept click.

use super::super::act::{Act, Ask, Strike};
use super::super::dir::Dir;
use super::super::stage::blade;
use super::stage::{FRAME, click, run, tick};
use super::{Context, Kind, advance, timed};

/// A tap swings light at the cocked key; the button held past it winds up heavy for the heavy row.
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
    run(&mut hold, &held, &holding, light.windup + FRAME);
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
