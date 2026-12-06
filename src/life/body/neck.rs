//! Necks: a chain of links from the chest to the back of the skull, and the head hung at its end.
//! The links follow the line of `spine`: broad at the chest, waisted, flared again into the jaw,
//! with a smooth top line over a hanging throat. The last link runs on into the head through its
//! back and underside, as the atlas meets the occipital condyles, so the head hangs forward of and
//! over the end of the neck instead of being skewered through its middle.

mod spine;

use bevy::math::{Quat, Vec2, Vec3};

use self::spine::{Ask, Spine};
use super::frame::{aim, frame};
use super::head::{Face, hang};
use super::make::Make;
use super::piece::piece;
use super::trunk::BEND;
use super::tune::{
    CARRIAGE, LATCH, NECK, NECK_CLEAR, NECK_FLAT, NECK_GIRTH, NECK_PITCH, NECK_REACH, NECK_ROOM,
    NECK_VARY, NECK_WAIST, STUB,
};
use super::{FeatureKind, Part, PartKind, ShapeKind};

/// Returns the width and depth at the chest and the length of a neck of plain length `length`
/// under part `parent` of the body in `m`: deeper than wide and half as deep at its root as the
/// chest it leaves, deeper on a predator and longer on a grazer (`NECK_GIRTH`, `NECK_REACH`), and
/// never so short that the head would sit in the chest.
fn girth(m: &Make, parent: u8, length: f32) -> (Vec2, f32) {
    let host = m.kit.body.parts[usize::from(parent)].size;
    let thick = m.diet(NECK_GIRTH);
    let wide = (NECK.0 * m.t.size * m.t.hide).max(NECK_FLAT * NECK.1 * host.y);
    let length = (length * m.diet(NECK_REACH)).max(0.5 * wide + NECK_CLEAR * host.z);
    let wide = wide.min(0.8 * length);
    let deep = (NECK.1 * host.y * thick).min(0.8 * length).max(wide);
    (Vec2::new(wide, deep), length)
}

/// Returns the girth at the waist and at the throat-latch, over the girth at the chest, of a neck
/// of `count` links and girth `girth` at the chest under a head of extent `head`, drawn with the
/// dice of the species in `m`: the throat-latch is as deep as the back of the head allows, and the
/// waist is narrower than both ends.
fn form(m: &mut Make, count: usize, girth: Vec2, head: Vec3) -> (f32, f32) {
    let latch = (LATCH.0 * head.y / girth.y.max(1e-4)).min(LATCH.1) * m.vary(NECK_VARY);
    let share = match count > 2 {
        true => NECK_WAIST.1,
        false => NECK_WAIST.0,
    };
    (share * latch.min(1.0) * m.vary(NECK_VARY), latch)
}

/// Returns the links of `spine` under a part turned `turn` in the body frame, the first at `socket`
/// in its frame, of width and depth `girth` at the chest. Each next link hangs from the tip of the
/// one before it.
fn links(spine: &Spine, (socket, turn): (Vec3, Quat), girth: Vec2) -> Vec<Part> {
    let (mut above, mut at) = (turn, socket);
    let mut out = Vec::with_capacity(spine.dirs.len());
    let laid = spine.dirs.iter().zip(&spine.lengths).zip(&spine.girths);
    for ((&dir, &long), &(root, tip)) in laid {
        let world = aim(dir);
        let size = Vec3::new(girth.x * root, long, girth.y * root);
        let link = piece(PartKind::Neck, ShapeKind::Taper, size)
            .at(at)
            .turned(above.inverse() * world)
            .of(0, tip / root.max(1e-4));
        out.push(link);
        (above, at) = (world, Vec3::new(0.0, -long, 0.0));
    }
    out
}

/// Returns the spine `ask` lays, with the `asked` links its builder asked for instead when the
/// links added for a waist would leave the first shorter than [`STUB`] of the width of the neck: a
/// stub sunk in the chest, from which the next link starts inside the torso.
fn lay(ask: Ask, asked: usize) -> Spine {
    let spine = Spine::lay(&ask);
    let stub = spine
        .lengths
        .first()
        .is_some_and(|&l| l < STUB * ask.girth.x);
    match ask.count > asked && stub {
        true => Spine::lay(&Ask {
            count: asked,
            ..ask
        }),
        false => spine,
    }
}

/// Adds a neck of `count` links and plain length `length` under `parent`, from `socket` along `dir`
/// in its frame, and a head of plain length `skull` at its end. A neck asked for one link gets two
/// when the body has room and neither is a stub, so it can have a waist. The guild shortens, deepens
/// and lowers the neck of a predator and lengthens and raises the neck of a grazer (`NECK_REACH`,
/// `NECK_GIRTH`, `NECK_PITCH`); the head pitches with the end of the neck and hangs by the carriage
/// of its kin and its diet (`CARRIAGE`). Returns the index of the head.
pub fn neck(
    m: &mut Make,
    parent: u8,
    (socket, dir): (Vec3, Vec3),
    (count, length): (usize, f32),
    skull: f32,
) -> u8 {
    let (_, turn) = frame(&m.kit.body.parts, usize::from(parent));
    let (girth, length) = girth(m, parent, length);
    let asked = count;
    let count = count.max(1 + usize::from(m.kit.fits(NECK_ROOM)));
    let (size, code) = Face::draw(m, skull);
    let ask = Ask {
        dir: turn * Quat::from_rotation_x(m.diet(NECK_PITCH)) * dir,
        count,
        length,
        girth,
        form: form(m, count, girth, size),
        head: size,
        hang: m.kin.shape().carry + m.diet(CARRIAGE),
    };
    let spine = lay(ask, asked);
    let laid = links(&spine, (socket, turn), girth);
    let chain = m.kit.chain(Some(parent), &laid, BEND);
    let tip = chain.parts.last().copied().unwrap_or(parent);
    m.kit.body.neck = Some(chain);
    if length > 0.3 * m.t.size {
        m.kit.feature(FeatureKind::Neck, length, 0);
    }
    let reach = Vec3::NEG_Y * spine.lengths.last().copied().unwrap_or(0.0);
    hang(m, tip, (reach, spine.head), (size, code))
}
