//! Tuning constants of mending the robot. Health is a share from 0 to 1.

/// Health the repair station of the home base gives back to every part each second while it works.
pub const STATION_RATE: f32 = 0.15;

/// Health one patch in the field gives back.
pub const PATCH: f32 = 0.25;

/// Health a patch in the field cannot lift a part above: only the repair station makes it whole.
pub const PATCH_CAP: f32 = 0.8;

/// Mass of hard material a plate patch takes, in kilograms: about four units of stone, a plate of
/// the robot's own size and not a chip of one.
pub const PLATE_MASS: f32 = 1.0;

/// Mass of binding a joint patch takes, in kilograms: a few units of hide or resin.
pub const BIND_MASS: f32 = 0.25;

/// Seconds a patch takes to set before the next one can go on.
pub const SETTING: f32 = 3.0;

/// Least Mohs hardness of a material that patches a plate: bone and horn hold, hide and wood do not.
pub const HARD: f32 = 2.5;
