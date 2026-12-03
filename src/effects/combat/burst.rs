//! The marks at the point of a blow: the star of spikes, the three slashes of claws, and the flash
//! over the picture; its sparks are streaks of the soft sheet, see `spark`. Bold, few and short, so
//! they read on a 540-row picture with banded colours.

use std::f32::consts::TAU;

use super::fx::Effect;
use super::shape::{Quad, View, band, curve, least, rgba};
use super::tune::{FLASH_AT, SPIKE_WIDTH};
use crate::condition::luck;

/// Draws the star of `spikes` of `effect`: long and short spikes in turn, turned by its roll, in
/// the plane of the picture. Returns the quads written.
pub fn star(effect: &Effect, view: &View, spikes: u8, out: &mut [Quad]) -> usize {
    let (grow, fade) = curve(effect.share());
    let size = effect.spec.size.max(least(view, effect.at));
    let spin = luck(effect.seed) * TAU;
    let count = usize::from(spikes).min(out.len());
    let facing = view.eye - effect.at;
    let colour = effect.spec.colour;
    for (i, quad) in out.iter_mut().take(count).enumerate() {
        let angle = spin + TAU * i as f32 / count as f32;
        let way = view.right * angle.cos() + view.up * angle.sin();
        let long = if i % 2 == 0 { 1.0 } else { 0.55 };
        let long = long * (0.8 + 0.4 * luck(effect.seed ^ (i as u32 * 77 + 1)));
        let tip = effect.at + way * size * long * grow;
        *quad = Quad {
            corners: band(effect.at, tip, (size * SPIKE_WIDTH * fade, 0.0), facing),
            base: rgba(colour, fade),
            tip: rgba(colour * 0.7, 0.6 * fade),
        };
    }
    count
}

/// Draws the three slashes of claws of `effect`: parallel, on a diagonal its roll picks, wiped across
/// the contact in the first quarter of its life. Returns the quads written.
pub fn rake(effect: &Effect, view: &View, out: &mut [Quad]) -> usize {
    let (grow, fade) = curve(effect.share());
    let size = effect.spec.size.max(least(view, effect.at));
    let angle = (0.15 + 0.2 * luck(effect.seed)) * TAU;
    let way = view.right * angle.cos() + view.up * angle.sin();
    let side = view.up * angle.cos() - view.right * angle.sin();
    let facing = view.eye - effect.at;
    let n = 3.min(out.len());
    for (i, quad) in out.iter_mut().take(n).enumerate() {
        let from = effect.at - way * size + side * (i as f32 - 1.0) * size * 0.35;
        let to = from + way * 2.0 * size * grow;
        *quad = Quad {
            corners: band(from, to, (0.05 * size * fade, 0.14 * size * fade), facing),
            base: rgba(effect.spec.colour, 0.5 * fade),
            tip: rgba(effect.spec.colour, fade),
        };
    }
    n
}

/// Draws the flash of `effect` over the whole picture: one quad just in front of the eye, its
/// opacity falling from the peak its size gives to nothing. Returns the quads written.
pub fn flash(effect: &Effect, view: &View, out: &mut [Quad]) -> usize {
    let Some(quad) = out.first_mut() else {
        return 0;
    };
    let (depth, half) = FLASH_AT;
    let centre = view.eye + view.ahead * depth;
    let (r, u) = (view.right * half, view.up * half);
    let colour = rgba(
        effect.spec.colour,
        effect.spec.size * (1.0 - effect.share()),
    );
    *quad = Quad {
        corners: [
            centre - r - u,
            centre + r - u,
            centre + r + u,
            centre - r + u,
        ],
        base: colour,
        tip: colour,
    };
    1
}
