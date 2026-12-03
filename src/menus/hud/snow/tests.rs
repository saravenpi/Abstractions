//! Tests of the static of a hurt head: a whole head shows none, the whole view changes at most
//! twice a second by default, and with "Reduce motion" on the noise is slow, sparse and faint
//! and a dropout fades instead of flashing. With Flashes reduced no dropout covers the view.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy_persistent::StorageFormat;

use super::{BARS, BLACKOUT, CALM, Cover, LIVELY, Manner, dropped, eased, screen, tone, update};
use crate::condition::{Condition, Part};
use crate::settings::{Flashes, Persistent, Settings};

/// Seconds between two samples of a schedule, a frame at 120 pictures a second.
const FRAME: f32 = 1.0 / 120.0;

/// Returns how many times the screen drops out or comes back in `seconds` seconds for a head at
/// zero health in `manner`, sampled every frame.
fn changes(manner: &Manner, seconds: f32) -> usize {
    let frames = (seconds / FRAME) as usize;
    let states: Vec<bool> = (0..frames)
        .map(|frame| dropped(0.0, frame as f32 * FRAME, manner))
        .collect();
    states.windows(2).filter(|pair| pair[0] != pair[1]).count()
}

/// Returns the bars of noise that show at `time` seconds for a head at zero health in `manner`,
/// and the opacity of the strongest.
fn noise(manner: &Manner, time: f32) -> (usize, f32) {
    let shown: Vec<f32> = (0..BARS)
        .map(|at| tone(at, 0.0, time, manner).alpha())
        .filter(|alpha| *alpha > 0.0)
        .collect();
    (shown.len(), shown.iter().copied().fold(0.0, f32::max))
}

/// A whole head shows no noise in either manner, and a mended one clears its dropout at once.
#[test]
fn a_whole_head_shows_no_static() {
    for manner in [&LIVELY, &CALM] {
        for step in 0..200 {
            let time = step as f32 * 0.05;
            assert!((0..BARS).all(|at| tone(at, 1.0, time, manner) == Color::NONE));
            assert!(!dropped(1.0, time, manner));
        }
    }
}

/// By default the whole view drops out or comes back at most twice a second, one flash a second,
/// under the three a second of the guidelines, and a ruined head still drops out.
#[test]
fn the_whole_view_changes_at_most_twice_a_second() {
    let seen = changes(&LIVELY, 60.0);
    assert!(seen > 0, "a ruined head never drops out");
    assert!(seen <= 120, "{seen} changes in a minute");
    for second in 0..60 {
        let from = second as f32;
        let states: Vec<bool> = (0..120)
            .map(|frame| dropped(0.0, from + frame as f32 * FRAME, &LIVELY))
            .collect();
        let within = states.windows(2).filter(|pair| pair[0] != pair[1]).count();
        assert!(within <= 2, "second {second}: {within} changes");
    }
    assert_eq!(eased(0.0, true, FRAME, &LIVELY), 1.0);
    assert_eq!(eased(1.0, false, FRAME, &LIVELY), 0.0);
}

/// With "Reduce motion" on the noise changes twice a second, shows half the bars at most and at
/// half the opacity.
#[test]
fn the_calm_static_is_slow_sparse_and_faint() {
    assert_eq!((CALM.rate, CALM.bars), (2.0, BARS / 2));
    assert_eq!(CALM.bar, LIVELY.bar / 2.0);
    let mut most = (0, 0.0_f32);
    for step in 0..2400 {
        let time = step as f32 * 0.025;
        let (count, alpha) = noise(&CALM, time);
        most = (most.0.max(count), most.1.max(alpha));
        let held = (time * CALM.rate).floor() / CALM.rate;
        assert_eq!(noise(&CALM, held), (count, alpha), "{time}");
    }
    assert!(most.0 > 0 && most.0 <= BARS / 2, "{most:?}");
    assert!(most.1 <= CALM.bar, "{most:?}");
    assert!(noise(&LIVELY, 0.31).1 <= LIVELY.bar);
}

/// With "Reduce motion" on a dropout can start once a second at most and fades in and out over
/// half a second: from one frame to the next the cover never changes by more than the share of a
/// frame in that half second, so nothing flashes.
#[test]
fn a_calm_dropout_fades_and_never_flashes() {
    assert!(changes(&CALM, 60.0) <= 60);
    let (mut level, mut most) = (0.0_f32, 0.0_f32);
    let mut darkest = 0.0_f32;
    for frame in 0..(60 * 120) {
        let out = dropped(0.0, frame as f32 * FRAME, &CALM);
        let next = eased(level, out, FRAME, &CALM);
        most = most.max((next - level).abs());
        darkest = darkest.max(next);
        level = next;
        assert!((0.0..=1.0).contains(&level));
    }
    assert!(most <= FRAME / CALM.fade + 1e-6, "{most}");
    assert!(BLACKOUT * most < 0.02, "{most}");
    assert!(darkest > 0.99, "a ruined head never drops out: {darkest}");
    assert_eq!(eased(0.25, true, 0.125, &CALM), 0.5);
    assert_eq!(eased(0.25, false, 10.0, &CALM), 0.0);
}

/// Returns the darkest the dropout cover gets over a minute of a ruined head, with `flashes`.
fn darkest_cover(flashes: Flashes) -> f32 {
    let dir = format!("abstractions-snow-test-{}-{flashes:?}", std::process::id());
    let mut chosen = Settings::default();
    chosen.gameplay.flashes = flashes;
    let settings = Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(std::env::temp_dir().join(dir).join("settings.toml"))
        .default(chosen)
        .build()
        .expect("scratch settings");
    let mut head = Condition::default();
    head.hurt(Part::Head, 9000.0, true);
    let mut app = App::new();
    let frame = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME));
    app.add_plugins(MinimalPlugins)
        .insert_resource(frame)
        .insert_resource(settings)
        .insert_resource(head)
        .add_systems(Update, update);
    app.world_mut().spawn(screen());
    let mut darkest = 0.0_f32;
    for _ in 0..(60 * 120) {
        app.update();
        let world = app.world_mut();
        let mut covers = world.query_filtered::<&BackgroundColor, With<Cover>>();
        darkest = covers
            .iter(world)
            .fold(darkest, |most, fill| most.max(fill.0.alpha()));
    }
    darkest
}

/// A ruined head blacks the view out with Flashes full, and never with Flashes reduced.
#[test]
fn reduced_flashes_remove_the_dropouts() {
    assert!(darkest_cover(Flashes::Full) > 0.5);
    assert_eq!(darkest_cover(Flashes::Reduced), 0.0);
}
