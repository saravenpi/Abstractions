//! The three attacks of the largest animal of a planet: what each is called, what body it needs, how
//! long it winds up, strikes and rests, and the gesture the body makes, which the player reads it
//! from. The times come from the size of the body and the gravity, as the gaits do.

use std::f32::consts::{PI, TAU};

use super::anatomy::mouth;
use super::brace::{shaped, spans};
use super::fight::tune::{BIG_WIND, BOSS_REST, BOSS_WIND};
use super::kinds::Kind;
use super::limbs::Broken;
use super::timing::wind;
use super::tune::{CHARGE, CHARGE_RUN, FALL, GRIP, HEAD_DOWN, REAR, SCRAPE, SPIT, STOMP, SWELL};
use crate::fauna::motion::brace::Brace;
use crate::life::Species;
use crate::life::body::Locomotion;

/// An attack only the largest animal of a planet makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BossSpecial {
    /// It rears, then drops on its forefeet: the feet strike what is under them as they come down, and
    /// a ring of dust runs out over the ground from where they land.
    Stomp,
    /// It lowers its head and scrapes a forefoot, then runs head first, turning only as fast as its
    /// feet grip, and strikes what its head, its horns or its chest run into.
    Charge,
    /// It draws a breath, its chest swelling, then throws its head and spits: each glob flies on an
    /// arc and strikes only what it touches.
    Spit,
}

/// The three spans of one attack, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Beat {
    /// The wind-up, in which the body prepares and nothing is harmed.
    pub wind: f32,
    /// The strike, the only span in which the body harms.
    pub strike: f32,
    /// The rest after it, in which the animal stands open.
    pub rest: f32,
}

impl Beat {
    /// Returns true `t` seconds into the attack while it strikes.
    pub fn striking(&self, t: f32) -> bool {
        t >= self.wind && t < self.wind + self.strike
    }

    /// Returns the seconds the whole attack lasts.
    pub fn length(&self) -> f32 {
        self.wind + self.strike + self.rest
    }
}

/// Returns how high one forefoot is lifted and how far ahead it is, as shares of the leg, `t` seconds
/// into a wind-up of `wind` seconds: it reaches ahead, comes down and drags back [`SCRAPE`] times.
fn scrape(t: f32, wind: f32) -> (f32, f32) {
    let turn = ((t / wind.max(1e-3)).clamp(0.0, 1.0) * SCRAPE.2).fract();
    let lift = (PI * turn).sin();
    (SCRAPE.0 * lift * lift, 0.5 * SCRAPE.1 * (TAU * turn).sin())
}

/// Returns the brace of a charge `t` seconds into `beat`, wound up and thrown as `spans`, by a body
/// `length` metres long: the head goes down and one forefoot scrapes in the wind-up, and the head
/// stays down for the whole run.
fn charging(beat: &Beat, t: f32, spans: (f32, f32), length: f32) -> Brace {
    let ducked = shaped(Kind::Charge, spans, length);
    let (lift, claw) = if t < beat.wind {
        scrape(t, beat.wind)
    } else {
        (0.0, 0.0)
    };
    let neck = if beat.striking(t) {
        -HEAD_DOWN
    } else {
        ducked.neck
    };
    Brace {
        lift,
        claw,
        only: i8::from(lift > 0.0 || claw != 0.0),
        neck,
        ..ducked
    }
}

impl BossSpecial {
    /// Returns the plain name of the attack, as the bar shows it while the animal winds up.
    pub fn label(self) -> &'static str {
        match self {
            BossSpecial::Stomp => "Stomp",
            BossSpecial::Charge => "Charge",
            BossSpecial::Spit => "Spit",
        }
    }

    /// Returns true when the body of `species`, its parts broken as `broken`, can make the attack: a
    /// stomp needs front legs to rear on, a charge legs to run on, and a spit a mouth.
    pub fn can(self, species: &Species, broken: Broken) -> bool {
        let body = &species.body;
        let walks = body.locomotion == Locomotion::Walk && broken.lame(body) == 0.0;
        match self {
            BossSpecial::Stomp => walks && body.legs.iter().any(|leg| leg.rank == 0),
            BossSpecial::Charge => walks,
            BossSpecial::Spit => mouth(body, broken),
        }
    }

    /// Returns the spans of the attack for a body of `species` under `gravity`, at the Normal level of
    /// the "Combat" setting. Each wind-up is a share of the wind-up of its size ([`wind`]) held within
    /// [`BOSS_WIND`]: a player reads it and must answer at once; only the stomp, its one big attack,
    /// may take up to [`BIG_WIND`]. Each rest is a share of that wind-up held within [`BOSS_REST`]:
    /// the opening a player punishes. The strike of a stomp is the fall of its reared front, the strike
    /// of a charge the run of [`CHARGE_RUN`] body lengths, and the rest of a charge is at least the time
    /// its feet take to stop it.
    pub fn beat(self, species: &Species, gravity: f32) -> Beat {
        let (length, g) = (species.body.length, gravity.max(1e-3));
        let body = wind(length, g);
        let base = body.clamp(BOSS_WIND.0, BOSS_WIND.1);
        let open = body.clamp(BOSS_REST.0, BOSS_REST.1);
        let top = super::fight::top(species, g).max(0.1);
        let (wind, strike, rest) = match self {
            BossSpecial::Stomp => {
                let fall = (length * REAR[0].sin() / g).sqrt();
                (
                    (STOMP.0 * base).min(BIG_WIND),
                    fall.clamp(FALL.0, FALL.1),
                    STOMP.1 * open,
                )
            }
            BossSpecial::Charge => {
                let run = (CHARGE_RUN.0 * length / top).clamp(CHARGE_RUN.1, CHARGE_RUN.2);
                let stop = top / (GRIP * g);
                (
                    (CHARGE.0 * base).min(BOSS_WIND.1),
                    run,
                    (CHARGE.1 * open).max(stop),
                )
            }
            BossSpecial::Spit => (
                (SPIT.0 * base).min(BOSS_WIND.1),
                SPIT.1 * base,
                SPIT.2 * open,
            ),
        };
        Beat { wind, strike, rest }
    }

    /// Returns how the body, `length` metres long, holds itself `t` seconds into `beat`: it rears and
    /// drops on its forefeet for a stomp, lowers its head and scrapes for a charge, and for a spit
    /// lifts its head, opens its mouth and swells its chest, then throws the head out.
    pub fn brace(self, beat: &Beat, t: f32, length: f32) -> Brace {
        let (load, thrown) = spans(t, (beat.wind, beat.strike, beat.rest));
        match self {
            BossSpecial::Stomp => shaped(Kind::Trample, (load, thrown), length),
            BossSpecial::Charge => charging(beat, t, (load, thrown), length),
            BossSpecial::Spit => {
                let drawn = shaped(Kind::Lunge, (load, thrown), length);
                Brace {
                    gape: load.max(thrown),
                    swell: SWELL * load,
                    pitch: drawn.pitch + REAR[1] * load,
                    ..drawn
                }
            }
        }
    }
}
