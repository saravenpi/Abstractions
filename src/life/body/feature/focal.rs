//! Picking the focal feature: the first wanted feature the body already draws is enlarged by its
//! danger, else the first one that grows. A body that wants none, or has room for none, is told by the
//! most telling feature it already has, at its plain size.

use bevy::math::Vec3;

use super::super::make::Make;
use super::super::{Body, Part, PartKind, ShapeKind};
use super::grow::grow;
use super::tune::GAIN;
use super::{FeatureKind, Focal};

/// A kind of focal feature, and what each of its parts is: their kind, their shape where it matters,
/// and the kind of the part they grow from.
type Drawn = (FeatureKind, PartKind, Option<ShapeKind>, PartKind);

/// What the parts of each focal feature are. Spines are horns that grow anywhere but on the head.
const DRAWN: [Drawn; 9] = [
    (FeatureKind::Horn, PartKind::Horn, None, PartKind::Head),
    (
        FeatureKind::Crest,
        PartKind::Plate,
        Some(ShapeKind::Fan),
        PartKind::Head,
    ),
    (
        FeatureKind::Mane,
        PartKind::Plate,
        Some(ShapeKind::Fan),
        PartKind::Neck,
    ),
    (
        FeatureKind::Club,
        PartKind::Plate,
        Some(ShapeKind::Ball),
        PartKind::Tail,
    ),
    (FeatureKind::Plate, PartKind::Plate, None, PartKind::Torso),
    (FeatureKind::Spike, PartKind::Horn, None, PartKind::Tail),
    (FeatureKind::Spike, PartKind::Horn, None, PartKind::Torso),
    (FeatureKind::Spike, PartKind::Horn, None, PartKind::Segment),
    (FeatureKind::Gland, PartKind::Blob, None, PartKind::Head),
];

/// Features a body is told by when it wants none it can draw, most telling first.
const FALLBACK: [FeatureKind; 10] = [
    FeatureKind::Horn,
    FeatureKind::Spike,
    FeatureKind::Plate,
    FeatureKind::Crest,
    FeatureKind::Club,
    FeatureKind::Mane,
    FeatureKind::Jaw,
    FeatureKind::Tail,
    FeatureKind::Neck,
    FeatureKind::Gland,
];

/// Gives the body in `m` its focal feature: the first of `wants` it draws or can grow, drawn
/// `1 + GAIN * danger` times its plain size, else the first of [`FALLBACK`] it draws, at its plain size.
pub fn crown(m: &mut Make, wants: &[FeatureKind], danger: f32) {
    let f = 1.0 + GAIN * danger;
    let grown = wants
        .iter()
        .find_map(|&kind| pick(m, kind, f).map(|parts| (kind, parts, f)));
    let picked = grown.or_else(|| fallback(&m.kit.body));
    if let Some((kind, parts, scale)) = picked {
        set(m, kind, parts, scale);
    }
}

/// Returns the parts of the focal feature `kind` of the body in `m`, `f` times its plain size: the ones
/// it draws, enlarged, or else the ones it grows. Nothing when it can do neither. A ridge of spines is
/// always grown, whatever spikes the body draws elsewhere: a pair of spikes on the tip of the tail is
/// no ridge, and a body that wants a ridge was told by those two spikes alone.
fn pick(m: &mut Make, kind: FeatureKind, f: f32) -> Option<Vec<u8>> {
    let drawn = found(&m.kit.body, kind).filter(|_| kind != FeatureKind::Spike);
    match drawn {
        Some(parts) => {
            enlarge(m, &parts, f);
            Some(parts)
        }
        None => grow(m, kind, f),
    }
}

/// Returns the first feature of [`FALLBACK`] `body` draws, its parts, and a scale of 1.
fn fallback(body: &Body) -> Option<(FeatureKind, Vec<u8>, f32)> {
    let mut kinds = FALLBACK.into_iter();
    kinds.find_map(|kind| found(body, kind).map(|parts| (kind, parts, 1.0)))
}

/// Returns the parts of `body` that draw the feature `kind`, or nothing when none does. A tail, a neck,
/// a jaw or a gland counts only when the body lists it: a short neck is no feature.
fn found(body: &Body, kind: FeatureKind) -> Option<Vec<u8>> {
    let listed = body.features.iter().any(|f| f.kind == kind);
    let plain = matches!(
        kind,
        FeatureKind::Tail | FeatureKind::Neck | FeatureKind::Jaw | FeatureKind::Gland
    );
    let chain = match kind {
        FeatureKind::Tail => body.tail.as_ref(),
        FeatureKind::Neck => body.neck.as_ref(),
        _ => None,
    };
    let linked = |i: usize| chain.is_some_and(|c| c.parts.contains(&(i as u8)));
    let drawn = |i: &usize| draws(body, *i, kind) || linked(*i);
    let parts: Vec<u8> = (0..body.parts.len())
        .filter(drawn)
        .map(|i| i as u8)
        .collect();
    (!parts.is_empty() && (listed || !plain)).then_some(parts)
}

/// Returns whether part `index` of `body` draws the feature `kind` by [`DRAWN`]. A jaw is any jaw. A
/// crest stands on the midline: the pair of ear frills of a grazer or a browser is no crest, since it
/// points out sideways and adds nothing to the outline seen from the side.
fn draws(body: &Body, index: usize, kind: FeatureKind) -> bool {
    let part = &body.parts[index];
    let host = part.parent.map(|p| body.parts[usize::from(p)].kind);
    let midline = kind != FeatureKind::Crest || part.side == 0;
    let fits = |(k, made, shape, from): &Drawn| {
        *k == kind
            && part.kind == *made
            && shape.is_none_or(|s| s == part.shape)
            && host == Some(*from)
    };
    (midline && DRAWN.iter().any(fits)) || (kind == FeatureKind::Jaw && part.kind == PartKind::Jaw)
}

/// Draws `parts` of the body in `m` `f` times as long, a spine a little thicker too, each seated anew in
/// the part it grows from so it stays as deep as its new size needs.
fn enlarge(m: &mut Make, parts: &[u8], f: f32) {
    if f <= 1.0 {
        return;
    }
    for &index in parts {
        let part = m.kit.body.parts[usize::from(index)];
        let girth = match part.shape {
            ShapeKind::Spike => f.sqrt(),
            _ => 1.0,
        };
        let big = Part {
            size: part.size * Vec3::new(girth, f, girth),
            ..part
        };
        let socket = m.kit.socket(part.parent, &big);
        m.kit.body.parts[usize::from(index)] = Part { socket, ..big };
    }
}

/// Makes `parts` of the body in `m` its focal feature of `kind`, drawn `scale` times its plain size,
/// and lists the feature if the body did not list it yet.
fn set(m: &mut Make, kind: FeatureKind, parts: Vec<u8>, scale: f32) {
    let body = &m.kit.body;
    let listed = body.features.iter().any(|f| f.kind == kind);
    let size = |i: &u8| body.parts[usize::from(*i)].size.max_element();
    let longest = parts.iter().map(size).fold(0.0, f32::max);
    let tissue = body.parts[usize::from(parts[0])].tissue;
    if !listed {
        m.kit.feature(kind, longest, tissue);
    }
    m.kit.body.focal = Some(Focal { kind, parts, scale });
}
