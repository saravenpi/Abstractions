//! Tests of the far cover: a puff smaller than a few pixels draws its expected cover instead of
//! the noise it cannot resolve, so its fade is smooth and it does not blink as the view moves.

use super::puff::{FAR, coverage, far_share};

/// The shader declares the same fade range as the Rust twin.
#[test]
fn the_shader_has_the_same_fade_range() {
    let shader = include_str!("../render/cloud_field.wesl");
    let line = shader
        .lines()
        .find(|line| line.starts_with("const FAR:"))
        .expect("the shader has no FAR");
    assert!(line.contains(&format!("({}, {})", FAR.0, FAR.1)), "{line}");
}

/// A puff of a pixel or less reads its noise in full, one of a pixel many times over draws its
/// cover alone, and the share it takes between them only grows with the footprint.
#[test]
fn far_puffs_fade_from_noise_to_cover_without_a_step() {
    assert_eq!(far_share(FAR.0 / 2.0), 0.0);
    assert_eq!(far_share(FAR.1 * 2.0), 1.0);
    let shares: Vec<f32> = (0..=200).map(|i| far_share(i as f32 * 0.005)).collect();
    assert!(shares.windows(2).all(|pair| pair[0] <= pair[1]));
    assert!(
        shares
            .windows(2)
            .all(|pair| (pair[1] - pair[0]).abs() < 0.06)
    );
}

/// The expected cover of a clear sky is empty, an overcast one is whole, and more cover never
/// draws less of it. Seen from overhead the grazing lift adds nothing.
#[test]
fn the_expected_cover_grows_with_the_cover() {
    assert!(coverage(0.0, 1.0) < 0.01);
    assert!(coverage(1.0, 1.0) > 0.99);
    let levels: Vec<f32> = (0..=10).map(|i| coverage(i as f32 / 10.0, 1.0)).collect();
    assert!(
        levels.windows(2).all(|pair| pair[0] <= pair[1]),
        "{levels:?}"
    );
}
