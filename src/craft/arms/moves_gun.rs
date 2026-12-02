//! Movesets of the guns: hip and aimed fire on the cycle of each chassis, a reload split into
//! out, in and ready, and the draw that raises the gun or draws the bow and charges the beam. The
//! numbers are the cadence, reload and charge of each kind's gun stats.

use super::moves::{Move, go};

/// Returns the moves of a gun: hip fire and aimed fire every `cycle` seconds, a reload of
/// `reload` seconds, and the draw: raising the gun, or drawing the bow and charging the beam over
/// `charge` seconds.
const fn fired(cycle: f32, reload: f32, charge: f32) -> [Move; 4] {
    let shot = [0.03, 0.02, cycle - 0.05];
    [
        go("hip fire", shot, false),
        go("aimed fire", shot, false),
        go(
            "reload",
            [reload * 0.25, reload * 0.5, reload * 0.25],
            false,
        ),
        go(
            "draw",
            [if charge > 0.0 { charge } else { 0.03 }, 0.02, cycle],
            true,
        ),
    ]
}

/// Pistol: its cycle, reload and draw, from its gun stats.
pub(super) const PISTOL: [Move; 4] = fired(0.45, 1.3, 0.0);

/// Rifle: its cycle, reload and draw, from its gun stats.
pub(super) const RIFLE: [Move; 4] = fired(0.55, 1.9, 0.0);

/// Shotgun: its cycle, reload and draw, from its gun stats.
pub(super) const SHOTGUN: [Move; 4] = fired(0.35, 2.2, 0.0);

/// Burst carbine: its cycle, reload and draw, from its gun stats.
pub(super) const CARBINE: [Move; 4] = fired(0.5, 2.0, 0.0);

/// Charge beam: its cycle, reload and draw, from its gun stats.
pub(super) const BEAM: [Move; 4] = fired(0.8, 2.4, 1.2);

/// Launcher: its cycle, reload and draw, from its gun stats.
pub(super) const LAUNCHER: [Move; 4] = fired(1.0, 2.6, 0.0);

/// Bow: its cycle, reload and draw, from its gun stats.
pub(super) const BOW: [Move; 4] = fired(0.3, 0.6, 0.9);
