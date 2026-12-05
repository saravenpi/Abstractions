//! Tuning of the coverings of a near body: the length and the layers of fur, the rows of scales and the
//! folds of bare skin.

/// Most luminance a colour gains when it pales by a whole share, as a multiple of its own, no unit.
/// At 1.5 a colour of luminance 0.4 or more pales as far as white allows, and a darker one by a
/// ratio, so the belly, the throat and the scars of a dark animal are not white.
pub const PALE_GAIN: f32 = 1.5;

/// Metres of fur on the trunk of an animal one metre long; fur grows with the square root of the
/// body length. Longer than on a real animal, so the coat still breaks the outline ten metres away.
pub const FUR: f32 = 0.05;

/// Times as long the fur of a species that stands frost is.
pub const FUR_COLD: f32 = 1.5;

/// Longest fur of a part, as a share of half its thickness.
pub const FUR_GIRTH: f32 = 0.8;

/// Times as long the fur of a mane, a crest or a belly skirt is.
pub const MANE: f32 = 2.2;

/// Shells of fur over the trunk, the neck, the head and the tail; limbs have one less, and every part
/// of a body of more than [`CROWD`] parts one less again.
pub const SHELLS: usize = 3;

/// Parts over which a body grows one shell less on every part.
pub const CROWD: usize = 28;

/// Height in the fur texture of the outermost shell, from 0 at the skin to 1 at the longest strand.
pub const FUR_TOP: f32 = 0.85;

/// How far the outermost shell leans along the lie of the coat, as a share of its height.
pub const LEAN: f32 = 0.6;

/// How far the lie of the coat hangs down, as a share of how far it runs along the part.
pub const DROOP: f32 = 0.5;

/// Repeats of the hide detail that one repeat of the fur texture spans.
pub const FUR_TILE: f32 = 4.0;

/// Clumps of fur across one repeat of the fur texture.
pub const CLUMPS: usize = 8;

/// Rows of the fur texture: one per height, and the last for what is not fur.
pub const LAYERS: usize = 16;

/// How far the free edge of a row of scales stands out, as a share of the radius of the part.
pub const SCALE_LIP: f32 = 0.07;

/// How far the edge of a growth ridge of a shell stands out, as a share of the radius of the part.
pub const SHELL_LIP: f32 = 0.04;

/// Where the next row starts under the edge of a row, as a share of the way to the next ring.
pub const ROW_STEP: f32 = 0.15;

/// Brightness of the free edge of a row and of the gap under it; their mean is 1.
pub const ROW_TONES: (f32, f32) = (1.15, 0.85);

/// Depth of a fold of bare skin, as a share of the radius of the part.
pub const FOLD_DEEP: f32 = 0.1;

/// Where the lips of a fold stand, as a share of the way to the rings on both sides.
pub const FOLD_WIDE: f32 = 0.25;

/// Brightness of the bottom of a fold.
pub const FOLD_TONE: f32 = 0.66;

/// Share of the depth of the lower jaw by which the skull and the jaw overlap at the mouth line, so
/// the closed mouth shows a groove and never a gap.
pub const BITE: f32 = 0.3;

/// Share of the length of a head, behind the hinge of the jaw, over which the underside of the
/// skull drops from the mouth line to the throat.
pub const SEAM: f32 = 0.12;

/// Share of the length of a head over which the tip of the muzzle closes round: short, so the snout
/// is boxy rather than pointed.
pub const NOSE_CAP: f32 = 0.07;

/// Share of the length of a head over which the back of the skull closes round.
pub const BACK_CAP: f32 = 0.15;

/// Share along a head at which the chin starts: the lower jaw lies inside the outline of the skull.
pub const JAW_FROM: f32 = 0.04;

/// Share of the length of a head the lower jaw reaches behind its hinge, the angle of the jaw.
pub const JAW_BACK: f32 = 0.06;

/// Share of the length of a head over which each end of the lower jaw closes round.
pub const JAW_CAP: f32 = 0.06;

/// Width of the lower jaw over the width of the skull above it.
pub const JAW_WIDE: f32 = 0.92;

/// Share along a head of the first tooth, and the share of the muzzle from one tooth to the next.
pub const TEETH: (f32, f32) = (0.08, 0.17);

/// How far from the midline a row of teeth stands, as a share of the half width of the head there:
/// inside the lips, so a closed mouth hides it.
pub const TOOTH_IN: f32 = 0.5;

/// How far behind the mouth line a tooth is rooted, as a share of the depth of the lower jaw.
pub const TOOTH_ROOT: f32 = 0.12;

/// Length of a fang and of a plain tooth, as shares of the room the other jaw gives them.
pub const TOOTH_LONG: (f32, f32) = (0.8, 0.35);

/// Radius of a tooth at its root over the half width of the tip of the muzzle.
pub const TOOTH_THICK: f32 = 0.12;

/// Share along a head at which the nostrils open.
pub const NOSTRIL_AT: f32 = 0.035;

/// Radians from the side of the muzzle up to a nostril, beside a nose pad and on a bare nose.
pub const NOSTRIL_TURN: (f32, f32) = (0.45, 0.95);

/// Width, height and length of a nostril over the half depth of the tip of the muzzle.
pub const NOSTRIL: [f32; 3] = [0.2, 0.14, 0.2];

/// Share of the length of a head, behind the eye, at which an ear stands, and the last share along
/// the head it may stand at.
pub const EAR_AT: (f32, f32) = (0.3, 0.8);

/// How much an ear is turned up from straight out of the skull.
pub const EAR_LIFT: f32 = 0.6;

/// Share of its length an ear is rooted inside the skull.
pub const EAR_ROOT: f32 = 0.2;

/// Half width of an ear at its root over its length, and its thickness over its width.
pub const EAR_WIDE: (f32, f32) = (0.28, 0.35);

/// Radians the tip of an ear curls back.
pub const EAR_CURL: f32 = 0.3;

/// Brightness of an ear against the coat of the head.
pub const EAR_TONE: f32 = 0.85;

/// Share of the length of a head, behind the eye, at which the body pattern starts to show on the
/// skull, and the share over which it comes in: a face is plain, and the pattern of the neck runs on
/// over the back of the skull only.
pub const PATTERN: (f32, f32) = (0.15, 0.3);

/// Share of the length of a head, behind the eye, over which the mask of the points fades out.
pub const MASK: f32 = 0.35;

/// Share of the points of a species its muzzle takes.
pub const MASK_POINTS: f32 = 0.85;

/// Share of its brightness the ring around an eye loses, or gains as pale spectacles.
pub const EYE_RING: f32 = 0.35;

/// Share of the way to white a blaze down the forehead takes, and its half width over the half
/// width of the head.
pub const BLAZE: (f32, f32) = (0.4, 0.25);

/// Share of the way to white a pale muzzle takes.
pub const PALE_MUZZLE: f32 = 0.3;

/// Dice under which a face wears a dark eye ring, pale spectacles, a blaze or a pale muzzle; over
/// the last it wears its mask only.
pub const FACE_STYLES: [f32; 4] = [0.3, 0.5, 0.7, 0.85];

/// Half width of the dark of the lips about the mouth line, as a share of the depth of the lower
/// jaw, and the share of its brightness the mouth line loses: wide and dark enough to read as a mouth
/// on an animal 100 pixels tall.
pub const LIPS: (f32, f32) = (0.62, 0.78);

/// Share of the length of a head over which the corner of the mouth shows, and how much wider than the
/// rest of the mouth line it is drawn there: the line ends on a dark corner, not by fading out.
pub const CORNER: (f32, f32) = (0.05, 0.9);

/// Width of the lips about the mouth line over the width of its dark, and the share of its brightness
/// the muzzle loses there: lips are a little darker than the muzzle around them.
pub const LIP_ZONE: (f32, f32) = (3.0, 0.16);

/// Share of the muzzle along which the mouth of a species without a jaw of its own opens; a hunter
/// opens to under the eye.
pub const GAPE: f32 = 0.75;

/// Share along a head at which a nose pad ends, and the share over which it fades into the hide.
pub const PAD: (f32, f32) = (0.045, 0.03);

/// Linear RGB colour of a nose pad.
pub const NOSE: [f32; 3] = [0.04, 0.03, 0.03];

/// Share of the muzzle a bill covers from the nose, and the share of the head over which it fades.
pub const BILL_LONG: (f32, f32) = (0.8, 0.08);

/// Linear RGB colour of a bill.
pub const BILL: [f32; 3] = [0.3, 0.24, 0.13];

/// Half width and half height of the opening between the lids of an eye, in radians on the eyeball:
/// wide open, so the dark of the eye shows from afar. A real eye is narrower.
pub const LID_OPEN: (f32, f32) = (0.95, 0.76);

/// How far the brow swells the upper lid, as a share of the radius of the lid.
pub const BROW: f32 = 0.14;

/// Brightness of the rim of the lids on a pale face: a dark line around the eye.
pub const LID_LINE: f32 = 0.22;

/// Relative luminance of a face under which it is dark, so that a dark eye would not show on it.
pub const DARK_FACE: f32 = 0.18;

/// Share of the way to white the rim of the lids takes on a dark face: a pale ring around the eye.
pub const LID_RING: f32 = 0.8;

/// Radius of the eyeball over the width of its eye part, unitless. The plain ball drawn from afar is 0.5.
pub const EYEBALL: f32 = 0.42;

/// How far behind the middle of its eye part the middle of the eyeball lies, over the width of that
/// part, unitless: the eye sits in its socket and does not bulge.
pub const EYE_SUNK: f32 = 0.2;

/// Radius of the painted rim of the lids over the radius of the eyeball, on a pale and on a dark face.
pub const LID_RIM: (f32, f32) = (1.13, 1.2);

/// Radians above the way an eye looks at which its catchlight sits, and its radius in radians: a small
/// near white dot high on the eye, the light of the sky on the wet cornea.
pub const CATCH: (f32, f32) = (0.42, 0.14);

/// Share of the half width of the lower jaw inside which the palate and the floor of the mouth are
/// gum red: their edge keeps the colour of the face, so a closed mouth shows a dark line and no red.
pub const GUM_IN: f32 = 0.7;

/// Radius of the rim of bare skin about an eye over the radius of its eye part, unitless.
pub const EYE_CLEAR: f32 = 1.7;

/// Share of its tone a facet of a crystal that looks level or down loses against one that looks
/// straight up, no unit: the top of a mineral body catches the sky and its sides stand in shade. At
/// 0.45 a top facet is about 30 percent higher in value than a side one.
pub const FACET_SKY: f32 = 0.45;

/// Most a facet of a crystal steps lighter or darker than the tone its direction gives, as a share of
/// its tone, no unit. Over the tenth a tone step needs to read at the game's resolution.
pub const FACET_STEP: f32 = 0.2;

/// Share of the facets of a crystal that carry an inclusion of the second tissue of the species.
pub const FACET_VEINED: f32 = 0.22;

/// Share of the way to the colour of the second tissue an inclusion takes its facet, no unit.
pub const FACET_VEIN: f32 = 0.4;

/// Steps per unit of a facet normal within which two facets count as pointing the same way, no unit:
/// the two triangles of a flat four-sided face take one tone.
pub const FACET_GRID: f32 = 6.0;
