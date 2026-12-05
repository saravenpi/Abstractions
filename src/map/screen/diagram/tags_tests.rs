//! Tests of the names on the diagram: where the player is shown, what follows a name, and
//! which names are placed first.

use super::{order, title, you};
use crate::computer::Target;
use crate::map::screen::diagram::system::tests::{body, system};
use crate::universe::StarId;

/// The player is shown on the body they are at. On a moon the chart does not list, they are
/// shown on its planet, and away from every listed body on the star.
#[test]
fn the_player_is_shown_on_one_row() {
    let lines = system();
    let star = Some(Target::Star(StarId::default()));
    assert_eq!(you(&lines, [Some(body(1, 0)), star, None]), Some(4));
    assert_eq!(you(&lines, [Some(body(0, 2)), star, None]), Some(3));
    assert_eq!(you(&lines, [Some(body(1, 5)), star, None]), Some(4));
    assert_eq!(you(&lines, [Some(body(7, 0)), star, None]), Some(0));
    assert_eq!(you(&lines, [None, None, None]), None);
}

/// Each tag follows the name in brackets, and a name with none is left as it is.
#[test]
fn tags_follow_the_name() {
    let tags = ["You".to_string(), "Course".to_string()];
    assert_eq!(title("Rhea", tags), "Rhea (You) (Course)");
    assert_eq!(title("Rhea", []), "Rhea");
}

/// The selected row is named first, then the one under the pointer, then the others from the
/// top. Moons are named only when selected, pointed at or zoomed in on.
#[test]
fn the_selection_is_named_first() {
    let lines = system();
    assert_eq!(order(&lines, [Some(4), Some(2)], false), [4, 2, 0, 1]);
    assert_eq!(order(&lines, [Some(1), Some(1)], false), [1, 0, 4]);
    assert_eq!(order(&lines, [None, None], true), [0, 1, 2, 3, 4, 5]);
    assert_eq!(order(&lines, [Some(9), None], false), [0, 1, 4]);
}

/// The line of the course runs from the player toward its end in even steps, stops short of
/// both discs, and is not drawn when the course leads to where the player is.
#[test]
fn the_course_is_a_dotted_line_between_two_places() {
    let (from, to) = (bevy::math::Vec2::ZERO, bevy::math::Vec2::new(0.7, 0.0));
    let dots = super::route(from, to);
    assert_eq!(dots.len(), super::DOTS);
    assert!(
        dots.iter()
            .all(|dot| dot.x > 0.05 && dot.x < 0.65 && dot.y == 0.0)
    );
    assert!(dots.windows(2).all(|pair| pair[1].x > pair[0].x));
    assert!(super::route(to, to).is_empty());
}
