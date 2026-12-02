//! Progress bars: one that shows how far something is, and one that only says something is
//! going on. Use [`progress`] when the share is known, such as a download, and [`busy`] when it
//! is not, such as a world being generated. Say in words beside it what is going on.
//!
//! ```text
//! [=========-------------]   progress: the filled part is the share done
//! [----====--------------]   busy: a quarter of the track sweeps from end to end
//! ```

use bevy::prelude::*;

use super::shape::{Radius, round};
use crate::settings::{Persistent, Settings};
use crate::ui::theme;

/// Share of the track the sweeping part of a busy bar covers, in percent.
pub const SWEEP: f32 = 25.0;

/// A progress bar and the share done, 0 to 1. Write it and the bar follows.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Progress(pub f32);

/// Marks a bar that sweeps while something of unknown length goes on.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Busy;

/// Marks the filled part of a progress bar or the sweeping part of a busy one.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ProgressFill;

/// The track of a bar, as wide as its holder, with its filled part `wide` percent of it.
fn track(wide: f32) -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(theme::S2),
        flex_shrink: 0.0,
        border_radius: round(Radius::Pill),
        ..default()
    };
    let fill = Node {
        position_type: PositionType::Absolute,
        left: percent(0),
        width: percent(wide),
        height: percent(100),
        border_radius: round(Radius::Pill),
        ..default()
    };
    (
        node,
        BackgroundColor(theme::HAIRLINE),
        children![(ProgressFill, fill, BackgroundColor(theme::TEXT))],
    )
}

/// A progress bar filled to `share`, 0 to 1, as wide as its holder.
pub fn progress(share: f32) -> impl Bundle {
    let share = share.clamp(0.0, 1.0);
    (Progress(share), track(share * 100.0))
}

/// A bar that sweeps from end to end while something goes on, as wide as its holder. With
/// reduced motion it stands still in the middle.
pub fn busy() -> impl Bundle {
    (Busy, track(SWEEP))
}

/// Returns the left edge, in percent of the track, of the sweeping part at `seconds`.
pub fn sweep_offset(seconds: f32) -> f32 {
    (100.0 - SWEEP) * (0.5 - 0.5 * (seconds * 2.4).cos())
}

/// Sizes the filled part of every progress bar whose share changed.
pub(in crate::ui) fn show(
    bars: Query<(&Progress, &Children), Changed<Progress>>,
    mut fills: Query<&mut Node, With<ProgressFill>>,
) {
    for (progress, children) in &bars {
        for child in children {
            if let Ok(mut node) = fills.get_mut(*child) {
                node.width = percent(progress.0.clamp(0.0, 1.0) * 100.0);
            }
        }
    }
}

/// Slides the sweeping part of every busy bar back and forth, or holds it in the middle when
/// the player asked for less motion.
pub(in crate::ui) fn sweep(
    time: Res<Time>,
    settings: Option<Res<Persistent<Settings>>>,
    bars: Query<&Children, With<Busy>>,
    mut fills: Query<&mut Node, With<ProgressFill>>,
) {
    let still = settings.is_some_and(|settings| settings.gameplay.reduce_motion);
    let left = match still {
        true => (100.0 - SWEEP) * 0.5,
        false => sweep_offset(time.elapsed_secs()),
    };
    for child in bars.iter().flatten() {
        if let Ok(mut node) = fills.get_mut(*child) {
            node.left = percent(left);
        }
    }
}
