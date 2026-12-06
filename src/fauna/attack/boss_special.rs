//! The attacks of the largest animal of a planet: what each is called, what body it needs, how long it
//! winds up, strikes and rests, and the gesture the body makes, which the player reads it from. The
//! times come from the size of the body and the gravity, as the gaits do. The roar, the quake and the
//! pounce run in their own files.

use super::anatomy::mouth;
use super::boss_beat;
use super::boss_pose::{charging, crushing, kicking, stomping};
use super::brace::{shaped, spans};
use super::fight::moves::tune::QUAKE_KG;
use super::kinds::Kind;
use super::kit::airborne;
use super::kit::tune::ECHO;
use super::limbs::Broken;
use super::tune::{REAR, SWELL, TRAMPLE_KG};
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
    /// It throws its head up, then forward with its jaw wide: the blast staggers a robot in a cone
    /// ahead of it, unless a wall or a rock stands between.
    Roar,
    /// It rears higher than for a stomp and drops both forefeet: two rings of dust run out, the second
    /// sooner than the first.
    Quake,
    /// It crouches, then leaps onto where the robot is going and lands on it.
    Pounce,
    /// It rises tall on its legs, then sits down hard: its belly crushes the ground under it, and a
    /// low ring of dust runs out from its edge. Nothing under it is safe; a jump does not lift a robot
    /// clear of a belly.
    Crush,
    /// It shifts its weight forward and bucks its hind legs out to its sides and behind: they strike a
    /// robot standing by its legs, but not one under its belly.
    Kick,
    /// It rears and drives its forefeet into the ground: a line of spikes of rock erupts along the
    /// ground toward where the robot is going, taller than any jump. A step aside lets it pass.
    Rift,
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
    /// Seconds at the end of the strike between its first slam and a second one, 0 for an attack of
    /// one: the second forefoot of a stomp.
    pub echo: f32,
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

impl BossSpecial {
    /// Returns the plain name of the attack, as the bar shows it while the animal winds up.
    pub fn label(self) -> &'static str {
        match self {
            BossSpecial::Stomp => "Stomp",
            BossSpecial::Charge => "Charge",
            BossSpecial::Spit => "Spit",
            BossSpecial::Roar => "Roar",
            BossSpecial::Quake => "Quake",
            BossSpecial::Pounce => "Pounce",
            BossSpecial::Crush => "Crush",
            BossSpecial::Kick => "Kick",
            BossSpecial::Rift => "Rift",
        }
    }

    /// Returns true when the body of `species`, its parts broken as `broken`, can make the attack: a
    /// stomp and a rift need front legs to rear on, a quake those and [`QUAKE_KG`], a charge and a
    /// pounce legs to run and leap on, a kick hind legs, a crush front and hind legs under a body over
    /// [`TRAMPLE_KG`], and a spit and a roar a mouth.
    pub fn can(self, species: &Species, broken: Broken) -> bool {
        let body = &species.body;
        let walks = body.locomotion == Locomotion::Walk && broken.lame(body) == 0.0;
        let fore = walks && body.legs.iter().any(|leg| leg.rank == 0);
        let hind = walks && body.legs.iter().any(|leg| leg.rank > 0);
        match self {
            BossSpecial::Stomp | BossSpecial::Rift => fore,
            BossSpecial::Kick => hind,
            BossSpecial::Crush => fore && hind && species.history.mass > TRAMPLE_KG,
            BossSpecial::Quake => fore && species.history.mass > QUAKE_KG,
            BossSpecial::Charge | BossSpecial::Pounce => walks,
            BossSpecial::Spit | BossSpecial::Roar => mouth(body, broken),
        }
    }

    /// Returns the spans of the attack for a body of `species` under `gravity`, at the Normal level of
    /// the "Combat" setting, from the size of its body (see `super::boss_beat`). A stomp strikes on
    /// through its second slam, [`ECHO`] times the time the robot's jump keeps it off the ground.
    pub fn beat(self, species: &Species, gravity: f32) -> Beat {
        let (wind, strike, rest) = boss_beat::spans(self, species, gravity);
        let echo = if self == BossSpecial::Stomp {
            ECHO * airborne(gravity)
        } else {
            0.0
        };
        Beat {
            wind,
            strike: strike + echo,
            rest,
            echo,
        }
    }

    /// Returns how the body, `length` metres long, holds itself `t` seconds into `beat`: it rears and
    /// drops on its forefeet for a stomp, a quake and a rift, slamming the second forefoot of a stomp
    /// after, lowers its head and scrapes for a charge, rises and sits for a crush, bucks for a kick,
    /// and for a spit lifts its head, opens its mouth and swells its chest, then throws the head out.
    /// A roar holds itself as a spit and a pounce as a bite until their own curves are drawn.
    pub fn brace(self, beat: &Beat, t: f32, length: f32) -> Brace {
        let (load, thrown) = spans(t, (beat.wind, beat.strike, beat.rest));
        match self {
            BossSpecial::Stomp | BossSpecial::Quake | BossSpecial::Rift => {
                stomping(beat, t, length)
            }
            BossSpecial::Roar => BossSpecial::Spit.brace(beat, t, length),
            BossSpecial::Pounce => shaped(Kind::Bite, (load, thrown), length),
            BossSpecial::Crush => crushing((load, thrown), length),
            BossSpecial::Kick => kicking((load, thrown)),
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
