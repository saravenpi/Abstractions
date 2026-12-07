//! The rebindable actions: their names, their keys and the conflicts between them.

use bevy::prelude::KeyCode;

use super::fixed::clashes;
use crate::settings::{Keymap, ShipKeys};

/// The name of each action, in the order of [`Bind`].
const LABELS: [&str; 38] = [
    "Forward",
    "Back",
    "Left",
    "Right",
    "Jump",
    "Sprint / boots",
    "Crouch, slide (hold)",
    "Wings (toggle)",
    "Throttle up",
    "Throttle down",
    "Turn left",
    "Turn right",
    "Roll left",
    "Roll right",
    "Thrust up",
    "Thrust down",
    "Nose down",
    "Nose up",
    "Stabiliser",
    "Cut throttle",
    "Warp or cruise",
    "Switch view",
    "Recentre view",
    "Board computer",
    "Go or stop",
    "Minimap range",
    "Open the map",
    "Drop a pin",
    "Field guide",
    "Pack, workshop",
    "Mend a part",
    "Headlight",
    "Journey",
    "Dodge roll",
    "Drop held item",
    "Dig mode",
    "Chat",
    "Fire the laser",
];

/// One rebindable action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bind {
    Forward,
    Back,
    Left,
    Right,
    Jump,
    Sprint,
    Crouch,
    Wings,
    Thrust,
    Brake,
    YawLeft,
    YawRight,
    RollLeft,
    RollRight,
    Up,
    Down,
    PitchDown,
    PitchUp,
    Assist,
    Cut,
    Warp,
    View,
    Recentre,
    Computer,
    Engage,
    Minimap,
    Map,
    Waypoint,
    Guide,
    Pack,
    Mend,
    Headlight,
    Journey,
    Dodge,
    Drop,
    DigMode,
    Chat,
    Fire,
}

impl Bind {
    /// The actions used on foot, in display order. The view key works in the ship too,
    /// and the turn keys turn the wingsuit as they turn the ship. The field guide, the pack, the
    /// drop and the field repair work on foot only. The chat opens seated too, on the same key.
    pub const FOOT: [Bind; 22] = [
        Bind::Forward,
        Bind::Back,
        Bind::Left,
        Bind::Right,
        Bind::Jump,
        Bind::Sprint,
        Bind::Crouch,
        Bind::Wings,
        Bind::YawLeft,
        Bind::YawRight,
        Bind::View,
        Bind::Minimap,
        Bind::Map,
        Bind::Waypoint,
        Bind::Guide,
        Bind::Pack,
        Bind::Drop,
        Bind::Mend,
        Bind::DigMode,
        Bind::Dodge,
        Bind::Journey,
        Bind::Chat,
    ];

    /// The actions used while seated in the ship, in display order.
    pub const SHIP: [Bind; 23] = [
        Bind::Thrust,
        Bind::Brake,
        Bind::PitchDown,
        Bind::PitchUp,
        Bind::YawLeft,
        Bind::YawRight,
        Bind::RollLeft,
        Bind::RollRight,
        Bind::Up,
        Bind::Down,
        Bind::Assist,
        Bind::Cut,
        Bind::Warp,
        Bind::Headlight,
        Bind::Fire,
        Bind::View,
        Bind::Recentre,
        Bind::Computer,
        Bind::Engage,
        Bind::Minimap,
        Bind::Map,
        Bind::Waypoint,
        Bind::Journey,
    ];

    /// Returns the name of the action.
    pub fn label(self) -> &'static str {
        LABELS[self as usize]
    }

    /// Returns the key of the action inside `keys`, for reading or writing.
    pub fn slot(self, keys: &mut Keymap) -> &mut KeyCode {
        match self {
            Bind::Forward => &mut keys.forward,
            Bind::Back => &mut keys.back,
            Bind::Left => &mut keys.left,
            Bind::Right => &mut keys.right,
            Bind::Jump => &mut keys.jump,
            Bind::Sprint => &mut keys.sprint,
            Bind::Crouch => &mut keys.crouch,
            Bind::Wings => &mut keys.wings,
            Bind::View => &mut keys.view,
            Bind::Recentre => &mut keys.recentre,
            Bind::Minimap => &mut keys.minimap,
            Bind::Map => &mut keys.map,
            Bind::Waypoint => &mut keys.waypoint,
            Bind::Guide => &mut keys.guide,
            Bind::Pack => &mut keys.pack,
            Bind::Drop => &mut keys.drop,
            Bind::Mend => &mut keys.mend,
            Bind::Journey => &mut keys.journey,
            Bind::Dodge => &mut keys.dodge,
            Bind::DigMode => &mut keys.dig_mode,
            Bind::Chat => &mut keys.chat,
            Bind::Computer => &mut keys.computer,
            Bind::Engage => &mut keys.engage,
            ship => ship.ship_slot(&mut keys.ship).expect("a ship key"),
        }
    }

    /// Returns the key of a ship action inside `ship`, or nothing for an action on foot.
    fn ship_slot(self, ship: &mut ShipKeys) -> Option<&mut KeyCode> {
        Some(match self {
            Bind::Thrust => &mut ship.throttle_up,
            Bind::Brake => &mut ship.throttle_down,
            Bind::PitchDown => &mut ship.pitch_down,
            Bind::PitchUp => &mut ship.pitch_up,
            Bind::YawLeft => &mut ship.turn_left,
            Bind::YawRight => &mut ship.turn_right,
            Bind::RollLeft => &mut ship.bank_left,
            Bind::RollRight => &mut ship.bank_right,
            Bind::Up => &mut ship.rise,
            Bind::Down => &mut ship.sink,
            Bind::Assist => &mut ship.assist,
            Bind::Cut => &mut ship.cut,
            Bind::Warp => &mut ship.warp,
            Bind::Headlight => &mut ship.headlight,
            Bind::Fire => &mut ship.fire,
            _ => return None,
        })
    }

    /// Returns the key bound to the action.
    pub fn key(self, keys: &Keymap) -> KeyCode {
        let mut copy = *keys;
        *self.slot(&mut copy)
    }
}

/// Returns true when `first` and `second` are never used at the same moment: a turn key of the
/// wingsuit acts only in the air with the wings spread, the pack and the drop only out of it.
fn apart(first: Bind, second: Bind) -> bool {
    let turn = |bind| matches!(bind, Bind::YawLeft | Bind::YawRight);
    let ground = |bind| matches!(bind, Bind::Pack | Bind::Drop);
    (turn(first) && ground(second)) || (ground(first) && turn(second))
}

/// Returns every pair of actions that share a key while both are in use: two actions on foot,
/// or two actions in the ship. An action on foot and one in the ship may share a key, and so may
/// a turn of the wingsuit and the pack or the drop, as Q and E are by default.
pub fn conflicts(keys: &Keymap) -> Vec<(Bind, Bind)> {
    let mut pairs = Vec::new();
    for group in [&Bind::FOOT[..], &Bind::SHIP[..]] {
        for (at, &first) in group.iter().enumerate() {
            let same = |other: &&Bind| other.key(keys) == first.key(keys) && !apart(first, **other);
            pairs.extend(
                group[at + 1..]
                    .iter()
                    .filter(same)
                    .map(|&other| (first, other)),
            );
        }
    }
    pairs
}

/// Returns true when `bind` shares its key with another action of the same group, or sits on a
/// key that no setting moves.
pub fn conflicted(keys: &Keymap, bind: Bind) -> bool {
    let fixed = clashes(keys).iter().any(|(on, _)| *on == bind);
    fixed
        || conflicts(keys)
            .iter()
            .any(|(first, second)| *first == bind || *second == bind)
}
