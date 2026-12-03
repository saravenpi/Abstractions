//! The cost of the layers of a roar: a voice that grits and screams costs under twice the same
//! voice without them, which is what a voice cost before they existed.

use std::time::Instant;

use super::plan::{Plan, plan};
use super::voice::Throat;
use crate::audio::call::Call;
use crate::audio::dsp::rand::Rand;
use crate::audio::spatial::Spot;
use crate::audio::voice::Heft;
use crate::life::signs::calls::{Cry, Timbre, Voice};

/// Sample rate of the test.
const RATE: f32 = 48_000.0;

/// Returns the threat of a 500 kilogram hunter pushed hard: every layer sounds.
fn roar() -> Plan {
    let call = Call {
        voice: Voice {
            hz: 80.0,
            timbre: Timbre::Growl,
            notes: 3,
            muffled: false,
            formant: 470.0,
            print: 0xE5,
        },
        cry: Cry::Threat,
        one: 3,
        mass: 500.0,
        force: 2,
    };
    plan(&call, &mut Rand::new(1, 0))
}

/// Returns the seconds one voice takes to render three seconds of `plan`, started again each time
/// it ends: the fastest of three runs.
fn spent(plan: Plan) -> f32 {
    (0..3)
        .map(|_| {
            let mut throat = Throat::new(1, RATE, Plan::SILENT);
            let clock = Instant::now();
            let mut sum = 0.0;
            for _ in 0..(3.0 * RATE) as usize {
                if throat.idle() {
                    throat.start(plan, &Spot::FLAT, 0.5);
                }
                sum += throat.frame();
            }
            std::hint::black_box(sum);
            clock.elapsed().as_secs_f32()
        })
        .fold(f32::MAX, f32::min)
}

/// A roar with its grit and its scream costs under twice the same call without them. The measured
/// factor is printed.
#[test]
fn the_layers_cost_under_twice() {
    let full = roar();
    assert!(full.heft.scream > 0.0 && full.heft.grit > 0.0);
    let bare = Plan {
        heft: Heft {
            grit: 0.0,
            scream: 0.0,
            ..full.heft
        },
        ..full
    };
    let (with, without) = (spent(full), spent(bare));
    println!("a roar costs {:.2} times a bare call", with / without);
    assert!(with < 2.0 * without, "{with} s against {without} s");
}
