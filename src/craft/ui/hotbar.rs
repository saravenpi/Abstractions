//! The hotbar: six slots at the bottom centre of the game, black and white, the held one
//! lit and marked by the accent bar along its foot, each with its number in its top left corner,
//! the 24 pixel icon of its tool in its middle and a thin wear bar under the icon. The slots keep
//! a very light fill, so a full slot and an empty one read apart; the numbers carry the HUD
//! shadow. Beside a held gun that fires special rounds, a line names the rounds loaded, the ones
//! picked next, and the key that picks them.

use bevy::prelude::*;

use super::glyph::{HUD, wear_bar};
use super::here::Here;
use super::models::ItemPreview;
use super::render3d::preview_badge;
use crate::craft::gun::load::round_name;
use crate::craft::gun::reload::LOAD_KEY;
use crate::craft::gun::{LOADS, Load, fits};
use crate::craft::pack::{Pack, SLOTS, SlotEntry};
use crate::player::Squared;
use crate::screens::{Screen, in_control};
use crate::space::on_foot;
use crate::ui::{OverWorld, Role, key_hint, text, theme};

/// Side in pixels of one slot, which is also the height of the hotbar the prompt line stands above.
pub const SIDE: f32 = 56.0;

/// Height in pixels of the accent bar that marks the held slot.
const MARK: f32 = theme::S1;

/// Width in pixels of the wear bar of a slot.
pub const BAR: f32 = 32.0;

/// Pixels between the icon of a slot and its wear bar.
pub const GAP: f32 = theme::S1;

/// Distance in pixels of the number of a slot from its top left corner.
pub const NUMBER: f32 = theme::S1;

/// Marks the row of slots.
#[derive(Component)]
struct Hotbar;

/// Spawns the empty hotbar for the world being entered.
fn spawn(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(theme::EDGE),
        width: percent(100),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        ..default()
    };
    commands.spawn((
        Hotbar,
        OverWorld,
        DespawnOnExit(Screen::Gameplay),
        node,
        Pickable::IGNORE,
        Visibility::Hidden,
    ));
}

/// Returns the place of the number of a slot: in its top left corner, out of the way of the icon
/// centred under it.
fn corner() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(NUMBER),
        top: px(NUMBER),
        ..default()
    }
}

/// Returns the bar along the foot of a slot: the accent while `held`, else clear.
fn accent(held: bool) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            bottom: px(0),
            width: percent(100),
            height: px(MARK),
            ..default()
        },
        BackgroundColor([Color::NONE, theme::ACCENT][usize::from(held)]),
    )
}

/// Visual payload of one HUD hotbar slot.
enum HudSlot {
    Tool(ItemPreview, f32),
    Gun(ItemPreview, u8, u8),
    Stack(ItemPreview, u16),
}

/// Returns one slot: number, 3D thumbnail, and wear/ammo/count indicator, marked while `held`.
fn slot(at: usize, item: Option<HudSlot>, (held, drawn): (bool, bool)) -> impl Bundle {
    let node = Node {
        width: px(SIDE),
        height: px(SIDE),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(GAP),
        ..default()
    };
    let back = match item.is_some() {
        true => theme::SLOT_FULL,
        false => theme::SLOT_EMPTY,
    };
    let ink = [theme::TEXT_2, theme::TEXT][usize::from(held && drawn)];
    let spawn = SpawnWith(move |parent: &mut ChildSpawner| {
        parent.spawn((text(format!("{}", at + 1), Role::Small, ink), corner()));
        match item {
            Some(HudSlot::Tool(p, worn)) => {
                parent.spawn(preview_badge(p, HUD, true));
                parent.spawn(wear_bar(BAR, worn));
            }
            Some(HudSlot::Gun(p, loaded, cap)) => {
                parent.spawn(preview_badge(p, HUD, true));
                let col = if loaded == 0 {
                    theme::WARN
                } else {
                    theme::ACCENT
                };
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(3),
                        bottom: px(4),
                        ..default()
                    },
                    text(format!("{loaded}/{cap}"), Role::Small, col),
                ));
            }
            Some(HudSlot::Stack(p, count)) => {
                parent.spawn(preview_badge(p, HUD, true));
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(3),
                        bottom: px(4),
                        ..default()
                    },
                    text(format!("{count}"), Role::Small, theme::TEXT),
                ));
            }
            None => {}
        }
        parent.spawn(accent(held));
    });
    (node, BackgroundColor(back), Children::spawn(spawn))
}

/// Returns the line beside the slots that names the rounds in the held gun, in plain words, and
/// the one picked for the next reload when it differs: "poison bullets", or "bullets, fire bullets
/// next". A gun that fires only its plain round has none.
pub fn rounds_line(pack: &Pack) -> Option<String> {
    let gun = pack.held_gun()?;
    let ammo = gun.kind.stats().ammo;
    LOADS
        .iter()
        .any(|load| *load != Load::Plain && fits(gun.kind, *load))
        .then_some(())?;
    let now = round_name(ammo, gun.load);
    Some(match gun.pick == gun.load {
        true => format!("{now}s"),
        false => format!("{now}s, {}s next", round_name(ammo, gun.pick)),
    })
}

/// Draws the slots again when the pack changes or the held item is drawn or slung, with the line
/// of the rounds of the held gun and the key that picks the next.
fn fill(
    (pack, squared): (Res<Pack>, Res<Squared>),
    here: Here,
    bars: Query<Entity, With<Hotbar>>,
    mut commands: Commands,
) {
    let place = here.place();
    let resolve = |at: usize| -> Option<HudSlot> {
        let entry = pack.grid[at].as_ref()?;
        let preview = ItemPreview::from_slot(&pack, entry)?;
        Some(match *entry {
            SlotEntry::Tool(id) => HudSlot::Tool(preview, pack.item(id)?.worn(&place).0),
            SlotEntry::Gun(id) => {
                let g = pack.gun(id)?;
                HudSlot::Gun(preview, g.loaded, g.kind.stats().capacity)
            }
            SlotEntry::Armor(id) => HudSlot::Tool(preview, pack.armor(id)?.wear),
            SlotEntry::Stack { count, .. } => HudSlot::Stack(preview, count),
        })
    };
    for bar in &bars {
        commands.entity(bar).despawn_children();
        let slots: Vec<_> = (0..SLOTS)
            .map(|at| slot(at, resolve(at), (at == pack.bar.held, squared.drawn)))
            .collect();
        let rounds = rounds_line(&pack);
        commands.entity(bar).with_children(|parent| {
            for one in slots {
                parent.spawn(one);
            }
            if let Some(words) = rounds {
                parent.spawn(key_hint(words, LOAD_KEY));
            }
        });
    }
}

/// Shows the hotbar while the player controls the robot on foot.
fn show(
    In(control): In<bool>,
    foot: Option<Res<crate::space::Location>>,
    mut bars: Query<&mut Visibility, With<Hotbar>>,
) {
    let walking = on_foot(foot);
    let wanted = match control && walking {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    for mut visibility in &mut bars {
        visibility.set_if_neq(wanted);
    }
}

/// Registers the hotbar, its number keys and the held tool.
pub(crate) fn plugin(app: &mut App) {
    let drawn = resource_changed::<Pack>
        .or_else(resource_changed::<Squared>)
        .or_else(any_match_filter::<Added<Hotbar>>);
    app.init_resource::<Squared>()
        .add_systems(OnEnter(Screen::Gameplay), spawn)
        .add_systems(
            Update,
            (
                in_control.pipe(show),
                crate::craft::wield::choose.run_if(in_control.and_then(on_foot)),
                fill.run_if(drawn),
            )
                .chain()
                .run_if(in_state(Screen::Gameplay)),
        );
}
