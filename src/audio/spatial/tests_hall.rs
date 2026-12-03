//! Tests of the hall of the habitat: its first reflections come back at the delays of its walls, its
//! tail rings for the time Sabine's law gives, its walls muffle the open air with the door shut, less
//! with it open and not at all outdoors, and it all costs far under real time.

use std::time::Instant;

use super::room::Room;
use super::rooms::{Place, Rooms};
use super::shape::Shape;
use super::tune::{ABSORB, STEP};
use crate::audio::dsp::rand::Noise;
use crate::home::HALL;

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Speed of sound of the tests, metres per second: dry air at 20 degrees.
const SOUND: f32 = 343.0;

/// Each wall of the hall sends one reflection at twice its distance from ears in the middle of the
/// hall over the speed of sound, and the room answers a click first at the nearest, the ceiling.
#[test]
fn the_hall_reflects_off_its_walls_at_their_delays() {
    let shape = Shape::hall(HALL, STEP.0, SOUND);
    let paths = [
        HALL.x,
        HALL.x,
        HALL.z,
        HALL.z,
        2.0 * STEP.0,
        2.0 * (HALL.y - STEP.0),
    ];
    for ((ms, gain, _), path) in shape.taps.into_iter().zip(paths) {
        assert!(
            (ms - 1000.0 * path / SOUND).abs() < 1.0e-3,
            "{ms} ms for {path} m"
        );
        assert!(gain > 0.0 && gain < 1.0);
    }
    let mut room = Room::new(RATE, &shape);
    let heard: Vec<f32> = (0..(1.0 * RATE) as usize)
        .map(|i| {
            let [left, right] = room.frame(if i == 0 { 1.0 } else { 0.0 });
            left.abs().max(right.abs())
        })
        .collect();
    let first = heard.iter().position(|x| *x > 1.0e-4).expect("it reflects") as f32;
    let ceiling = 2.0 * (HALL.y - STEP.0) / SOUND * RATE;
    assert!(
        (first - ceiling).abs() <= 2.0,
        "first at {first} samples, ceiling at {ceiling}"
    );
}

/// The tail of the hall dies in the time Sabine's law gives a hard room of its size, between 0.3 and
/// 0.5 seconds. Measured as a room is, by cutting a steady noise: half that time after the cut it
/// still rings, 15 to 48 dB down (30 by the law, faster in the highs the walls damp), and 1.4 times
/// that time after it, it is more than 60 dB down.
#[test]
fn the_hall_rings_as_long_as_sabine_says() {
    let shape = Shape::hall(HALL, STEP.0, SOUND);
    let volume = HALL.x * HALL.y * HALL.z;
    let surface = 2.0 * (HALL.x * HALL.y + HALL.y * HALL.z + HALL.z * HALL.x);
    let sabine = 0.161 * volume / (surface * ABSORB);
    assert!(
        (shape.decay - sabine).abs() < 0.01,
        "{} against {sabine}",
        shape.decay
    );
    assert!((0.3..=0.5).contains(&shape.decay), "{}", shape.decay);
    let (mut room, mut noise) = (Room::new(RATE, &shape), Noise::new(3));
    let heard: Vec<f32> = (0..(2.0 * RATE) as usize)
        .map(|i| room.frame(if i < RATE as usize { noise.tick() } else { 0.0 })[0])
        .collect();
    let level = |after: f32| {
        let from = ((1.0 + after) * RATE) as usize;
        let window = &heard[from..from + (0.02 * RATE) as usize];
        (window.iter().map(|x| x * x).sum::<f32>() / window.len() as f32).sqrt()
    };
    let db = |after: f32| 20.0 * (level(after) / level(0.0)).log10();
    let half = db(0.5 * shape.decay);
    assert!(
        (-48.0..=-15.0).contains(&half),
        "{half} dB at half the decay"
    );
    assert!(
        db(1.4 * shape.decay) < -60.0,
        "{} dB",
        db(1.4 * shape.decay)
    );
}

/// Returns the level of two seconds of loud noise as the open air, heard from `place`, after a
/// second to settle.
fn through(place: Place) -> f32 {
    let mut rooms = Rooms::new(RATE, SOUND);
    let mut noise = Noise::new(9);
    let mut sum = 0.0;
    for i in 0..(3.0 * RATE) as usize {
        let x = 0.2 * noise.tick();
        let [left, _] = rooms.frame(([x, x], [0.0; 2]), 0.0, place);
        sum += if i as f32 > RATE { left * left } else { 0.0 };
    }
    (sum / (2.0 * RATE)).sqrt()
}

/// Outdoors the open air is heard as it is; indoors with the door shut it is at least 12 dB down,
/// and with the door open beside the ears it comes back within a few decibels of the open air.
#[test]
fn the_walls_muffle_the_open_air() {
    let open = through(Place::default());
    let shut = through(Place {
        indoors: 1.0,
        ..Place::default()
    });
    let door = through(Place {
        indoors: 1.0,
        leak: 0.7,
        ..Place::default()
    });
    let db = |level: f32| 20.0 * (level / open).log10();
    assert!(db(shut) < -12.0, "shut walls: {} dB", db(shut));
    assert!(
        db(door) > db(shut) + 6.0 && db(door) < 0.0,
        "open door: {} dB",
        db(door)
    );
    let mut rooms = Rooms::new(RATE, SOUND);
    for x in [0.3, -0.1, 0.25, 0.0] {
        assert_eq!(
            rooms.frame(([x, -x], [0.0; 2]), 0.0, Place::default()),
            [x, -x]
        );
    }
}

/// The rooms render the cabin, the hall and the walls at least ten times faster than real time
/// in a test build. The factor is printed.
#[test]
fn the_rooms_cost_little() {
    let mut rooms = Rooms::new(RATE, SOUND);
    let place = Place {
        indoors: 1.0,
        leak: 0.3,
        ..Place::default()
    };
    let seconds = 4.0;
    let clock = Instant::now();
    let mut sum = 0.0;
    for i in 0..(seconds * RATE) as usize {
        let x = if i % 4800 == 0 { 0.5 } else { 0.0 };
        sum += rooms.frame(([x, x], [x, 0.0]), x, place)[0];
    }
    std::hint::black_box(sum);
    let spent = clock.elapsed().as_secs_f32();
    println!("rooms: {:.0} times real time", seconds / spent);
    assert!(spent < seconds / 10.0, "{spent} s for {seconds} s of sound");
}
