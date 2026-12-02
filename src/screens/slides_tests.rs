//! Tests of the title slideshow as numbers: it advances after the slide time, the two pictures
//! always share the whole view, it wraps after the last, and every picture of the set is a
//! picture of the game, pixel for pixel, that covers the window.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use bevy::math::{UVec2, Vec2};

use super::slides::Slideshow;
use super::title::{SLIDES, cover};
use crate::ui::motion::{LEVEL_FADE, SLIDE, SLIDE_FADE};

/// Seconds of one step of the tests.
const STEP: f32 = 0.25;

/// A picture stays for the slide time, then the next one is shown, and the clock starts again.
#[test]
fn the_slideshow_advances_after_the_slide_time() {
    let mut show = Slideshow::starting(0, 3);
    let steps = (SLIDE / STEP).ceil() as u32;
    for _ in 1..steps {
        show.tick(STEP, 3);
        assert_eq!((show.slide, show.turn), (0, 0), "{}", show.clock);
    }
    assert!(show.fading());
    show.tick(STEP, 3);
    assert_eq!((show.slide, show.turn), (1, 1));
    assert!(
        show.clock < STEP + 1.0e-3 && !show.fading(),
        "{}",
        show.clock
    );
}

/// The shares of the two pictures sum to 1 at every moment, the next one has none before its
/// fade, rises without ever falling during it, and has it all at the end.
#[test]
fn the_two_layers_always_sum_to_one() {
    let mut show = Slideshow::starting(0, 3);
    let mut last = 0.0;
    let mut risen = false;
    while show.turn == 0 {
        let (shown, next) = show.weights();
        assert!((shown + next - 1.0).abs() < 1.0e-6, "{shown} {next}");
        assert!((0.0..=1.0).contains(&next) && next >= last, "{next} {last}");
        assert_eq!(
            next > 0.0,
            show.clock > SLIDE - SLIDE_FADE,
            "{}",
            show.clock
        );
        (last, risen) = (next, risen || next > 0.5);
        show.tick(0.01, 3);
    }
    assert!(risen && last > 0.98, "{last}");
    assert_eq!(show.weights(), (1.0, 0.0));
}

/// After the last picture comes the first, whatever picture the seed opened on, and a set of
/// one picture shows it again.
#[test]
fn the_slideshow_wraps_after_the_last() {
    for seed in 0..7_u64 {
        let mut show = Slideshow::starting(seed, 3);
        assert_eq!(show.slide, (seed % 3) as usize);
        let mut seen = vec![show.slide];
        for _ in 0..3 {
            show.tick(SLIDE, 3);
            seen.push(show.slide);
        }
        let first = seen[0];
        assert_eq!(seen, [first, (first + 1) % 3, (first + 2) % 3, first]);
    }
    let mut alone = Slideshow::starting(5, 1);
    alone.tick(SLIDE, 1);
    assert_eq!((alone.slide, alone.next(1), alone.turn), (0, 0, 1));
}

/// Every file of the set is read as a picture at least as wide as a 16 by 9 window, with the
/// 360 rows the game drew it in and no more, and stays small in the binary. So one pixel of the
/// file is one pixel of the game and none is shipped for nothing.
#[test]
fn every_slide_is_a_picture_of_the_game_pixel_for_pixel() {
    for (index, file) in SLIDES.into_iter().enumerate() {
        let (kind, formats) = (ImageType::Extension("png"), CompressedImageFormats::NONE);
        let (sampler, usage) = (ImageSampler::nearest(), RenderAssetUsages::RENDER_WORLD);
        let read = Image::from_buffer(file, kind, formats, true, sampler, usage);
        let size = read.map(|image| image.size()).unwrap_or(UVec2::ZERO);
        assert_eq!(size.y, 360, "slide {index} is {size}");
        assert!(size.x * 9 >= size.y * 16, "slide {index} is {size}");
        assert!(
            file.len() <= 96 * 1024,
            "slide {index}: {} bytes",
            file.len()
        );
    }
}

/// With "Reduce motion" the fade is short, and the two pictures still share the whole view.
#[test]
fn reduced_motion_shortens_the_fade() {
    let mut show = Slideshow::starting(0, 3);
    show.calm = true;
    while show.turn < 2 {
        let (shown, next) = show.weights();
        assert!((shown + next - 1.0).abs() < 1.0e-6, "{shown} {next}");
        assert_eq!(
            next > 0.0,
            show.clock > SLIDE - LEVEL_FADE,
            "{}",
            show.clock
        );
        assert_eq!(show.fading(), show.clock >= SLIDE - LEVEL_FADE);
        show.tick(0.01, 3);
    }
    assert!(show.calm && show.slide == 2);
}

/// A picture of either shape of the set covers every window the title tests check and more,
/// and keeps its shape: it is never stretched.
#[test]
fn every_slide_covers_every_window() {
    let sizes = [
        Vec2::new(1920.0, 600.0),
        Vec2::new(800.0, 1000.0),
        Vec2::new(1000.0, 500.0),
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(3440.0, 1440.0),
        Vec2::new(3840.0, 2160.0),
    ];
    for (size, aspect) in sizes
        .into_iter()
        .flat_map(|s| [(s, 16.0 / 9.0), (s, 860.0 / 360.0)])
    {
        let (shown, corner) = cover(size, aspect);
        let far = corner + shown;
        assert!(
            (shown.x / shown.y - aspect).abs() < 1.0e-3,
            "{size} {shown}"
        );
        assert!(corner.x <= 1.0e-3 && corner.y <= 1.0e-3, "{size} {corner}");
        assert!(far.x >= size.x - 1.0e-3 && far.y >= size.y - 1.0e-3);
    }
}
