//! The beats of a reload, shared by the hands in third person and the gun in first person: the
//! weapon comes in, the free hand fetches a load from the belt, seats it in the well with a shove,
//! and both go back.

/// The shares of a reload at which the free hand is at the belt, reaches the well, and leaves it.
pub const BEATS: [f32; 3] = [0.3, 0.6, 0.82];

/// Returns `k` eased in and out, from 0 to 1.
pub(super) fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Returns how far a weapon is brought in when a reload is `r` of the way through, 0 to 1: in over
/// the first fifth, held while the load seats, and back as the free hand leaves the well.
pub fn brought(r: f32) -> f32 {
    smooth(5.0 * r) * smooth((1.0 - r) / (1.0 - BEATS[2]))
}

/// Returns the shove of the load seating when a reload is `r` of the way through, -1 to 1: from
/// the moment the free hand reaches the well, a small lift, then the shove down, over the rest of
/// the time it rests there.
pub fn seating(r: f32) -> f32 {
    let k = (r - BEATS[1]) / (BEATS[2] - BEATS[1]);
    match (0.0..1.0).contains(&k) {
        true => -(std::f32::consts::TAU * k).sin(),
        false => 0.0,
    }
}

/// Returns how far off the straight line the free hand swings on its way from the belt to the
/// well when a reload is `r` of the way through, 0 to 1.
pub fn arc(r: f32) -> f32 {
    let k = (r - BEATS[0]) / (BEATS[1] - BEATS[0]);
    match (0.0..1.0).contains(&k) {
        true => (std::f32::consts::PI * k).sin(),
        false => 0.0,
    }
}
