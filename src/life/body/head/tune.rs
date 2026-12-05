//! Tuning of heads. Heights are in half heights of the head, from -1 at its lowest to 1 at its crown;
//! shares along the head run from 0 at the nose to 1 at the back of the skull.

/// Height of the middle of the tip of the muzzle: the face is projected downwards and forwards from
/// a cranium that sits high and back (Cuyer, Artistic Anatomy of Animals,
/// <https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>).
pub const DROP: f32 = -0.25;

/// How far under the middle of the tip the mouth opens, as a share of the half depth of the tip.
pub const LIP: f32 = 0.2;

/// Height at which the mouth line ends under the hinge of the jaw.
pub const LIP_END: f32 = -0.1;

/// Share of the length of the head, behind the eye, at which the lower jaw hinges: its condyle sits
/// just in front of the ear opening, behind and below the eye (Cuyer).
pub const HINGE: f32 = 0.14;

/// Last share along the head at which the lower jaw may hinge.
pub const HINGE_LAST: f32 = 0.86;

/// Height of the hinge of the lower jaw.
pub const HINGE_Y: f32 = 0.02;

/// Share of the length of the head, behind the eye, over which the forehead rises to the crown.
pub const RISE: f32 = 0.2;

/// Last share along the head at which the forehead reaches the crown.
pub const RISE_LAST: f32 = 0.92;

/// Share of the rise from the nose to the crown that a full stop cuts out of the bridge of the nose.
pub const STOP: f32 = 0.35;

/// Power of the curve the lower outline of the jaw follows from the chin down to its angle, for a
/// hunter or an ambusher, a grazer or a browser, and any other eater, unitless: under 1 it deepens
/// early, the deep plate of the jaw under the cheek muscle, deepest on a predator.
pub const JOWL: [f32; 3] = [0.6, 0.85, 0.8];

/// Height of the brow ridge over the line of the forehead, in half heights of the head, for the
/// same three diets: the ridge over the orbit, heaviest on a predator.
pub const BROW: [f32; 3] = [0.09, 0.05, 0.06];

/// Share of the length of the head behind the eye at which the brow ridge stands.
pub const BROW_AT: f32 = 0.05;

/// Half the share of the length of the head the brow ridge spans.
pub const BROW_SPAN: f32 = 0.08;

/// Height of the vault of the cranium over the line of the crown, in half heights of the head, for
/// the same three diets: the dome over the braincase, behind the brow.
pub const VAULT: [f32; 3] = [0.07, 0.04, 0.06];

/// Where the top of the vault stands, as a share of the way from the brow ridge to the back of the
/// skull.
pub const VAULT_AT: f32 = 0.55;

/// Half the span of the vault, as a share of the length from the brow ridge to the back of the skull.
pub const VAULT_SPAN: f32 = 0.45;

/// Squareness added to the section of the tip of the muzzle over that of the cranium of the kin,
/// for the same three diets, unitless (2 is a round section): a predator has a boxy snout, a grazer
/// a rounder muzzle (<https://en.wikipedia.org/wiki/Snout>).
pub const SQUARE: [f32; 3] = [0.5, -0.2, 0.0];

/// How much the dice of a species add to the squareness of its muzzle or take from it, unitless.
pub const SQUARE_VARY: f32 = 0.3;

/// Least and most squareness of the section of a muzzle, unitless: round to nearly a box.
pub const POWER_RANGE: (f32, f32) = (2.0, 3.4);

/// Share of the head behind the hinge over which the lower jaw rises from its angle to the throat,
/// for the same three diets: a short run is a sharp angle under the ear, as on a predator's deep jaw.
pub const GONION: [f32; 3] = [0.3, 0.55, 0.45];

/// Share by which the nostrils widen the tip of the muzzle, for the same three diets: a grazer has
/// the widest nostrils.
pub const FLARE: [f32; 3] = [0.05, 0.1, 0.06];

/// Share of the length of the head from the nose over which the nostrils widen it.
pub const FLARE_SPAN: f32 = 0.12;

/// Share by which the cheekbones stand out of the muzzle and the nape, for the same three diets:
/// broad zygomatic arches carry the jaw muscles of a predator (Cuyer, Artistic Anatomy of Animals,
/// <https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>).
pub const ZYGOMA: [f32; 3] = [0.14, 0.06, 0.08];

/// Where the cheekbones stand out most, as a share of the way from the eye to the hinge of the jaw.
pub const ZYGOMA_AT: f32 = 0.6;

/// Half the share of the length of the head the cheekbones span.
pub const ZYGOMA_SPAN: f32 = 0.2;

/// Share by which the dice of a species raise or lower each mass of its relief.
pub const RELIEF_VARY: f32 = 0.3;

/// Height of the lower outline of the head where it meets the neck.
pub const NAPE_LOW: f32 = -0.5;

/// Share of its width the skull loses from the cheekbones to the nape.
pub const NAPE: f32 = 0.2;

/// Least and most share of the length of a head its muzzle takes. A head turns about its middle, on
/// the end of the neck, so its eyes stay near that middle.
pub const MUZZLE_RANGE: (f32, f32) = (0.2, 0.68);

/// Most width and depth of the tip of a muzzle over those of the head.
pub const TIP_MOST: [f32; 2] = [0.9, 0.62];

/// Share by which the dice of a species lengthen or shorten its muzzle.
pub const MUZZLE_VARY: f32 = 0.15;

/// Share by which the dice of a species widen or deepen the tip of its muzzle.
pub const TIP_VARY: f32 = 0.15;

/// How much the dice of a species add to its stop or take from it.
pub const STOP_VARY: f32 = 0.2;

/// How much the dice of a species add to the flare of its cheekbones or take from it.
pub const CHEEK_VARY: f32 = 0.15;

/// Share by which the dice of a species widen or deepen its whole head.
pub const GIRTH_VARY: f32 = 0.1;

/// Flare a hunter adds to its cheekbones: its temporal muscles are as large as they can be, so its
/// head is broad across the zygomatic arches (Cuyer).
pub const MASSETER: f32 = 0.15;

/// Times as wide the head of a hunter is, for the same reason.
pub const JOWLS: f32 = 1.06;

/// Times as wide the tip of the muzzle of a grazer is: it crops with a broad mouth.
pub const GRAZER_TIP: f32 = 1.15;

/// Times as wide the tip of the muzzle of a hunter or an ambusher is: a predator has a broad muzzle
/// to hold what it bites.
pub const HUNTER_TIP: f32 = 1.12;

/// Times as wide the tip of the muzzle of a browser is: it picks with a narrow one.
pub const BROWSER_TIP: f32 = 0.9;

/// Length of a head that carries a beak over the plain one, and the share its short face takes.
pub const BEAKED: (f32, f32) = (0.92, 0.45);

/// Width and depth of the front of a head that carries a beak, over those of the head.
pub const BEAK_TIP: [f32; 2] = [0.45, 0.42];

/// Share along the head at which a beak is rooted, inside it.
pub const BEAK_ROOT: f32 = 0.3;

/// Times the length of the head a beak of scale 1 reaches past its root.
pub const BEAK_LONG: f32 = 1.3;

/// Width and depth of the root of a beak over those of the front of the head.
pub const BEAK_BASE: f32 = 1.25;

/// Tip width over root width of the plain lower jaw.
pub const JAW_TAPER: f32 = 0.45;

/// Body length scale in metres, that of an animal of about 50 kg, at which a face has its plain
/// length and an eye its plain size.
pub const FACE_SIZE: f32 = 1.3;

/// Power of the body length scale the face grows with: larger mammals have longer faces (Cardini
/// and Polly 2013, <https://www.nature.com/articles/ncomms3458>).
pub const FACE_GROWTH: f32 = 0.2;

/// Least and most length of a face over its plain one.
pub const FACE_RANGE: (f32, f32) = (0.85, 1.3);

/// Power of the body length scale the eye shrinks with against the head: eye size grows with about
/// the 0.2 power of the mass while lengths grow with its cube root (Howland and others 2004,
/// <https://news.cornell.edu/node/281291>).
pub const EYE_SHRINK: f32 = 0.35;

/// Least and most size of an eye over its plain one. The least is higher than a real giant's: an eye
/// that shrank as far as a whale's could not be seen on an animal 100 pixels tall.
pub const EYE_RANGE: (f32, f32) = (0.85, 1.2);

/// Smallest and largest radius of an eye over the height of the head: an eye is never under about a
/// quarter of the head height across, so it reads from afar, and never over 0.38 of it: with its lids
/// the eye that shows is then under a third of the head height, and no frog's. Large eyes set
/// low in a large domed head read as an infant (Lorenz 1943, the baby schema), so an adult keeps them
/// under that.
pub const EYE_SPAN: (f32, f32) = (0.14, 0.19);

/// Most radius of an eye over the width of its head, unitless.
pub const EYE_WIDE: f32 = 0.34;

/// Odds that a grazer, a browser and a hunter carry horns, from 0 to 1.
pub const HORNED: (f32, f32, f32) = (0.8, 0.6, 0.2);

/// Length of the horns of a hunter over the plain one, unitless: nubs, where a grazer has a full set.
pub const NUB: f32 = 0.4;

/// Squareness of the sections of a skull from which its plain shape is a block.
pub const BOXY: f32 = 2.9;

/// Share of the length of a head, from its middle, in front of which a horn sits on the muzzle or
/// at the mouth and stays there.
pub const NASAL: f32 = -0.3;

/// Share of the length of the head, in front of the eye, a horn of the crown is counted from: a
/// horn drawn for the middle of a head is moved back behind the eye.
pub const CROWN: f32 = 0.25;
