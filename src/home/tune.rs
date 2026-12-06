//! Every number of the home base worth tuning: where it may stand, how it is laid out, how it glows.

use bevy::math::Affine3A;
use bevy::prelude::*;

/// Radius in metres of the ground the base keeps for itself, from its centre.
pub const FOOTPRINT: f64 = 45.0;

/// Distance in metres kept between the footprint and any edge of a cube face of the globe.
pub const EDGE_CLEAR: f64 = 150.0;

/// Distance in metres kept between the footprint and the sea.
pub const SHORE_CLEAR: f32 = 20.0;

/// Lowest ground in metres above sea level anywhere under the footprint.
pub const DRY: f32 = 1.5;

/// Largest difference in metres between the highest and the lowest ground under the footprint:
/// the slope limit of a site.
pub const MAX_RELIEF: f32 = 8.5;

/// Largest difference in metres between the highest and the lowest ground under the landing pad.
/// Where no site within reach keeps both limits, the search allows twice as much.
pub const PAD_RELIEF: f32 = 1.5;

/// Largest difference in metres between the highest and the lowest ground under the habitat, on the
/// disc of [`HABITAT_GROUND`], so its floor is never far above the foot of its ramp. Where no site
/// within reach keeps the limits, the search allows twice as much.
pub const HABITAT_RELIEF: f32 = 1.5;

/// The disc of ground under the habitat, its porch and the longest ramp: its centre east and south
/// of the base centre, and its radius in metres.
pub const HABITAT_GROUND: (Vec2, f32) = (Vec2::new(-10.5, 10.5), 11.5);

/// The square of ground under the habitat and its porch where nothing grows: its centre east and
/// south of the base centre, and half the length of its side in metres.
pub const FLOOR: (Vec2, f32) = (Vec2::new(-12.0, 9.0), 9.0);

/// Distance in metres from the terrain spawn to the nearest candidate site, the step between
/// candidates and the number of rings searched.
pub const SEARCH: (f32, f32, u32) = (44.0, 16.0, 45);

/// Radius in metres of the circle whose ground must all be of the biome of a taiga or a desert site
/// for that site to lie in the heart of it, where the base is not built.
pub const HEART: f32 = 300.0;

/// Radius in metres of the circle the robot first walks around the base, and the metres of
/// distance a site gives up to have no taiga or desert on it.
pub const HARSH: (f32, f32) = (60.0, 300.0);

/// Latitude in degrees north of the ring of places the base is looked for around on a planet whose
/// drainage grid finds no shore, mild on a tilted home world whose pole is its coldest place, and how
/// many of them lie around that circle. A planet with a sea is looked at from its shores instead.
pub const STARTS: (f32, u32) = (32.0, 8);

/// Metres of distance a site may give up for one metre less relief under the footprint, and
/// under the pad.
pub const RELIEF_COST: (f32, f32) = (40.0, 80.0);

/// Distance in metres from the base centre within which the base is spawned, and beyond which
/// it is despawned.
pub const SIGHT: (f64, f64) = (3000.0, 3600.0);

/// Depth in metres every leg goes on below the ground it stands on, so no foot shows a gap.
pub const SINK: f32 = 0.35;

/// Half length of a side of the square landing pad, in metres.
pub const PAD_HALF: f32 = 10.0;

/// Height in metres of the pad surface above the ground it follows.
pub const PAD_LIFT: f32 = 0.05;

/// Distance in metres from the door within which the base notices the robot, and the
/// seconds the lights take to answer.
pub const NOTICE: (f64, f32) = (6.0, 1.2);

/// Distance in metres up to which the beacon keeps its true size, and the largest factor it
/// grows by beyond, so that it stays a visible dot from the air.
pub const BEACON_GROWTH: (f32, f32) = (120.0, 24.0);

/// The beacon of the base seen from afar: the radians of the view its dot spans (about 2.5
/// pixels of a 1080 pixel view 60 degrees high), the share of that size it keeps between two
/// flashes, and how many times white it glows, so that it blooms over a lit planet.
pub const FAR_BEACON: (f32, f32, f32) = (2.5e-3, 0.4, 12.0);

/// Where a piece stands on the site: its origin east and south of the base centre, in metres,
/// and its turn around the vertical in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Origin of the piece, east and south of the base centre.
    pub at: Vec2,
    /// Turn around the vertical. Zero keeps the axes of the piece along those of the base.
    pub yaw: f32,
}

impl Spot {
    /// Returns the pose of the piece when its origin is `height` metres above the base centre.
    pub fn pose(self, height: f32) -> Affine3A {
        let at = Vec3::new(self.at.x, height, self.at.y);
        Affine3A::from_rotation_translation(Quat::from_rotation_y(self.yaw), at)
    }

    /// Returns where the point `local` of the piece, right and back of its origin, lies east
    /// and south of the base centre.
    pub fn point(self, local: Vec2) -> Vec2 {
        self.pose(0.0)
            .transform_point3(Vec3::new(local.x, 0.0, local.y))
            .xz()
    }
}

/// The base centre itself, for what is drawn straight in the axes of the base.
pub const CENTRE: Spot = Spot {
    at: Vec2::ZERO,
    yaw: 0.0,
};

/// The habitat. Its door looks along its own +z, which is the south of the base.
pub const HABITAT: Spot = Spot {
    at: Vec2::new(-12.0, 8.0),
    yaw: 0.0,
};

/// The station: the service canopy beside the landing pad, on the side of the habitat.
pub const STATION: Spot = Spot {
    at: Vec2::new(2.5, -8.5),
    yaw: 0.0,
};

/// The landing pad. A ship parked on it points its nose along the pad's own -z.
pub const PAD: Spot = Spot {
    at: Vec2::new(18.0, -14.0),
    yaw: 0.0,
};

/// Where the robot wakes, east and south of the base centre: in front of the door, past the ramp.
pub const WAKE: Vec2 = Vec2::new(-10.5, 21.5);

/// Where the robot stands in the cradle of the repair station, east and south of the base centre,
/// and the distance in metres from it, along the ground, within which the station reaches the robot.
pub const REPAIR: (Vec2, f64) = (Vec2::new(-6.8, 6.2), 1.1);

/// Distance in metres from the door within which the inside of the habitat is drawn and lit, and
/// beyond which it is hidden.
pub const INSIDE_SIGHT: (f64, f64) = (70.0, 90.0);

/// Mass of the door leaf per square metre of its face, in kilograms: two skins of sheet metal on a
/// frame.
pub const DOOR_AREAL: f32 = 40.0;

/// Force in newtons of the motor that slides the door leaf: it pushes for the first half of the way
/// and brakes for the second.
pub const DOOR_FORCE: f32 = 250.0;

/// Share of its way the door leaf must have slid for a body to pass: from there the doorway is free.
pub const DOOR_PASS: f32 = 0.6;

/// Half the depth in metres of the doorway a body holds the door open from.
pub const DOORWAY_DEPTH: f64 = 0.9;

/// Radius in metres of the body of a robot, which keeps the door open while it is this close to the
/// side of the doorway.
pub const BODY: f32 = 0.35;

/// Strength of the light of the rooms in the panes of the windows, against the ceiling lights of the
/// rooms, unitless. The pane shows its glow times its alpha twice, once in its colour and once as it
/// blends, so 5 times the lamp shows as about a tenth of it: a warm veil over the lit room behind,
/// where the grey pane lit by the night sky read as a cold square, and 12 times hid the room behind
/// a flat beige slab.
pub const PANE_GLOW: f32 = 5.0;

/// Width in metres of the chamfer on every edge of a box, a bar or a drum of the base, and the largest
/// share of its thinnest side the chamfer may take: a narrow face that catches the light on each edge.
pub const BEVEL: (f32, f32) = (0.03, 0.25);

/// Least upward share of the normal of a face that looks up and gathers dust, unitless: about 45 degrees.
pub const FACING_UP: f32 = 0.7;

/// Perceptual roughness and metalness of each finish of `paint::Finish`, in its order, unitless: matte
/// composite, painted metal, anodised metal, floor plates, cast slabs, cell glass, rubber, cloth, wood,
/// leaves and soil. Metalness is 0 or 1: paint is not metal, whatever it covers. The `ROUGH` and `METAL`
/// of `hull.wesl`, as the constants below are its others.
#[cfg(test)]
pub const FINISHES: [(f32, f32); 11] = [
    (0.6, 0.0),
    (0.48, 0.0),
    (0.36, 1.0),
    (0.55, 0.0),
    (0.9, 0.0),
    (0.12, 0.0),
    (0.82, 0.0),
    (0.95, 0.0),
    (0.65, 0.0),
    (0.7, 0.0),
    (0.97, 0.0),
];

/// Width and height in metres of a panel of cladding, and the width of the seam between two panels.
#[cfg(test)]
pub const CLADDING: (f32, f32, f32) = (1.2, 1.4, 0.016);

/// Side in metres of a floor plate and of the cell of its tread.
#[cfg(test)]
pub const TREAD: (f32, f32) = (0.6, 0.05);

/// Share of tone by which a panel may differ from its neighbours, and share of fine grain in every colour.
#[cfg(test)]
pub const TONE: (f32, f32) = (0.06, 0.05);

/// Dust from the ground: the height in metres over which it thins out, the share it covers at the foot of
/// a wall, and the share it covers on faces that look up.
#[cfg(test)]
pub const DUST: (f32, f32, f32) = (0.9, 0.6, 0.12);

/// Wear of the chamfers: the share of an edge worn bare at most, and the cells per metre of its pattern.
#[cfg(test)]
pub const WEAR: (f32, f32) = (0.5, 7.0);

/// Side in metres of the cells the ground under the base is read on, for the dust on what stands on it.
pub const RISE_CELL: f32 = 2.0;
