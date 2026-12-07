//! Tests of the door of the habitat heard: opening it and closing it each send one sound from the
//! door, timed to the run of its motor; the two sounds differ, the closing ends on the latch, and
//! both cross to the audio thread whole.

use bevy::prelude::*;

use super::RATE;
use crate::audio::cue::AudioCue;
use crate::audio::cues::Pool;
use crate::audio::cues::door::blips;
use crate::audio::door::{motion, slides};
use crate::audio::spatial::{Listener, Origin, Sound, Spot};
use crate::home::{Door, Walls};

/// Ears in the hall of a habitat whose floor is centred on the render origin.
fn ears() -> Listener {
    Listener {
        at: Vec3::new(1.5, 1.7, 2.0),
        walls: Some(Walls {
            origin: Vec3::ZERO,
            turn: Quat::IDENTITY,
            open: 0.0,
        }),
        ..Listener::default()
    }
}

/// Returns an app that runs the sound of the door over `door`, heard by [`ears`].
fn app(door: Door) -> App {
    let mut app = App::new();
    app.add_message::<Sound>()
        .insert_resource(ears())
        .insert_resource(door)
        .add_systems(Update, slides.run_if(resource_exists_and_changed::<Door>));
    app
}

/// Returns the sounds the last update of `app` sent.
fn sent(app: &App) -> Vec<Sound> {
    let all = app.world().resource::<Messages<Sound>>();
    all.iter_current_update_messages().copied().collect()
}

/// Returns the door cue of the one sound `app` sent this update, with where it came from.
fn one(app: &App) -> (bool, f32, Vec3) {
    let heard = sent(app);
    let [sound] = heard.as_slice() else {
        panic!("one sound of the door, got {heard:?}");
    };
    let (AudioCue::Door { open, run }, Origin::At(at, _)) = (sound.cue, sound.from) else {
        panic!("a door from a point, got {sound:?}");
    };
    (open, run, at)
}

/// Asking the shut door open sends one opening, timed to the whole run of the motor, from its
/// doorway; the next frames, while it slides, send nothing more. Asking the open door shut sends
/// one closing just as long. A door at rest sends nothing.
#[test]
fn opening_and_closing_the_door_each_sound_once() {
    let mut app = app(Door::default());
    app.update();
    assert!(sent(&app).is_empty(), "a shut door at rest is silent");
    app.world_mut().resource_mut::<Door>().open = true;
    app.update();
    let (open, run, at) = one(&app);
    let (_, full) = motion(&Door {
        open: true,
        ..Door::default()
    })
    .expect("a shut door asked open moves");
    assert!(open && (run - full).abs() < 1.0e-3, "{run} {full}");
    assert!(at.distance(Vec3::new(1.5, 1.1, 4.375)) < 1.0e-3, "{at}");
    app.world_mut().resource_mut::<Door>().phase = 0.3;
    app.update();
    assert!(sent(&app).is_empty(), "a sliding door plays once");
    *app.world_mut().resource_mut::<Door>() = Door {
        open: false,
        held: false,
        phase: 1.0,
    };
    app.update();
    let (open, run, _) = one(&app);
    assert!(!open && (run - full).abs() < 1.0e-3, "{run} {full}");
}

/// A door asked shut while a body stands in its doorway stays still and silent, and plays its
/// closing as the doorway clears.
#[test]
fn a_held_door_closes_once_the_doorway_clears() {
    let mut app = app(Door {
        open: false,
        held: true,
        phase: 1.0,
    });
    app.update();
    assert!(sent(&app).is_empty());
    app.world_mut().resource_mut::<Door>().held = false;
    app.update();
    assert!(!one(&app).0);
}

/// Returns the energy the door makes, opening when `open` with a motor that runs `run` seconds, in
/// each of two spans of seconds that follow each other, heard flat.
fn render(open: bool, run: f32, spans: [f32; 2]) -> [f64; 2] {
    let mut pool = Pool::new(RATE);
    pool.play(AudioCue::Door { open, run }, &Spot::FLAT);
    spans.map(|seconds| {
        (0..(seconds * RATE) as usize)
            .map(|_| pool.frame())
            .map(|[l, r]| f64::from(l * l + r * r))
            .sum()
    })
}

/// The opening and the closing are not the same sound, and both are heard. The closing lands on
/// its thud and latch as the motor stops; the opening has no latch, so it is quieter just after.
/// Both cross to the audio thread with their run kept to the millisecond.
#[test]
fn the_door_opens_and_closes_with_different_sounds() {
    let run = 1.5;
    assert_ne!(blips(true, run), blips(false, run));
    let [open_run, open_end] = render(true, run, [run, 0.25]);
    let [shut_run, shut_end] = render(false, run, [run, 0.25]);
    assert!(
        open_run > 1.0e-3 && shut_run > 1.0e-3,
        "{open_run} {shut_run}"
    );
    assert!(shut_end > 2.0 * open_end, "{shut_end} {open_end}");
    for open in [true, false] {
        let cue = AudioCue::Door { open, run };
        assert_eq!(AudioCue::decode(cue.encode()), Some(cue));
    }
}
