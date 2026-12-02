//! The skin of a pill button: how much it stands out. A skin adds no painter of its own. It
//! picks among the marks of `ui::style`, which paints every button: `Primary` for the filled
//! white pill, `Filled` for a pill that rests on glass, neither for a clear one. Focus is shown
//! by the fill, never by a ring.

use bevy::prelude::*;

use crate::ui::style::{Filled, Tone};

/// Which pill a button is: how much it stands out.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Skin {
    /// The main action of its group: a filled white pill with ink text. One a group at most.
    Primary,
    /// Any other action: a pill that rests on glass.
    #[default]
    Glass,
    /// A quiet action that many siblings repeat, such as one in each row: clear at rest, its
    /// label dimmed until it is the current one.
    Ghost,
    /// A destructive action: a glass pill. The interface has no hue, so its wording and the
    /// dialog that confirms it mark it.
    Danger,
}

impl Skin {
    /// Returns the tone of the label and of the picture of the pill.
    pub fn tone(self) -> Tone {
        match self {
            Skin::Primary => Tone::Accent,
            Skin::Glass => Tone::Plain,
            Skin::Ghost => Tone::Muted,
            Skin::Danger => Tone::Danger,
        }
    }

    /// Returns whether the pill is the primary action of its group.
    pub fn primary(self) -> bool {
        self == Skin::Primary
    }

    /// Returns whether the pill rests on a fill.
    pub fn rests_on_glass(self) -> bool {
        matches!(self, Skin::Glass | Skin::Danger)
    }
}

/// Gives a new glass pill the fill it rests on.
pub(in crate::ui) fn rest(add: On<Add<Skin>>, skins: Query<&Skin>, mut commands: Commands) {
    if skins
        .get(add.entity)
        .is_ok_and(|skin| skin.rests_on_glass())
    {
        commands.entity(add.entity).insert(Filled);
    }
}
