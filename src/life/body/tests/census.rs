//! What the near and the far look of a part are made of, for the message of a test that finds them
//! apart: how many of their samples lie in each region of the body, how bright those are, and the
//! darkest and the brightest sample.

use bevy::math::Vec3;

use crate::life::Species;
use crate::life::body::fine::zone::{Bone, Region};
use crate::life::body::fine::{bare, far};

/// One sample of a look: its place and its normal in the frame of the part, and its colour.
type Sample = (Vec3, Vec3, [f32; 3]);

/// Returns the count and the mean brightness of `samples` of part `index` of `species` in each
/// region, then the least and the most brightness of a sample and the mean of how far up, to the
/// right and to the tail they face.
fn tally(species: &Species, index: usize, samples: &[Sample]) -> String {
    let bone = Bone::of(&species.body, index);
    let light = |c: &[f32; 3]| c.iter().sum::<f32>() / 3.0;
    let mut regions: Vec<(Region, usize, f32)> = Vec::new();
    let (mut least, mut most, mut facing) = (f32::MAX, f32::MIN, Vec3::ZERO);
    for (p, n, colour) in samples {
        let spot = bone.spot(index as u8, *p, *n);
        let region = bone.region(&spot);
        let at = regions.iter().position(|r| r.0 == region);
        let at = at.unwrap_or_else(|| {
            regions.push((region, 0, 0.0));
            regions.len() - 1
        });
        regions[at].1 += 1;
        regions[at].2 += light(colour);
        (least, most) = (least.min(light(colour)), most.max(light(colour)));
        facing += spot.normal / samples.len().max(1) as f32;
    }
    let means = regions.iter().map(|r| (r.0, r.1, r.2 / r.1 as f32));
    let means: Vec<(Region, usize, f32)> = means.collect();
    format!("{means:?}, from {least} to {most}, facing {facing}")
}

/// Returns what the near look and the far look of part `index` of `species` are made of, or a few
/// words for a part with no tissue.
pub fn census(species: &Species, index: usize) -> String {
    let (Some(skin), Some(soup)) = (bare(species, index), far(species, index)) else {
        return "no tissue".into();
    };
    let near = skin.points.iter().zip(&skin.normals).zip(&skin.colours);
    let near: Vec<Sample> = near.map(|((p, n), c)| (*p, *n, *c)).collect();
    let centre = |c: &[Vec3; 3]| (c[0] + c[1] + c[2]) / 3.0;
    let faces = soup.faces.iter();
    let afar: Vec<Sample> = faces
        .map(|f| (centre(&f.corners), f.normal, f.colour))
        .collect();
    let part = &species.body.parts[index];
    format!(
        "size {}, taper {}, side {}\nnear {}\nafar {}",
        part.size,
        part.taper,
        part.side,
        tally(species, index, &near),
        tally(species, index, &afar)
    )
}
