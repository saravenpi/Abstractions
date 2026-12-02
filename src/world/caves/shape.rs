//! The shape each kind of cave takes: how wide and tall its tunnel is, how long and steep it runs,
//! how big its chamber swells, how often a room opens along the way and how many side alcoves it has.
//! Lava tubes are long, wide and nearly level, as drained flows are; crevices are slots far taller than
//! wide; karst and grottos wind down through rooms to a tall chamber; sea caves stay short and level.

use super::kind::CaveKind;

/// The proportions of one kind of cave, in metres unless said.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Half-width of the tunnel as a share of the entrance radius.
    pub wide: f32,
    /// Half-height of the tunnel as a share of its half-width.
    pub tall: f32,
    /// Lowest and highest half-height of the tunnel.
    pub height: (f32, f32),
    /// Most tunnel nodes between the mouth and the chamber.
    pub steps: usize,
    /// Metres between two tunnel nodes.
    pub stride: f32,
    /// Tangent of the fall of the tunnel past its first nodes.
    pub drop: f32,
    /// Radians the tunnel may turn at each node.
    pub wiggle: f32,
    /// Smallest half-width of the chamber, and the most added to it.
    pub chamber: (f32, f32),
    /// Smallest half-height of the chamber, and the most added to it.
    pub vault: (f32, f32),
    /// Fewest side alcoves, and the most added.
    pub alcoves: (u32, u32),
    /// Tunnel nodes from the start of one room to the start of the next, or 0 for no rooms.
    pub room: usize,
    /// How much wider and how much taller a room is than the tunnel, at its middle.
    pub swell: (f32, f32),
}

/// Tunnel node from which the first room may open: the mouth and its first rings stay a passage.
const ROOM_FROM: usize = 4;

impl Shape {
    /// Returns the shape of a cave of `kind`.
    pub fn of(kind: CaveKind) -> Shape {
        match kind {
            CaveKind::Karst => KARST,
            CaveKind::LavaTube => LAVA_TUBE,
            CaveKind::Ice => ICE,
            CaveKind::Sea => SEA,
            CaveKind::Crevice => CREVICE,
            CaveKind::Grotto => GROTTO,
        }
    }

    /// Returns how much wider and taller than the tunnel node `k` is: a room swells over three nodes,
    /// half, whole and half, every [`Shape::room`] nodes from [`ROOM_FROM`] on.
    pub fn room_at(&self, k: usize) -> (f32, f32) {
        let phase = k
            .checked_sub(ROOM_FROM)
            .filter(|_| self.room > 0)
            .map(|d| d % self.room);
        let bump = match phase {
            Some(0 | 2) => 0.55,
            Some(1) => 1.0,
            _ => 0.0,
        };
        (
            1.0 + (self.swell.0 - 1.0) * bump,
            1.0 + (self.swell.1 - 1.0) * bump,
        )
    }
}

/// A winding tunnel through rooms to the largest chamber, with columns.
const KARST: Shape = Shape {
    wide: 1.0,
    tall: 0.82,
    height: (2.8, 4.4),
    steps: 10,
    stride: 4.8,
    drop: 0.34,
    wiggle: 0.24,
    chamber: (7.0, 5.0),
    vault: (4.2, 2.4),
    alcoves: (1, 2),
    room: 5,
    swell: (1.7, 1.5),
};

/// A long, wide, low tube with a gentle fall and hardly a chamber.
const LAVA_TUBE: Shape = Shape {
    wide: 1.25,
    tall: 0.62,
    height: (2.6, 3.6),
    steps: 12,
    stride: 5.0,
    drop: 0.12,
    wiggle: 0.12,
    chamber: (5.6, 1.6),
    vault: (3.2, 0.8),
    alcoves: (0, 1),
    room: 6,
    swell: (1.35, 1.15),
};

/// A round tunnel melted steeply down to a vault.
const ICE: Shape = Shape {
    wide: 1.0,
    tall: 1.0,
    height: (3.0, 4.6),
    steps: 9,
    stride: 4.6,
    drop: 0.38,
    wiggle: 0.28,
    chamber: (6.0, 4.0),
    vault: (4.4, 2.6),
    alcoves: (1, 1),
    room: 5,
    swell: (1.5, 1.45),
};

/// A short, wide, level passage into a sea cliff, ending in a broad chamber.
const SEA: Shape = Shape {
    wide: 1.15,
    tall: 0.95,
    height: (3.2, 4.8),
    steps: 5,
    stride: 4.6,
    drop: 0.06,
    wiggle: 0.15,
    chamber: (7.5, 4.0),
    vault: (4.6, 2.0),
    alcoves: (0, 2),
    room: 0,
    swell: (1.0, 1.0),
};

/// A narrow slot, far taller than wide, that falls steeply and ends without a chamber.
const CREVICE: Shape = Shape {
    wide: 0.45,
    tall: 2.4,
    height: (3.6, 6.0),
    steps: 12,
    stride: 4.2,
    drop: 0.4,
    wiggle: 0.35,
    chamber: (3.0, 1.2),
    vault: (5.0, 2.0),
    alcoves: (0, 0),
    room: 5,
    swell: (1.15, 1.45),
};

/// The grotto the game first had: a tunnel to a chamber and one or two crystal alcoves.
const GROTTO: Shape = Shape {
    wide: 0.98,
    tall: 0.82,
    height: (2.8, 4.4),
    steps: 10,
    stride: 4.8,
    drop: 0.34,
    wiggle: 0.22,
    chamber: (6.2, 4.4),
    vault: (3.6, 2.2),
    alcoves: (1, 1),
    room: 5,
    swell: (1.6, 1.5),
};
