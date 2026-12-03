//! Static over the view: a hurt head loses the picture to bars of noise and, now and then, to a
//! dropout that blacks the whole screen for a moment.
//!
//! A dropout is the one change that covers the whole view, so it is timed for players sensitive
//! to flashes: it starts or ends at most [`Manner::drops`] times a second, twice by default,
//! which is one flash a second where the guidelines put the limit at three. The bars cover at
//! most a seventh of the view at a third of full opacity. With the "Reduce motion" setting on,
//! the static is [`CALM`]: the noise changes twice a second, half the bars show at half the
//! opacity, and a dropout fades in and out over half a second and can start once a second at
//! most. With Flashes reduced no dropout covers the view at all; the bars stay. The meaning
//! stays: the head is hurt.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::avatar::hurt::eye;
use crate::condition::{Condition, Part, luck};
use crate::screens::{Screen, in_control};
use crate::settings::{Persistent, Settings};

/// Number of bars of noise.
pub(super) const BARS: usize = 8;

/// Share of the bars in use a head at zero health shows at once, unitless.
const SHOWN: f32 = 0.9;

/// Opacity of a dropout, which blacks the screen almost whole.
pub(super) const BLACKOUT: f32 = 0.92;

/// Dimmest a dropout of the eye gets: under this share of light the screen counts as dropped out.
const DROPPED: f32 = 0.1;

/// How the static behaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Manner {
    /// Times a second the noise changes.
    pub rate: f32,
    /// Bars of noise in use, of [`BARS`].
    pub bars: usize,
    /// Brightest a bar of noise gets, as opacity.
    pub bar: f32,
    /// Times a second a dropout may start or end. The whole view changes at most this often.
    pub drops: f32,
    /// Seconds a dropout takes to fade in or out, or 0 to cut.
    pub fade: f32,
}

/// The static as it is by default.
pub(super) const LIVELY: Manner = Manner {
    rate: 20.0,
    bars: BARS,
    bar: 0.35,
    drops: 2.0,
    fade: 0.0,
};

/// The static with "Reduce motion" on.
pub(super) const CALM: Manner = Manner {
    rate: 2.0,
    bars: BARS / 2,
    bar: 0.175,
    drops: 1.0,
    fade: 0.5,
};

/// Marks the cover that blacks the screen in a dropout.
#[derive(Component)]
pub(super) struct Cover;

/// Marks a bar of noise, by number.
#[derive(Component)]
pub(super) struct Bar(usize);

/// The full screen cover and the bars of noise over it, all clear while the head is whole.
pub(super) fn screen() -> impl Bundle {
    (
        Cover,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
        Children::spawn(bevy::ecs::spawn::SpawnIter((0..BARS).map(bar))),
    )
}

/// One clear bar of noise.
fn bar(at: usize) -> impl Bundle {
    (
        Bar(at),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(2),
            ..default()
        },
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
    )
}

/// Returns the colour of the bar `at` of the noise at `time` seconds for a head of health `head`
/// in `manner`: white or black at a random strength, or clear. A bar past the ones in use is
/// always clear.
pub(super) fn tone(at: usize, head: f32, time: f32, manner: &Manner) -> Color {
    let key = ((time * manner.rate) as u32)
        .wrapping_mul(BARS as u32)
        .wrapping_add(at as u32);
    let weak = 1.0 - head.clamp(0.0, 1.0);
    if at >= manner.bars || luck(key) >= weak * SHOWN {
        return Color::NONE;
    }
    let grey = if luck(key ^ 0x51) < 0.5 { 0.0 } else { 1.0 };
    Color::srgba(grey, grey, grey, manner.bar * luck(key ^ 0xa7))
}

/// Returns whether the screen is dropped out at `time` seconds for a head of health `head`: what
/// the eye of the head does at the start of the current step of `manner`, so the answer holds
/// for a whole step and the view changes at most [`Manner::drops`] times a second.
pub(super) fn dropped(head: f32, time: f32, manner: &Manner) -> bool {
    let step = (time * manner.drops).floor() / manner.drops;
    eye::dim(head, step) < DROPPED
}

/// Returns the share of a dropout the cover shows `dt` seconds after it showed `level`, on its
/// way to all of it when `out` and to none otherwise: at once when `manner` cuts, else over
/// [`Manner::fade`] seconds for the whole way.
pub(super) fn eased(level: f32, out: bool, dt: f32, manner: &Manner) -> f32 {
    let target = f32::from(u8::from(out));
    if manner.fade <= 0.0 {
        return target;
    }
    let step = dt.max(0.0) / manner.fade;
    level + (target - level).clamp(-step, step)
}

/// Run condition: the head is hurt, or it was a frame ago and its static is still to clear.
fn showing(condition: Res<Condition>, mut was: Local<bool>) -> bool {
    let hurt = condition.of(Part::Head) < 1.0;
    let run = hurt || *was;
    *was = hurt;
    run
}

/// Draws the noise and the dropouts of the head over the screen, calm when the settings ask for
/// less motion and with no dropout when they ask for no flashes. `level` is the share of a
/// dropout the cover shows; a mended head clears it at once.
pub(super) fn update(
    (time, condition): (Res<Time>, Res<Condition>),
    settings: Option<Res<Persistent<Settings>>>,
    mut cover: Query<&mut BackgroundColor, (With<Cover>, Without<Bar>)>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor)>,
    mut level: Local<f32>,
) {
    let play = settings.as_deref().map(|settings| &settings.gameplay);
    let (calm, covers) = play.map_or((false, true), |play| {
        (play.reduce_motion, play.flashes.covers())
    });
    let manner = [&LIVELY, &CALM][usize::from(calm)];
    let (head, now) = (condition.of(Part::Head), time.elapsed_secs());
    *level = match head < 1.0 {
        true => eased(
            *level,
            dropped(head, now, manner),
            time.delta_secs(),
            manner,
        ),
        false => 0.0,
    };
    let black = BLACKOUT * *level * f32::from(u8::from(covers));
    let fill = [Color::NONE, Color::srgba(0.0, 0.0, 0.0, black)][usize::from(black > 0.0)];
    for mut shade in &mut cover {
        shade.set_if_neq(BackgroundColor(fill));
    }
    for (Bar(at), mut node, mut shade) in &mut bars {
        let key = ((now * manner.rate) as u32)
            .wrapping_mul(BARS as u32)
            .wrapping_add(*at as u32);
        let top = percent(luck(key ^ 0x33) * 98.0);
        if node.top != top {
            node.top = top;
        }
        shade.set_if_neq(BackgroundColor(tone(*at, head, now, manner)));
    }
}

/// Registers the static: it is drawn while the head is hurt and the player controls the game,
/// before the fade of the HUD.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        update
            .run_if(showing)
            .run_if(in_control)
            .run_if(in_state(Screen::Gameplay))
            .before(super::Step::Fade),
    );
}
