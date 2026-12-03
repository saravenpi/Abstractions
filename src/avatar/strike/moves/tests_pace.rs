//! Tests of the pace of the light blows as the body keeps them: a stone tool cuts within a quarter
//! of a second of the click and is ready again within about half a second, a quick click stays
//! light, and a second click kept during the cut or the kickback chains the next blow.

use super::super::act::{Act, Ask, Strike};
use super::super::dir::Dir;
use super::super::held::Held;
use super::super::outcome::Outcome;
use super::super::stage::{blade, earth, knife};
use super::stage::{FRAME, click, run, tick};
use super::{Kind, timed};
use crate::craft::arms::form_of;
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;

/// Most seconds from the click to the end of the cut of a light blow: a light attack starts in
/// 0.10 to 0.15 s and cuts for about 0.1 s.
const CUT: f32 = 0.25;

/// Most seconds from the click to ready again after a light blow that landed: 0.35 to 0.5 s in
/// action games, with a few hundredths of slack for the build.
const READY: f32 = 0.53;

/// Most seconds from the click to ready again after a light blow that met nothing, which the arm
/// brakes alone.
const READY_MISS: f32 = 0.6;

/// Seconds a quick click keeps the button down.
const TAP: f32 = 0.12;

/// Returns the catalogue weapon of `figure` with a flint head, held at Earth.
fn stone(figure: Figure) -> Held {
    let form = form_of(figure).expect("the catalogue has the figure");
    let (recipe, materials) = form.made(Mineral::Flint);
    let build = recipe
        .design
        .build(&materials)
        .expect("a catalogue weapon builds");
    Held::new(recipe, build, earth())
}

/// Returns the one-handed stone tools a player swings early: crafted ones and catalogue ones.
fn tools() -> [Held; 6] {
    [
        knife(),
        blade(),
        stone(Figure::Knife),
        stone(Figure::Blade),
        stone(Figure::Axe),
        stone(Figure::Hammer),
    ]
}

/// Returns the seconds `held` takes from a click held for [`TAP`] to the end of its cut, and to
/// ready again, stepped frame by frame; asserts the blow stayed light.
fn stepped(held: &Held) -> (f32, f32) {
    let mut strike = Strike::default();
    let pressed = click(Dir::Right);
    tick(&mut strike, held, &pressed);
    let holding = Ask {
        strike: false,
        ..pressed
    };
    let (mut seconds, mut cut) = (FRAME, None);
    while strike.act != Act::Ready && seconds < 2.0 {
        let ask = if seconds < TAP {
            holding
        } else {
            Ask::default()
        };
        tick(&mut strike, held, &ask);
        seconds += FRAME;
        if matches!(strike.act, Act::Recover(_)) && cut.is_none() {
            cut = Some(seconds);
        }
    }
    assert!(!strike.chain.heavy, "a quick click stays light");
    (cut.unwrap_or(seconds), seconds)
}

/// A light blow of a stone tool, clicked as a quick tap, cuts within [`CUT`] of the click and is
/// ready again within [`READY`] when it lands and [`READY_MISS`] when it misses.
#[test]
fn a_light_stone_blow_is_quick() {
    for held in tools() {
        let style = held.style;
        let (cut, ready) = stepped(&held);
        assert!(cut <= CUT + FRAME, "{style:?}: cut after {cut} s");
        assert!(
            ready <= READY_MISS + FRAME,
            "{style:?}: ready after {ready} s"
        );
        let timing = timed(&Strike::default(), &held).braked(Outcome::Clean);
        let landed = timing.windup + timing.swing + timing.recover;
        assert!(landed <= READY, "{style:?}: {landed} s, {timing:?}");
    }
}

/// A second click during the cut is kept and starts the second blow the moment the cut ends, from
/// the other side.
#[test]
fn a_buffered_second_click_chains() {
    let held = stone(Figure::Blade);
    let mut strike = Strike::default();
    tick(&mut strike, &held, &click(Dir::Right));
    let timing = timed(&strike, &held);
    run(&mut strike, &held, &Ask::default(), timing.windup + FRAME);
    assert!(matches!(strike.act, Act::Swing(_)), "{:?}", strike.act);
    tick(&mut strike, &held, &click(Dir::Right));
    assert!(strike.chain.buffered);
    run(
        &mut strike,
        &held,
        &Ask::default(),
        timing.swing + 2.0 * FRAME,
    );
    assert_eq!(strike.chain.kind, Kind::Light2);
    assert!(matches!(strike.act, Act::Windup(_)), "{:?}", strike.act);
    assert_eq!(strike.dir, Dir::Left);
}

/// A click while the kickback of a landed blow shakes the hands is kept and chains the next blow
/// once the hands recover. Until 0.15 that click was lost.
#[test]
fn a_click_during_the_kickback_chains() {
    let held = stone(Figure::Blade);
    let mut strike = Strike {
        act: Act::Stun(0.05, 0.6),
        ..Strike::default()
    };
    tick(&mut strike, &held, &click(Dir::Right));
    assert!(strike.chain.buffered, "{strike:?}");
    run(&mut strike, &held, &Ask::default(), 0.05 + 2.0 * FRAME);
    assert_eq!(strike.chain.kind, Kind::Light2);
    assert!(matches!(strike.act, Act::Windup(_)), "{:?}", strike.act);
}
