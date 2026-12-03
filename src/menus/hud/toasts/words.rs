//! The words of the toasts made from what other areas already say in a sentence: the line of the
//! pack after a pick, the lines of the ground and of the session, the note of the workshop. Each
//! becomes a title, at most one line of detail, an icon and a weight.

use crate::ui::{Icon, Toast, Weight};

/// Where a sentence is cut into a title and its detail.
const BREAKS: [&str; 4] = [" — ", ". ", "! ", ": "];

/// Returns `line` cut at its first break into a title and what follows it. A line with no break
/// is the title, without its closing mark.
pub fn cut(line: &str) -> (&str, Option<&str>) {
    let found = BREAKS
        .iter()
        .filter_map(|mark| line.find(mark).map(|at| (at, mark.len())));
    match found.min() {
        Some((at, mark)) => (&line[..at], Some(&line[at + mark..])),
        None => (line.trim_end_matches(['.', '!']), None),
    }
}

/// Returns the toast that says `line` under `icon`: its title, and the rest as its detail.
pub fn said(icon: Icon, line: &str, weight: Weight) -> Toast {
    let (title, detail) = cut(line);
    let toast = Toast::note(icon, title).weighing(weight);
    match detail {
        Some(detail) => toast.with_detail(detail),
        None => toast,
    }
}

/// Returns the icon of a line that refuses something: the pack when it is full or too heavy, a
/// warning for the rest.
fn refusal(line: &str) -> Icon {
    match line.starts_with("Pack full") || line.starts_with("Too heavy") {
        true => Icon::Pack,
        false => Icon::Danger,
    }
}

/// Returns the toast for the `line` the pack writes after a pick. A material and its mass, such
/// as `Flint 0.4 kg`, is a gain that counts up; anything else says why nothing was picked.
pub fn pickup(line: &str) -> Toast {
    let gain = line
        .strip_suffix(" kg")
        .and_then(|rest| rest.rsplit_once(' '));
    match gain {
        Some((name, mass)) if mass.parse::<f32>().is_ok() => {
            Toast::note(Icon::Pack, format!("{name} +{mass} kg"))
        }
        _ => said(refusal(line), line, Weight::Warn),
    }
}

/// Returns the toast for a `line` of the ground: a slain boss and what it dropped is rare, the
/// rest says why a thing could not be put down or taken.
pub fn ground(line: &str) -> Toast {
    match line.split_once(" — ") {
        Some((slain, dropped)) if line.starts_with("Slain") => Toast::note(Icon::Skull, slain)
            .with_detail(dropped)
            .weighing(Weight::Great),
        _ => said(refusal(line), line, Weight::Warn),
    }
}

/// Returns the toast for a `line` of the session: a pin placed, removed or reached, pins that
/// are full, or what the network has to say.
pub fn session(line: &str) -> Toast {
    let pin = line.ends_with(" placed") || line.ends_with(" removed");
    let (icon, weight) = match line {
        _ if line.starts_with("Pins full") => (Icon::MapPin, Weight::Warn),
        _ if line.starts_with("At ") => (Icon::MapPin, Weight::Good),
        _ if pin => (Icon::MapPin, Weight::Note),
        _ if line.starts_with("Could not") => (Icon::Wifi, Weight::Warn),
        _ => (Icon::Wifi, Weight::Note),
    };
    said(icon, line, weight)
}

/// What a note of the workshop starts with when it says something was made or put on, and the
/// icon of each.
const DEEDS: [(&str, Icon); 3] = [
    ("Made ", Icon::Workshop),
    ("Equipped ", Icon::Shield),
    ("Wearing the ", Icon::Pack),
];

/// Returns the toast for a `note` of the workshop and pack screen that says a tool was made, a
/// recipe crafted, armour put on or a backpack worn: its first sentence. The first craft of a
/// recipe is rare: its name, and what it is for as the detail. Any other note has none.
pub fn bench(note: &str) -> Option<Toast> {
    if note.starts_with("First ") {
        return Some(said(Icon::Workshop, note, Weight::Great));
    }
    let mut deeds = DEEDS.into_iter();
    let icon = deeds.find_map(|(start, icon)| note.starts_with(start).then_some(icon))?;
    Some(Toast::note(icon, cut(note).0).weighing(Weight::Good))
}

/// Returns the toast for the player called `name` who joined, or left when `joined` is false.
pub fn presence(name: &str, joined: bool) -> Toast {
    let words = ["left", "joined"][usize::from(joined)];
    Toast::note(Icon::Users, format!("{name} {words}"))
}
