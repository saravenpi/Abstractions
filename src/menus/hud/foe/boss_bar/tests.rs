//! Tests of the boss life bar: a name over a meter with "Wounded" in words, with no frame, no
//! badge and no fill behind, in theme tokens only, and room for a name of any length.

use bevy::prelude::*;
use bevy::text::{FontSize, LineBreak};

use super::super::boss::{BossFill, BossFrame, BossPhase, BossTitle, BossTrail, BossWarn};
use super::{TOP, WIDTH, bar};
use crate::ui::{METER, Role, theme};

/// Returns the size in pixels, the colour and the words of the one text marked `T`.
fn written<T: Component>(world: &mut World) -> (f32, Color, String) {
    let mut texts = world.query_filtered::<(&Text, &TextFont, &TextColor), With<T>>();
    let (text, font, colour) = texts.single(world).expect("one such text");
    let FontSize::Px(size) = font.font_size else {
        panic!("{text:?} is not sized in pixels");
    };
    (size, colour.0, text.0.clone())
}

/// Returns the fill of the one node marked `T`.
fn fill<T: Component>(world: &mut World) -> Color {
    let mut fills = world.query_filtered::<&BackgroundColor, With<T>>();
    fills.single(world).expect("one such node").0
}

/// No node of the bar has a border, a padding or a rounded corner, and every fill is a token:
/// the hairline track, the trail in `TEXT_2` and the health in `TEXT`. Nothing lies behind the
/// bar.
#[test]
fn the_bar_has_no_frame_and_no_fill_behind() {
    let mut world = World::new();
    world.spawn(bar());
    let fills = [Color::NONE, theme::HAIRLINE, theme::TEXT_2, theme::TEXT];
    let mut nodes = world.query::<(&Node, &BackgroundColor, &BorderColor)>();
    for (node, fill, border) in nodes.iter(&world) {
        assert_eq!(node.border, UiRect::DEFAULT);
        assert_eq!(*border, BorderColor::DEFAULT);
        assert_eq!(node.padding, UiRect::DEFAULT);
        assert_eq!(node.border_radius, BorderRadius::ZERO);
        assert!(fills.contains(&fill.0), "{:?}", fill.0);
    }
    assert_eq!(fill::<BossFrame>(&mut world), Color::NONE);
    assert_eq!(fill::<BossTrail>(&mut world), theme::TEXT_2);
    assert_eq!(fill::<BossFill>(&mut world), theme::TEXT);
}

/// The name is 20 pixels in `TEXT`, the phase reads "Wounded" at 16 in `TEXT`, and the attack
/// the boss winds up is 16 in the warning colour: two sizes, both on the type scale.
#[test]
fn the_bar_says_its_state_in_words() {
    let mut world = World::new();
    world.spawn(bar());
    let (size, colour, _) = written::<BossTitle>(&mut world);
    assert_eq!((size, colour), (Role::Body.size(), theme::TEXT));
    let phase = written::<BossPhase>(&mut world);
    assert_eq!(phase, (Role::Small.size(), theme::TEXT, "Wounded".into()));
    let (size, colour, _) = written::<BossWarn>(&mut world);
    assert_eq!((size, colour), (Role::Small.size(), theme::WARN));
    let mut hidden = world.query_filtered::<&Node, Or<(With<BossPhase>, With<BossWarn>)>>();
    assert_eq!(hidden.iter(&world).count(), 2);
    assert!(
        hidden
            .iter(&world)
            .all(|node| node.display == Display::None)
    );
}

/// The bar is a column of the width of its meter, centred on the screen under the compass, on
/// the 4 pixel grid. The name stays on one line and is centred, so a name shorter or longer
/// than the meter keeps the bar where it is.
#[test]
fn the_bar_is_centred_whatever_the_name() {
    let mut world = World::new();
    world.spawn(bar());
    let mut frames = world.query_filtered::<&Node, With<BossFrame>>();
    let frame = frames.single(&world).expect("one bar");
    assert_eq!(frame.display, Display::None);
    assert_eq!((frame.left, frame.width), (percent(50), px(WIDTH)));
    assert_eq!(frame.margin.left, px(-WIDTH / 2.0));
    assert_eq!(frame.align_items, AlignItems::Center);
    assert!(TOP % 4.0 == 0.0 && WIDTH % 4.0 == 0.0);
    assert!(TOP >= theme::EDGE + crate::menus::hud::compass::HEIGHT);
    let mut names = world.query_filtered::<&TextLayout, With<BossTitle>>();
    let layout = names.single(&world).expect("one name");
    assert_eq!(layout.linebreak, LineBreak::NoWrap);
    let mut fills = world.query_filtered::<&ChildOf, With<BossFill>>();
    let inside = fills.single(&world).expect("one fill");
    let track = world.get::<Node>(inside.parent()).expect("the track");
    assert_eq!((track.width, track.height), (px(WIDTH), px(METER)));
}
