//! Tuning of the materials of the coverings. Roughness and clear coat roughness are perceptual, 0
//! mirror to 1 matt; reflectance is Bevy's, 0.5 for 4 percent at normal incidence; clear coat and
//! transmission are shares of the light, 0 to 1.
//!
//! A relief is the surface a hide material draws: its pattern, its height in features (a feature is
//! about 6 cm on a 2 m animal), and its tone steps as shares of the colour. The game picture has 360
//! to 540 rows and 40 tone levels, so a step under 10 percent is lost; none passes 25 percent, past
//! which the pattern hides the marks of the coat.

use super::{Finish, Relief};

/// Number of the pattern of fur in `hide.wesl`.
pub const FUR_KIND: f32 = 0.0;

/// Number of the pattern of scales in `hide.wesl`.
pub const SCALES_KIND: f32 = 1.0;

/// Number of the pattern of bare skin in `hide.wesl`.
pub const SKIN_KIND: f32 = 2.0;

/// Number of the pattern of shell in `hide.wesl`.
pub const SHELL_KIND: f32 = 3.0;

/// Number of the pattern of horn in `hide.wesl`.
pub const HORN_KIND: f32 = 4.0;

/// Number of the smooth surface in `hide.wesl`: mottling only.
pub const SMOOTH_KIND: f32 = 5.0;

/// Number of the shells of fur in `hide.wesl`, cut into locks.
pub const TUFT_KIND: f32 = 6.0;

/// Fur: short hair in soft locks with fine strands, a little darker where two locks part
/// (<https://en.wikipedia.org/wiki/Fur>: guard hairs are the outer layer, down hairs "the shortest
/// and most numerous"). The step is low, so a coat reads as soft hair and not as wet clumps.
pub const FUR_RELIEF: Relief = Relief {
    kind: FUR_KIND,
    depth: 0.12,
    step: 0.14,
    mottle: 0.1,
};

/// Scales: raised plates, each its own tone, in darker grooves of soft skin. A scale is "a
/// parametric rigid center joined to adjacent scales by flexible skin"
/// (<https://animallogic.com/wp-content/uploads/2023/06/RepTile-How-To-Skin-A-Dinosaur.pdf>).
pub const SCALES_RELIEF: Relief = Relief {
    kind: SCALES_KIND,
    depth: 0.16,
    step: 0.14,
    mottle: 0.08,
};

/// Bare skin: pebbles and hairline folds, which widen and darken only where it bends.
pub const SKIN_RELIEF: Relief = Relief {
    kind: SKIN_KIND,
    depth: 0.08,
    step: 0.15,
    mottle: 0.1,
};

/// Shell: growth rings and chips.
pub const SHELL_RELIEF: Relief = Relief {
    kind: SHELL_KIND,
    depth: 0.16,
    step: 0.18,
    mottle: 0.08,
};

/// Horn and bone: fibres along the part.
pub const HORN_RELIEF: Relief = Relief {
    kind: HORN_KIND,
    depth: 0.12,
    step: 0.15,
    mottle: 0.08,
};

/// Wet tissue and membranes: smooth, with a faint mottling.
pub const SMOOTH_RELIEF: Relief = Relief {
    kind: SMOOTH_KIND,
    depth: 0.0,
    step: 0.0,
    mottle: 0.05,
};

/// An eye: smooth and even.
pub const EYE_RELIEF: Relief = Relief {
    kind: SMOOTH_KIND,
    depth: 0.0,
    step: 0.0,
    mottle: 0.0,
};

/// Tone step of the shells of fur from the lowest to the tips, as a share of the colour.
pub const TUFT_STEP: f32 = 0.12;

/// Alpha under which a fragment of a shell of fur is cut away, 0 to 1. The shader writes 0 or 1.
pub const TUFT_CUT: f32 = 0.5;

/// Fur: fully matt, almost no highlight, no coat.
pub const FUR: Finish = Finish {
    rough: 0.98,
    reflectance: 0.2,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// Scales: a faint sheen under a very thin, broad clear coat, so a body curve carries a soft
/// highlight and never a wet one.
pub const SCALES: Finish = Finish {
    rough: 0.62,
    reflectance: 0.4,
    coat: (0.12, 0.45),
    through: 0.0,
};

/// Bare skin: matt as dry hide, no coat. At 0.6 it shone like a balloon.
pub const SKIN: Finish = Finish {
    rough: 0.92,
    reflectance: 0.25,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// Shell, plates and chitin: satin under a thin, broad clear coat. No hide is smoother than 0.6: a
/// tight highlight on a large animal reads as plastic.
pub const SHELL: Finish = Finish {
    rough: 0.62,
    reflectance: 0.4,
    coat: (0.15, 0.4),
    through: 0.0,
};

/// Horn and bone: satin, as worn keratin, no coat.
pub const HORN: Finish = Finish {
    rough: 0.65,
    reflectance: 0.4,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// Wet tissue, gel, glands, resin and crystal: damp under a thin, broad clear coat, never a mirror.
pub const SLICK: Finish = Finish {
    rough: 0.6,
    reflectance: 0.45,
    coat: (0.2, 0.3),
    through: 0.0,
};

/// The wet surface of an eye: glassy.
pub const EYE: Finish = Finish {
    rough: 0.1,
    reflectance: 0.6,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// A membrane of a wing, a fin or a frill: matt skin, lit through from behind.
pub const MEMBRANE: Finish = Finish {
    rough: 0.85,
    reflectance: 0.3,
    coat: (0.0, 0.0),
    through: 0.3,
};
