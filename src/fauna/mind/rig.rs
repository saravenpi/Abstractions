//! The test rig of the mind: one real walking species of the fauna rig's planet, stepped through the
//! real urge of the walk over a ground the test gives as a function, with a round rock when asked.

use bevy::math::{DVec3, Vec2, Vec3, Vec3Swizzles};

use super::Mind;
use super::ring::{SLOTS, way};
use crate::fauna::beast::Beast;
use crate::fauna::fade::Fade;
use crate::fauna::motion::{Detail, Motion};
use crate::fauna::place::Spot;
use crate::fauna::react::{Mood, Temper};
use crate::fauna::rig::{planet, view};
use crate::fauna::senses::Wits;
use crate::fauna::steer::{Aim, Pace};
use crate::fauna::urge::{Minds, Place};
use crate::fauna::want::{Lead, drawn};
use crate::life::Species;
use crate::life::body::Locomotion;
use crate::world::Terrain;
use crate::world::dither::Way;

/// Seconds per step of the rig.
pub const DT: f32 = 1.0 / 30.0;

/// One animal of the rig and what its urge reads.
pub struct Lab {
    /// Its species: the first walking one of the planet of the fauna rig.
    pub species: Species,
    /// The animal.
    pub beast: Beast,
    /// What the minds share.
    pub minds: Minds,
    /// The terrain its chart is read on.
    terrain: Terrain,
    /// Height of the water in its frame.
    pub sea: f32,
    /// Where the nearest robot stands in its frame.
    pub robot: Vec3,
}

/// A round rock of the rig: its middle `(x, z)` and its radius in metres.
pub type Rock = (Vec2, f32);

impl Lab {
    /// Returns the individual `seed` standing at `at` on a ground at height 0 there, facing +X, on a
    /// dry world with the robot beside it.
    pub fn new(seed: u64, at: Vec2) -> Self {
        let (body, globe, life) = planet(true);
        let life = life.expect("the rig's home planet lives");
        let walks = |s: &&Species| drawn(s) && s.body.locomotion == Locomotion::Walk && !s.boss;
        let species = life.species.iter().find(walks).expect("a walker").clone();
        let dir = DVec3::new(0.3, 0.9, 0.2).normalize();
        let (terrain, _, _) = view(&globe, body, dir);
        let start = Vec3::new(at.x, 0.0, at.y);
        let beast = Beast {
            lead: Lead::Herd {
                id: 1,
                slot: seed as u8,
            },
            index: species.id.index,
            spot: Spot::at(dir, globe.radius()),
            motion: Motion::new(&species.body, start, Vec3::X, seed),
            parts: Vec::new(),
            mood: Mood::default(),
            temper: Temper::of(&species),
            wits: Wits {
                mind: Mind::new(seed),
                ..Wits::of(&species)
            },
            fade: Fade::new(Way::In, 0.0),
        };
        Self {
            species,
            beast,
            minds: Minds::default(),
            terrain,
            sea: f32::NEG_INFINITY,
            robot: start + Vec3::Z * 3.0,
        }
    }

    /// Returns where the animal stands, `(x, z)`.
    pub fn at(&self) -> Vec2 {
        self.beast.motion.root.at.xz()
    }

    /// Returns the aim of an animal whose place is `place`, in a herd that stands still.
    pub fn aim(place: Vec2) -> Aim {
        Aim {
            place: Vec3::new(place.x, 0.0, place.y),
            flow: Vec3::ZERO,
            excite: 0.0,
        }
    }

    /// Steps the animal [`DT`] seconds towards `aim` over `ground`, through the urge of the walk.
    pub fn step(&mut self, aim: &Aim, ground: &dyn Fn(Vec2) -> f32) {
        let slant = self.beast.spot.slant(&self.terrain, self.at());
        let place = Place {
            terrain: &self.terrain,
            slant: &slant,
            caved: true,
            dt: DT,
        };
        let pace = Pace {
            gravity: 9.81,
            top: self.species.history.speed,
            detail: Detail::Full,
            strike: 1.5,
            sea: self.sea,
            robot: (self.robot, false),
        };
        let subject = (&mut self.beast, &self.species);
        let drive = self.minds.urge(&place, subject, (aim, pace), ground);
        let body = &self.species.body;
        self.beast.motion.step(body, &drive, &|p| ground(p), DT);
    }

    /// Casts the whiskers of the animal against `rock`, as the whiskers of the game do against a
    /// collider.
    pub fn whisk(&mut self, rock: Rock) {
        let at = self.at();
        for i in 0..SLOTS {
            let gap = rock.0 - at;
            let along = gap.dot(way(i));
            let off = gap.length_squared() - along * along;
            let hits = along > 0.0 && off < rock.1 * rock.1;
            let free = along - (rock.1 * rock.1 - off).max(0.0).sqrt();
            self.beast.wits.mind.solid[i] = if hits { free.max(0.0) } else { f32::INFINITY };
        }
    }

    /// Pushes the animal out of `rock`, as the collisions of the game do, and returns how deep it stood
    /// in it in metres.
    pub fn collide(&mut self, rock: Rock) -> f32 {
        let gap = self.at() - rock.0;
        let deep = rock.1 - gap.length();
        if deep <= 0.0 {
            return 0.0;
        }
        let out = gap.normalize_or(Vec2::X) * deep;
        let shift = Vec3::new(out.x, 0.0, out.y);
        let motion = &mut self.beast.motion;
        motion.root.at += shift;
        motion.root.place += shift;
        for foot in &mut motion.feet {
            foot.at += shift;
            foot.to += shift;
        }
        deep
    }
}
