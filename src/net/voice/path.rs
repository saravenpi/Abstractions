//! The way a radio call takes through a star system: straight from the speaker to the listener
//! when nothing stands between them and the link holds, else through one relay, a ship or the
//! base, that sees both ends. Every planet, moon and the star block the line, the ground the two
//! stand on included: past the radio horizon of their antennas the curve of the world cuts it.

use bevy::math::DVec3;

use super::link::{Kit, relayed, snr};
use super::tune::{ANTENNA, SNR_LOST};

/// A radio somewhere in the frame of the star: where it is and what carries it.
pub type End = (DVec3, Kit);

/// Returns true when no sphere of `spheres`, each a centre and a radius in metres, lies across
/// the line from `a` to `b`. A sphere an end stands on or under counts from [`ANTENNA`] under that
/// end, so an antenna sees as far as its height over the ground lets it.
pub fn clear(a: DVec3, b: DVec3, spheres: &[(DVec3, f64)]) -> bool {
    let line = b - a;
    let span = line.length_squared();
    spheres.iter().all(|&(centre, radius)| {
        let low = radius
            .min(a.distance(centre) - ANTENNA)
            .min(b.distance(centre) - ANTENNA);
        let low = low.max(0.0);
        let along = match span > 0.0 {
            true => ((centre - a).dot(line) / span).clamp(0.0, 1.0),
            false => 0.0,
        };
        (a + line * along).distance_squared(centre) >= low * low
    })
}

/// Returns the signal to noise ratio and the metres of the best way from `from` to `to`: the
/// straight line, or one of `relays` that sees both, or nothing when no way keeps the voice.
pub fn path(from: End, to: End, relays: &[End], spheres: &[(DVec3, f64)]) -> Option<(f64, f64)> {
    let hop = |a: End, b: End| {
        let metres = a.0.distance(b.0);
        clear(a.0, b.0, spheres).then(|| (snr(a.1, b.1, metres), metres))
    };
    let through = relays.iter().filter_map(|&relay| {
        let ((up, near), (down, far)) = (hop(from, relay)?, hop(relay, to)?);
        Some((relayed(up, down), near + far))
    });
    let ways = hop(from, to).into_iter().chain(through);
    let best = ways.max_by(|a, b| a.0.total_cmp(&b.0));
    best.filter(|(ratio, _)| *ratio >= SNR_LOST)
}
