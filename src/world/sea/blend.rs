//! The hand-over of the sea: how much of the near sea is drawn as the open sea alone, the look the flat
//! sea of the terrain has beyond it.
//!
//! The near sea and the flat sea of the terrain share one look of deep water, `offing.wesl`. Close to the
//! camera the near sea adds its waves, its shallows, its foam and its glints to it. With distance it drops
//! them and is the open sea alone before it fades out, so the terrain takes over with the very colour the
//! near sea ends in, from the ground and from the air alike. `water.wesl` reads these numbers.

use bevy::math::Vec4;

use super::follow::HANDOVER;

/// Share of [`HANDOVER`] at which the near sea starts to drop its detail with distance.
pub const TURN_START: f32 = 0.5;

/// Share of [`HANDOVER`] at which the near sea is the open sea alone, and starts to fade out (`HAND_SOFT`
/// in `water.wesl`).
pub const TURN_END: f32 = 0.83;

/// Hermite interpolation of `x` between `a` and `b`, clamped to 0..1, as `smoothstep` in a shader.
#[cfg(test)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the share of the open sea alone in the near sea `distance` metres from the camera: none close
/// by, all of it where the near sea fades out. It replays `afar` of `water.wesl`, which draws it.
#[cfg(test)]
pub fn afar(distance: f32) -> f32 {
    smooth(HANDOVER * TURN_START, HANDOVER * TURN_END, distance)
}

/// Returns the numbers of the hand-over as the shader reads them: the distances between which the near
/// sea drops its detail. The last two are left for the center of the wide floor map.
pub fn packed() -> Vec4 {
    Vec4::new(HANDOVER * TURN_START, HANDOVER * TURN_END, 0.0, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Close by the near sea keeps all its detail, and it is the open sea alone before it starts to fade
    /// out. The share never drops as the sea gets farther.
    #[test]
    fn the_near_sea_is_the_open_sea_where_it_fades_out() {
        assert_eq!(afar(0.0), 0.0);
        assert_eq!(afar(HANDOVER * TURN_START), 0.0);
        assert_eq!(afar(HANDOVER * TURN_END), 1.0);
        assert_eq!(afar(HANDOVER), 1.0);
        let shares: Vec<f32> = (0..=100).map(|step| afar(step as f32 * 16.0)).collect();
        assert!(shares.windows(2).all(|pair| pair[1] >= pair[0]));
        assert!(afar(900.0) > 0.0 && afar(900.0) < 1.0);
    }

    /// The height of the camera turns nothing: the open sea is one look from the ground and from the air,
    /// so the shader turns the sea with distance alone and lights no copy of the flat sea of its own.
    #[test]
    fn the_height_of_the_camera_turns_nothing() {
        let shader = include_str!("water.wesl");
        assert!(
            shader.contains("return smoothstep(water.blend.x, water.blend.y, length(to_eye));")
        );
        assert!(!shader.contains("coarse_sea") && !shader.contains("apply_pbr_lighting"));
    }

    /// The shader gets the same numbers the rule is written with.
    #[test]
    fn the_shader_reads_the_numbers_of_the_rule() {
        let p = packed();
        assert_eq!((p.x, p.y), (HANDOVER * TURN_START, HANDOVER * TURN_END));
        assert!(p.x < p.y && p.y < HANDOVER);
        assert_eq!((p.z, p.w), (0.0, 0.0));
    }
}
