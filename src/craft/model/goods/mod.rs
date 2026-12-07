//! The goods: wood, the tissues of animals and the supplies a robot makes, each a table of parts
//! about half a metre across.

mod device;
mod plane;
mod supply;
mod tissue;
mod wood;

pub use device::device;

use super::{Fit, Part, Skin, Tri, lay};
use crate::craft::matter::{Class, WoodKind};

/// Returns the triangles of `parts` drawn with `palette`.
fn drawn(parts: &[Part], palette: &[Skin]) -> Vec<Tri> {
    let mut out = Vec::with_capacity(600);
    lay(&mut out, parts, palette, &Fit::SAME);
    out
}

/// Returns the triangles of a piece of wood of `kind`.
pub fn wood(kind: WoodKind) -> Vec<Tri> {
    let parts = match kind {
        WoodKind::Log => wood::LOG,
        WoodKind::Plank => wood::PLANK,
        WoodKind::Stick => wood::STICK,
        WoodKind::Charcoal => wood::CHARCOAL,
    };
    drawn(parts, &[])
}

/// Returns the triangles of a tissue of `class`.
pub fn tissue(class: Class) -> Vec<Tri> {
    let parts = match class {
        Class::Hide => tissue::HIDE,
        Class::Bone => tissue::BONE,
        Class::Antler => tissue::ANTLER,
        Class::Cuticle => tissue::CUTICLE,
        Class::Keratin => tissue::KERATIN,
        Class::Wood => tissue::FIBRE,
        Class::Glass => tissue::GLASS,
        Class::Resin => tissue::RESIN,
        Class::Gland => tissue::GLAND,
    };
    drawn(parts, &[])
}

/// Returns the triangles of a pouch of powder whose dust is `dust`.
pub fn charge(dust: Skin) -> Vec<Tri> {
    drawn(supply::CHARGE, &[dust])
}

/// Returns the triangles of a cartridge whose bullet is `tip`.
pub fn bullet(tip: Skin) -> Vec<Tri> {
    drawn(supply::BULLET, &[tip])
}

/// Returns the triangles of a chest.
pub fn chest() -> Vec<Tri> {
    drawn(supply::CHEST, &[])
}

/// Returns the triangles of a torch.
pub fn torch() -> Vec<Tri> {
    drawn(supply::TORCH, &[])
}

/// Returns every table of the goods.
#[cfg(test)]
pub(super) fn tables() -> Vec<&'static [Part]> {
    [
        &wood::TABLES[..],
        &tissue::TABLES[..],
        &supply::TABLES[..],
        &device::TABLES[..],
    ]
    .concat()
}
