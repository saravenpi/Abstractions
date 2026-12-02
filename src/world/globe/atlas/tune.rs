//! Tuning of the valleys rivers keep around their channels.
//!
//! A river does not run in a slot: over time its banks slump and wash down until its valley sides stand
//! at a slope the ground holds, and its floodplain is flat at about the height of its water,
//! <https://en.wikipedia.org/wiki/Floodplain>, <https://en.wikipedia.org/wiki/Valley>. The valley here is
//! that shape pressed into the ground around each channel: its floor as deep as the course needs, so the
//! bed never climbs a hill, and its sides never deeper than [`CUT`], so a river through mountains runs in
//! a narrow gorge and a channel through rolling ground gets a flat floor and gentle sides.

/// Half width of the flat floor of a valley, in half widths of its channel. A share.
pub const FLOOR: f32 = 2.0;

/// Rise of the sides of a valley over its floor, metres per metre: about 19 degrees, under the angle of
/// repose of loose ground. Rise over run.
pub const SIDE: f32 = 0.35;

/// Deepest the valley lowers the ground on its sides, in metres: past it the sides of a deep cut keep their
/// own slope. Unit: metres.
pub const CUT: f32 = 8.0;

/// Distance from the middle of a channel, in widths of its floor, out to which a hill on its course is cut
/// down to the floor: the floor itself always is, and the banks of the gorge ease back to the [`CUT`] cap
/// by twice its width. A share.
pub const GORGE: f32 = 2.0;

/// Distance from the middle of a channel at which its valley has faded out. It stays within the two bins
/// of a flow map every segment is sorted into on each side, 31 m wide at the corners of a face, so every
/// point the valley reaches reads its channel. Unit: metres.
pub const REACH: f32 = 48.0;

/// Least height of a valley floor above the sea, so a river mouth keeps its coast. Unit: metres.
pub const FLOOR_DRY: f32 = 0.5;
