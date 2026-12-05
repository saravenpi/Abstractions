//! The numbers of the diagram: how its rings are cut into rectangles and how strongly each kind of
//! ring shows.

/// How much longer than its share of the circle a rectangle of an orbit is, so that neighbours
/// overlap, as a ratio to that share.
pub const OVERLAP: f32 = 1.4;

/// How long a dash of a ring of distance is, as a share of its share of the circle, a ratio from 0
/// to 1: the rest is the gap to the next dash.
pub const DASH: f32 = 0.5;

/// Opacity of the orbit of a planet, from 0 to 1: a quiet white, under every disc.
pub const ORBIT_ALPHA: f32 = 0.16;

/// Opacity of the orbit of the selected planet, or of the planet of a selected moon, from 0 to 1.
pub const ORBIT_CHOSEN_ALPHA: f32 = 0.3;

/// Opacity of a ring of distance, from 0 to 1: quieter than an orbit, so it never reads as one.
pub const DISTANCE_ALPHA: f32 = 0.1;
