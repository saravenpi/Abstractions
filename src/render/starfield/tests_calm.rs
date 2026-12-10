//! A star must not flicker faster than the eye can take: the camera's temporal anti-aliasing
//! jitters the picture by a fraction of a pixel every frame, and a star about one pixel wide
//! would blink in step with it, so the shader draws stars through the unjittered projection. The
//! twinkle of the air stays under 3 Hz, the rate above which flashing becomes painful.

const SHADER: &str = include_str!("../starfield.wesl");

/// Stars are placed with the projection that carries no jitter of the anti-aliasing.
#[test]
fn stars_are_placed_without_the_anti_aliasing_jitter() {
    assert!(SHADER.contains("view.unjittered_clip_from_world"));
    assert!(!SHADER.contains("position_world_to_clip"));
}

/// Both waves of the twinkle turn slower than 3 times a second.
#[test]
fn the_twinkle_stays_under_three_hertz() {
    let line = SHADER
        .lines()
        .find(|line| line.starts_with("const TWINKLE_RATE"))
        .expect("the shader declares the twinkle rates");
    let numbers: Vec<f32> = line
        .split(['(', ')', ','])
        .filter_map(|part| part.trim().trim_end_matches(';').parse().ok())
        .collect();
    assert_eq!(numbers.len(), 2, "{line}");
    assert!(numbers.iter().all(|rate| *rate < 3.0), "{line}");
}
