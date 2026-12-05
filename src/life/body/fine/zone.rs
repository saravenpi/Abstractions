//! The paint of a body by region: where a point lies on the body at rest, and the colour and the
//! finish it takes there. A skin reads its colours from [`paint`] only, so it never decides a colour.
//!
//! A hide starts from the hide colour of its species, wears one pattern drawn in the body frame that
//! turns into rings down the tail and the lower legs, a back darker than its belly (reversed on
//! strongly defended species), a pale throat, darker points on the feet, the face and the tail tip
//! that grow on cold worlds, a stripe along the spine and pale scars that grow with age. The colour of
//! a tissue is shown as an earth tone (`earth`) in the band of hues of its planet (`family`). Horn,
//! spikes and plates are keratin whatever their tissue, and a sail, a fan or a mane is the hide,
//! with the one accent of the species in a band and a darker rim.

mod earth;
mod family;
mod genes;
mod motif;
mod palette;
mod region;
mod tune;
mod wear;

pub use earth::{hsv, keratin, natural, shown};
pub use genes::Genes;
pub use motif::{Motif, marked};
pub use palette::saturation;
pub use region::{Bone, Region};
pub use tune::{BAND, MEAN_AGE};

use bevy::math::Vec3;

use super::coat::{Cover, tissue};
use super::math::{ease, luma, mix, noise, shade, toward};
use super::{Look, wear as covering};
use crate::life::body::PartKind;
use tune::{
    CREST, CREST_LIFT, DARK_TIP, FACE_POINTS, INNER, MOTTLE, MOTTLES, SAIL, SAIL_BAND, SCAR_LIGHT,
    SHELL_COUNTER, THROAT, TIP, WORN_TIP,
};

/// Where a point of a body lies, in body terms, at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Position in the body frame at rest, metres.
    pub at: Vec3,
    /// Outward unit normal in the body frame at rest.
    pub normal: Vec3,
    /// Index of the part whose bone this point follows most.
    pub part: u8,
    /// Share along that part from its socket (0) to its tip (1).
    pub along: f32,
}

/// The paint of one point: linear RGB colour and the finish index of its covering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// Linear RGB colour, each channel from 0 to 1.
    pub colour: [f32; 3],
    /// Number of the covering in [`Cover::ALL`], which picks the material: `Cover::ALL[finish]`.
    pub finish: u8,
}

/// Grey a point takes on a part with no tissue.
const BARE: [f32; 3] = [0.5; 3];

/// Returns the paint of `spot` on the species of `look`, at the mean age of the species.
pub fn paint(look: &Look, spot: &Spot) -> Paint {
    worn(look, spot, MEAN_AGE)
}

/// Returns the paint of `spot` on an animal of the species of `look` at `age`, from 0 young to 1 old:
/// an older animal has more scars and more worn horn tips.
pub fn worn(look: &Look, spot: &Spot, age: f32) -> Paint {
    let body = &look.species.body;
    if body.parts.is_empty() {
        return Paint {
            colour: BARE,
            finish: Cover::Skin as u8,
        };
    }
    let index = usize::from(spot.part).min(body.parts.len() - 1);
    let cover = covering(look.species, index).unwrap_or(Cover::Skin);
    let own = tissue(look.species, &body.parts[index]).map_or(BARE, |t| t.colour);
    let bone = Bone::of(body, index);
    Paint {
        colour: colour(&Genes::of(look), &bone, spot, (own, cover), age),
        finish: cover as u8,
    }
}

/// Returns the colour of `spot` on `bone` of a species of `genes` at `age`, where its own tissue has
/// the colour `own` and is covered by `cover`. A hide and a sail take the coat of the species, a
/// shell the earth tone of its tissue, horn its keratin, and wet tissue its colour in the family of
/// its planet at its boldest, unless it warns; an eye keeps its own. Then the region paints over it.
pub fn colour(
    genes: &Genes,
    bone: &Bone,
    spot: &Spot,
    (own, cover): ([f32; 3], Cover),
    age: f32,
) -> [f32; 3] {
    let region = bone.region(spot);
    let lift = spot.normal.y;
    let base = match cover {
        Cover::Eye => own,
        Cover::Slick if genes.defended && own == genes.accent => own,
        Cover::Slick => natural(own, 1.0, Some(genes.family)),
        _ if region == Region::Sail => sail(genes, bone, spot, (cover, age)),
        Cover::Fur | Cover::Scales | Cover::Skin | Cover::Membrane => {
            hide(genes, bone, spot, region, age)
        }
        Cover::Shell => toward(
            natural(own, genes.vivid, Some(genes.family)),
            1.0 - genes.counter * SHELL_COUNTER * lift,
        ),
        Cover::Horn => keratin(own, genes.ground),
    };
    zoned(genes, region, spot, base, age).map(|c| c.clamp(0.0, 1.0))
}

/// Returns the coat of a hide of `genes` at `spot` on `bone` in `region` at `age`: its pattern, dark
/// marks fading under the belly and pale ones running all round, its countershading, its scars on
/// the back and the flanks, and a faint mottle. A limb is not countershaded by how its surface
/// faces: its inner side is paler instead, so the ends of a limb, hidden in its joints, do not
/// change its colour.
fn hide(genes: &Genes, bone: &Bone, spot: &Spot, region: Region, age: f32) -> [f32; 3] {
    let (q, lift) = (spot.at / genes.length, spot.normal.y);
    let under = match luma(genes.mark) > luma(genes.ground) {
        true => 1.0,
        false => ease((lift + 0.6) / 0.6),
    };
    let share = marked(genes, bone, spot) * under;
    let shaded = match bone.kind {
        PartKind::Thigh | PartKind::Shin | PartKind::Foot | PartKind::Tentacle => 0.0,
        _ => lift,
    };
    let painted = toward(
        mix(genes.ground, genes.mark, share),
        1.0 - genes.counter * shaded,
    );
    let scarred = match region {
        Region::Back | Region::Flank => wear::scar(genes, spot.at, age),
        _ => 0.0,
    };
    let mottle = 1.0 + MOTTLE * (2.0 * noise(genes.seed ^ 0x51DE, q * MOTTLES) - 1.0);
    toward(toward(painted, 1.0 + SCAR_LIGHT * scarred), mottle)
}

/// Returns the colour of `spot` on the sail, the fan or the mane `bone` of a species of `genes` at
/// `age`, covered by `cover`: the hide of the species, a band of its accent, or of its mark colour
/// on a mane of hair, and a rim darker than its root.
fn sail(genes: &Genes, bone: &Bone, spot: &Spot, (cover, age): (Cover, f32)) -> [f32; 3] {
    let flag = match cover {
        Cover::Fur => genes.mark,
        _ => genes.accent,
    };
    let band = SAIL.0 * ease((spot.along - SAIL_BAND.0) / SAIL_BAND.1);
    let body = hide(genes, bone, spot, Region::Sail, age);
    shade(mix(body, flag, band), 1.0 - SAIL.1 * ease(spot.along))
}

/// Returns `colour` with the paint of `region` over it: a pale throat, an inner limb on the belly
/// side, darker points, the stripe along the spine, and dark or worn tips on weapons.
fn zoned(genes: &Genes, region: Region, spot: &Spot, colour: [f32; 3], age: f32) -> [f32; 3] {
    let tip = ease((spot.along - TIP.0) / TIP.1);
    let crest = if genes.defended {
        genes.accent
    } else {
        genes.mark
    };
    match region {
        Region::Throat => toward(colour, 1.0 + THROAT),
        Region::Inner => toward(colour, 1.0 + genes.counter * INNER),
        Region::Foot | Region::TailTip => toward(colour, 1.0 - genes.points),
        Region::Face => toward(colour, 1.0 - genes.points * FACE_POINTS),
        Region::Crest => {
            let top = ease((spot.normal.y - CREST_LIFT) / (1.0 - CREST_LIFT));
            mix(colour, crest, CREST * top)
        }
        Region::Weapon if genes.defended => toward(colour, 1.0 - DARK_TIP * tip),
        Region::Weapon => toward(colour, 1.0 + WORN_TIP * tip * age),
        Region::Back | Region::Flank | Region::Belly | Region::Sail => colour,
    }
}
