//! The plain skull of a kin of head, before the dice and the size of a species change it. A skull is
//! a wedge, widest and deepest at the back and narrowing to the incisors (Cuyer, Artistic Anatomy of
//! Animals, <https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>), not a ball.

/// What the tip of a muzzle carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nose {
    /// Hide to the tip, with nostrils on top, as a reptile.
    Bare,
    /// A dark bare pad with nostrils at its sides, the rhinarium of a mammal
    /// (<https://en.wikipedia.org/wiki/Rhinarium>).
    Pad,
    /// A horny bill over the front of the muzzle.
    Bill,
}

/// The plain skull of one kin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Length of the head over the length its builder asks for.
    pub long: f32,
    /// Width of the head over its plain length.
    pub wide: f32,
    /// Height of the head over its plain length, the lower jaw included.
    pub deep: f32,
    /// Share of the plain length the muzzle takes, from the nose to the eye.
    pub muzzle: f32,
    /// Width and depth of the tip of the muzzle over those of the head.
    pub tip: [f32; 2],
    /// How deep the stop is, the step from the bridge of the nose up to the forehead: 0 is a
    /// straight profile, 1 a strong step, under 0 a convex nose.
    pub stop: f32,
    /// How far the cheekbones flare out of a parallel muzzle: 0 is a plain wedge.
    pub cheek: f32,
    /// How square the sections are: 2 is round.
    pub power: f32,
    /// Length of an ear over the height of the head, 0 for none.
    pub ear: f32,
    /// Radians from the side of the skull up to where an ear stands: a quarter turn is the top.
    pub splay: f32,
    /// Radians the head hangs under level at rest.
    pub carry: f32,
    /// What the tip of the muzzle carries.
    pub nose: Nose,
}

impl Shape {
    /// Returns the skull of `[long, wide, deep]`, `[muzzle, tip width, tip depth]`,
    /// `[stop, cheek, power]`, `[ear, splay, carry]` and `nose`.
    pub(super) const fn of(
        size: [f32; 3],
        snout: [f32; 3],
        form: [f32; 3],
        ear: [f32; 3],
        nose: Nose,
    ) -> Self {
        Self {
            long: size[0],
            wide: size[1],
            deep: size[2],
            muzzle: snout[0],
            tip: [snout[1], snout[2]],
            stop: form[0],
            cheek: form[1],
            power: form[2],
            ear: ear[0],
            splay: ear[1],
            carry: ear[2],
            nose,
        }
    }
}
