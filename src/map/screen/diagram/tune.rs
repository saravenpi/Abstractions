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

/// Half the width of the chart a click on a planet of a system frames at least, in chart units
/// from 0 to 1: the planet and some of its ring around it.
pub const PLANET_SPAN: f32 = 0.15;

/// Room left around the farthest moon of a planet a click frames, in chart units.
pub const MOON_ROOM: f32 = 0.06;

/// Half the width of the chart a click on a moon frames, in chart units: the moon and its
/// neighbours in the row under their planet.
pub const MOON_SPAN: f32 = 0.1;

/// Room left around the outer edge of a belt that a click frames, in chart units: the band and
/// a little of the space past it.
pub const BAND_ROOM: f32 = 0.05;

/// Half the width of the chart a click on a star of a galaxy or on a galaxy frames, in chart
/// units: the place and its nearest neighbours.
pub const FAR_SPAN: f32 = 0.25;
