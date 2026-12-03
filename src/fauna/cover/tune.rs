//! Tuning of the materials of the coverings. Roughness and clear coat roughness are perceptual, 0
//! mirror to 1 matt; reflectance is Bevy's, 0.5 for 4 percent at normal incidence; clear coat and
//! transmission are shares of the light, 0 to 1.

use super::Finish;

/// Fur: matt, a soft broad sheen, no coat.
pub const FUR: Finish = Finish {
    rough: 0.9,
    reflectance: 0.3,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// Scales: a satin hide under a thin clear coat, so each body curve carries a small highlight.
pub const SCALES: Finish = Finish {
    rough: 0.5,
    reflectance: 0.5,
    coat: (0.3, 0.3),
    through: 0.0,
};

/// Bare skin: satin, no coat.
pub const SKIN: Finish = Finish {
    rough: 0.6,
    reflectance: 0.45,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// Shell, plates and chitin: a thick, tight clear coat over a satin shell.
pub const SHELL: Finish = Finish {
    rough: 0.45,
    reflectance: 0.5,
    coat: (0.6, 0.15),
    through: 0.0,
};

/// Horn and bone: matt.
pub const HORN: Finish = Finish {
    rough: 0.75,
    reflectance: 0.4,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// Wet tissue, gel, glands, resin and crystal: glossy under a light clear coat.
pub const SLICK: Finish = Finish {
    rough: 0.35,
    reflectance: 0.5,
    coat: (0.25, 0.1),
    through: 0.0,
};

/// The wet surface of an eye: glassy.
pub const EYE: Finish = Finish {
    rough: 0.1,
    reflectance: 0.6,
    coat: (0.0, 0.0),
    through: 0.0,
};

/// A membrane of a wing, a fin or a frill: satin, lit through from behind.
pub const MEMBRANE: Finish = Finish {
    rough: 0.6,
    reflectance: 0.4,
    coat: (0.0, 0.0),
    through: 0.3,
};
