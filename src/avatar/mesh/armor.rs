//! Worn armor: plates laid over the segments of the body, in the colour of their mineral.
//!
//! Each piece is a few chamfered plates in the frame of one segment, a little proud of the shell
//! under it, so it moves with the limb and never opens a gap. Head armour sits on the helmet, a
//! chestplate on the torso and both upper arms, greaves on the hips, thighs and shins, and boots
//! on both feet. Limb plates are written for the right side and mirrored for the left.

use super::tones::{Tones, soup};
use crate::avatar::rig::Seg;
use crate::craft::armor::ArmorSlot;
use crate::skin::Soup;

/// Returns the head armour in the frame of the head, plates laid over the sealed helmet: a crown,
/// a brow over the visor, a nape plate, a cheek guard on each side behind the visor and a crest.
/// The visor, the speaker grille, the vents and the lamp stay bare.
fn helmet(t: &Tones) -> Vec<(Seg, Soup)> {
    let shell = [
        t.plate([0.0, 0.345, 0.01], [0.13, 0.022, 0.125]),
        t.strip([0.0, 0.296, -0.137], [0.15, 0.018, 0.03]),
        t.plate([0.0, 0.2, 0.157], [0.12, 0.11, 0.014]),
        t.plate([0.17, 0.075, 0.0], [0.014, 0.045, 0.07]),
        t.plate([-0.17, 0.075, 0.0], [0.014, 0.045, 0.07]),
        t.strip([0.0, 0.372, 0.02], [0.012, 0.016, 0.1]),
    ];
    vec![(Seg::Head, soup(&shell))]
}

/// Returns the chestplate: a breast, a belly, a back plate and a yoke on the torso with an
/// emitter on the breast, and a pauldron over each shoulder. The back plate ends 140 mm behind
/// the spine, where a backpack starts.
fn cuirass(t: &Tones) -> Vec<(Seg, Soup)> {
    let trunk = [
        t.plate([0.0, 0.28, -0.131], [0.13, 0.085, 0.011]),
        t.plate([0.0, 0.14, -0.1], [0.08, 0.045, 0.012]),
        t.plate([0.0, 0.225, 0.132], [0.135, 0.112, 0.008]),
        t.plate([0.0, 0.388, 0.0], [0.16, 0.012, 0.095]),
        t.strip([0.0, 0.3, -0.144], [0.035, 0.035, 0.004]),
    ];
    let pauldron = soup(&[
        t.plate([0.05, -0.02, 0.0], [0.052, 0.07, 0.092]),
        t.strip([0.104, -0.02, 0.0], [0.004, 0.022, 0.06]),
    ]);
    vec![
        (Seg::Torso, soup(&trunk)),
        (Seg::UpperArmL, pauldron.clone().mirrored()),
        (Seg::UpperArmR, pauldron),
    ]
}

/// Returns the greaves: a plate before and behind the hips, a cuisse on the front and the outside
/// of each thigh, and a knee cap and a shin guard on each shin.
fn greaves(t: &Tones) -> Vec<(Seg, Soup)> {
    let hips = [
        t.plate([0.0, 0.0, -0.11], [0.08, 0.045, 0.008]),
        t.plate([0.0, -0.01, 0.114], [0.1, 0.05, 0.008]),
    ];
    let cuisse = soup(&[
        t.plate([0.0, -0.17, -0.058], [0.052, 0.11, 0.012]),
        t.plate([0.09, -0.17, 0.0], [0.008, 0.12, 0.07]),
    ]);
    let shin = soup(&[
        t.plate([0.0, -0.06, -0.082], [0.05, 0.048, 0.012]),
        t.plate([0.0, -0.2, -0.094], [0.06, 0.1, 0.01]),
        t.strip([0.0, -0.06, -0.096], [0.03, 0.012, 0.003]),
    ]);
    vec![
        (Seg::Pelvis, soup(&hips)),
        (Seg::ThighL, cuisse.clone().mirrored()),
        (Seg::ThighR, cuisse),
        (Seg::ShinL, shin.clone()),
        (Seg::ShinR, shin),
    ]
}

/// Returns the boots: a toe cap with a strip across it and a heel guard on each foot, all above
/// the sole and its nozzle.
fn sabatons(t: &Tones) -> Vec<(Seg, Soup)> {
    let boot = soup(&[
        t.plate([0.0, -0.04, -0.125], [0.088, 0.046, 0.045]),
        t.plate([0.0, -0.045, 0.094], [0.07, 0.04, 0.012]),
        t.strip([0.0, 0.008, -0.125], [0.05, 0.004, 0.03]),
    ]);
    vec![(Seg::BootL, boot.clone()), (Seg::BootR, boot)]
}

/// Builds the armor piece worn in `slot` in the colours `tones`: the triangles it lays over each
/// segment it covers, in the frame of that segment.
pub fn armor(slot: ArmorSlot, tones: &Tones) -> Vec<(Seg, Soup)> {
    match slot {
        ArmorSlot::Head => helmet(tones),
        ArmorSlot::Chest => cuirass(tones),
        ArmorSlot::Legs => greaves(tones),
        ArmorSlot::Boots => sabatons(tones),
    }
}
