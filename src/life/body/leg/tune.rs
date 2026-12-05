//! Tuning of legs: how far a foot rests from its hip, how far feet and hips keep apart, and how thick
//! each bone of a leg is from its root to its tip.
//!
//! Cuyer 1905, "Anatomy for artists" (<https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>): the
//! upper arm and the thigh of a quadruped lie against the trunk in its muscle, flattened from side to
//! side, and only the forearm, the leg and the foot hang free; the cannon is bone and tendon with no
//! muscle on it. The widths below follow that: a thick flat upper bone, a middle bone half as thick, a
//! thin round cannon. The numbers are design values, not measurements.

/// Hip to rest foot distance over the leg length of a sprawling or many-legged body, whatever its
/// mass, inside the 0.6 to 0.95 the motion model can reach: a lizard, a spider or a crab holds its
/// legs bent out to the side. Upright legs stand by the mass of their body instead (`Traits::stand`).
pub const REACH: f32 = 0.8;

/// Least distance of a rest foot from the midline, in thigh radii: two feet of a pair stand apart by
/// more than their shins are wide, so a pair of thick legs under a narrow body does not rub.
pub const LANE: f32 = 2.0;

/// Longest hip to rest foot distance over the leg length a foot is moved out to for its lane, inside
/// the 0.95 the motion model can reach.
pub const WIDEST: f32 = 0.9;

/// Thigh radius over the distance between two neighbouring hips of a many-legged body: two thighs of
/// [`HAUNCH`] times this radius at the root fit side by side with room.
pub const SPACE: f32 = 0.35;

/// Most distance along the body between the hips of two neighbouring legs of one side, in hip heights,
/// for a body whose feet would otherwise meet in its stride. Under the 1 hip height at which the motion
/// model has the legs of a side step together (`fauna::motion::tune::PACE`), with room, so such a body
/// paces and its legs of a side swing side by side.
pub const PACED: f32 = 0.8;

/// Root width of the thigh of a jointed or two-bone leg over its plain width: the haunch or the
/// shoulder, wide where it joins the body and narrowing to the knee. Also how deep a hip is sunk in
/// the body, in thigh radii.
pub const HAUNCH: f32 = 1.3;

/// One bone of a leg: its width from side to side and from front to back at its root, both in thigh
/// radii, and its tip width over its root width, unitless.
pub type Width = [f32; 3];

/// The bones of a two-bone leg, thigh then shin, and a foot that is never drawn: round, the thigh
/// 2.6 radii wide at the hip, the shin 1.5.
pub const TWO: [Width; 3] = [
    [2.0 * HAUNCH, 2.0 * HAUNCH, 0.75 / HAUNCH],
    [1.5, 1.5, 0.7],
    [0.95, 0.95, 0.9],
];

/// The bones of a three-bone leg that bends up and out, as an insect's does: round, as [`TWO`] with
/// a shin that narrows more and a thin foot.
pub const JOINTED: [Width; 3] = [
    [2.0 * HAUNCH, 2.0 * HAUNCH, 0.75 / HAUNCH],
    [1.5, 1.5, 0.6],
    [0.95, 0.95, 0.9],
];

/// The bones of an upright three-bone leg, which bends forward and back under the body. The upper arm
/// or the thigh is a flat slab of muscle, 2.2 radii from side to side and 3.2 from front to back at the
/// hip. The forearm or the gaskin starts at 1.4 by 1.8 and narrows to its joint. The cannon is a thin
/// round bone of 0.72: a third of the thigh from the side, as a horse's cannon is to its forearm and
/// its gaskin (design rule after Cuyer).
pub const UPRIGHT: [Width; 3] = [[2.2, 3.2, 0.55], [1.4, 1.8, 0.55], [0.72, 0.72, 0.9]];

/// The bones of the leg of a biped, a running bird's or a theropod's. The thigh lies against the body,
/// 2.5 radii wide and 3.4 from front to back. The shin is the drumstick: 1.7 by 2.2 at the knee,
/// narrowing to about a third at the ankle. The shank under it is a thin round bone of 0.6, a quarter
/// of the thigh. Design rule after the leg of an ostrich.
pub const DRUM: [Width; 3] = [[2.5, 3.4, 0.6], [1.7, 2.2, 0.35], [0.6, 0.6, 0.9]];
