//! What the name of a body says on the diagram besides its name: that the player is there,
//! that the course leads there, and who else is there. They are words after the name, so no
//! mark has to be told from another by its shape.

use crate::computer::{Line, Target, is_moon};

/// What follows the name of the body the player is at.
pub const YOU: &str = "You";

/// What follows the name of the body the course leads to.
pub const COURSE: &str = "Course";

/// Returns the row the player is shown at: the body they are at, else its planet when the
/// chart does not list the moon, else their star or their galaxy, whichever the chart lists.
pub fn you(lines: &[Line], here: [Option<Target>; 3]) -> Option<usize> {
    let planet = match here[0] {
        Some(Target::Body(id)) => Some(Target::Body(id.planet())),
        _ => None,
    };
    let wanted = [here[0], planet, here[1], here[2]];
    let row = |target: Target| lines.iter().position(|line| line.target == target);
    wanted.into_iter().flatten().find_map(row)
}

/// Returns the name of a body followed by each of `tags` in brackets.
pub fn title(name: &str, tags: impl IntoIterator<Item = String>) -> String {
    let mut said = name.to_string();
    for tag in tags {
        said.push_str(&format!(" ({tag})"));
    }
    said
}

/// Returns the rows of `lines` in the order their names are placed, so the first ones get a
/// free place: the selected row, the row under the pointer, then every other row from the
/// top. A moon is named only while it is one of those two or while `close` is true: the
/// diagram is zoomed in enough for its row of moons to have room.
pub fn order(lines: &[Line], first: [Option<usize>; 2], close: bool) -> Vec<usize> {
    let named = |index: &usize| close || !is_moon(lines[*index].target);
    let rest = (0..lines.len()).filter(named);
    let mut order: Vec<usize> = first.into_iter().flatten().collect();
    order.retain(|index| *index < lines.len());
    order.dedup();
    let others: Vec<usize> = rest.filter(|index| !order.contains(index)).collect();
    order.extend(others);
    order
}

#[cfg(test)]
#[path = "tags_tests.rs"]
mod tests;
