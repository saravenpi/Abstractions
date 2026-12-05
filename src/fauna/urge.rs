//! The urge of one drawn animal this frame: the wish of its herd and mood, passed through its mind and
//! then held by the ground, as the drive of its motion. It also keeps what the minds of a frame share:
//! where every drawn animal stands, and the mouths of the caves near them.

use std::cell::RefCell;

use bevy::math::{DVec3, IVec2, Vec2, Vec3Swizzles};

use super::beast::Beast;
use super::mind::crowd::Disc;
use super::mind::guide::{Other, Scene, guide, wade};
use super::mind::ring::HARD;
use super::motion::Drive;
use super::slant::Slant;
use super::steer::{Aim, Pace, finish, wish};
use crate::life::Species;
use crate::world::Terrain;
use crate::world::caves::CAVE_CELL;
use crate::world::caves::plan::portal_in_cell;

/// Metres from the rim of the mouth of a cave within which an animal minds it.
const MOUTH_NEAR: f32 = 24.0;

/// Cells of caves kept before the cache starts again.
const CELLS: usize = 64;

/// The mouth of the cave of a cell, if it has one: its chart position and the radius of its hole.
type Mouth = Option<(Vec2, f32)>;

/// What the minds of the drawn animals share in one frame.
#[derive(Default)]
pub struct Minds {
    /// Every drawn animal: its identity, its planet position and the radius of its body.
    pub bodies: Vec<Other>,
    /// The discs around the animal being stepped, filled again for each one.
    discs: RefCell<Vec<Disc>>,
    /// The mouth of the cave of each cell asked so far.
    cells: RefCell<Vec<(IVec2, Mouth)>>,
    /// The grounds of the habitat of the base when it stands on the planet of the animals: their middle,
    /// a planet position, and their radius in metres.
    pub house: Option<(DVec3, f32)>,
}

/// What the urge of one animal reads besides the animal: the terrain, the chart around it, whether a
/// cave holds it, and the seconds of the frame.
pub struct Place<'a> {
    /// The drawn terrain.
    pub terrain: &'a Terrain,
    /// The chart around the animal.
    pub slant: &'a Slant,
    /// True for an animal bound to a cavern, which has no mouth to mind and keeps pacing its chamber
    /// while it watches a threat.
    pub caved: bool,
    /// Seconds of this frame.
    pub dt: f32,
}

impl Minds {
    /// Forgets the mouths of the caves, as when the terrain view changed.
    pub fn clear(&self) {
        self.cells.borrow_mut().clear();
    }

    /// Returns the mouth of the cave of `cell` of `terrain`, asked once.
    fn mouth(&self, terrain: &Terrain, cell: IVec2) -> Mouth {
        let mut cells = self.cells.borrow_mut();
        if let Some((_, mouth)) = cells.iter().find(|(c, _)| *c == cell) {
            return *mouth;
        }
        if cells.len() >= CELLS {
            cells.clear();
        }
        let mouth = portal_in_cell(terrain, cell).map(|p| (p.entry_xz, p.hole()));
        cells.push((cell, mouth));
        mouth
    }

    /// Returns the mouth of the cave within [`MOUTH_NEAR`] of the point `at` of the frame of `place`,
    /// as a disc of that frame no animal walks into.
    fn hole(&self, place: &Place, at: Vec2) -> Option<Disc> {
        let chart = place.slant.chart(at);
        let cell = (chart / CAVE_CELL).floor().as_ivec2();
        let (mouth, radius) = self.mouth(place.terrain, cell).filter(|_| !place.caved)?;
        (chart.distance(mouth) < radius + MOUTH_NEAR).then(|| Disc {
            at: place.slant.frame(mouth),
            radius,
            level: HARD,
            firm: false,
        })
    }

    /// Returns the grounds of the habitat in the frame of `beast`, as a disc no animal walks into.
    fn house(&self, beast: &Beast) -> Option<Disc> {
        self.house.map(|(pos, radius)| Disc {
            at: beast.spot.local(pos).xz(),
            radius,
            level: HARD,
            firm: true,
        })
    }

    /// Returns the drive of `beast` of `species` towards `aim` at `pace` over `ground`: its wish, the
    /// way its mind takes for it, then the hold of the ground and of the shore, which starts where the
    /// water is deeper than it wades.
    pub fn urge(
        &self,
        place: &Place,
        (beast, species): (&mut Beast, &Species),
        (aim, pace): (&Aim, Pace),
        ground: &dyn Fn(Vec2) -> f32,
    ) -> Drive {
        let body = &species.body;
        let (velocity, look) = wish(
            &beast.motion,
            body,
            (aim, &beast.mood, place.caved),
            &pace,
            ground,
        );
        let scene = Scene {
            bodies: &self.bodies,
            discs: &self.discs,
            hole: self.hole(place, beast.motion.root.at.xz()),
            house: self.house(beast),
            dt: place.dt,
        };
        let taken = guide(
            &scene,
            (&mut *beast, species),
            (velocity, aim),
            &pace,
            ground,
        );
        let excite = beast.mood.alarm.max(aim.excite);
        let wet = Pace {
            sea: pace.sea - wade(species),
            ..pace
        };
        finish((&beast.motion, body), (taken, look), (wet, excite), ground)
    }
}
