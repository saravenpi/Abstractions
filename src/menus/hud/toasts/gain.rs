//! Repeats of the same toast become one. A title that ends in a plus sign and a number, such as
//! `Iron ore +3` or `Flint +0.4 kg`, is a gain: two gains of the same thing add up. Any other
//! toast said twice is said once.

use crate::ui::Toast;
use crate::ui::units::fixed;

/// A title read as a gain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gain<'a> {
    /// What was gained.
    pub name: &'a str,
    /// How much of it.
    pub amount: f32,
    /// Digits the amount shows after its point.
    pub places: usize,
    /// The unit after the amount, empty for a count.
    pub unit: &'a str,
}

/// Returns `title` read as a gain, or nothing when it does not end in a plus sign and a number.
pub fn split(title: &str) -> Option<Gain<'_>> {
    let (name, rest) = title.rsplit_once(" +")?;
    let (number, unit) = rest.split_once(' ').unwrap_or((rest, ""));
    let amount = number.parse::<f32>().ok()?;
    let places = number.split_once('.').map_or(0, |(_, part)| part.len());
    amount.is_finite().then_some(Gain {
        name,
        amount,
        places,
        unit,
    })
}

/// Returns the title of `gain`, such as `Flint +0.4 kg`.
pub fn title(gain: &Gain) -> String {
    let (name, amount) = (gain.name, fixed(gain.amount, gain.places));
    match gain.unit {
        "" => format!("{name} +{amount}"),
        unit => format!("{name} +{amount} {unit}"),
    }
}

/// Returns the two gains as one, when they are of the same thing in the same unit.
fn summed<'a>(old: &Gain<'a>, new: &Gain<'a>) -> Option<Gain<'a>> {
    (old.name == new.name && old.unit == new.unit).then(|| Gain {
        amount: old.amount + new.amount,
        places: old.places.max(new.places),
        ..*old
    })
}

/// Returns the one toast that says both `old` and `new`, or nothing when they are not the same
/// thing: two gains of one thing with the same icon and weight add up, even when they are word
/// for word the same, and any other toast repeated word for word stays as it is.
pub fn merged(old: &Toast, new: &Toast) -> Option<Toast> {
    if old.icon != new.icon || old.weight != new.weight {
        return None;
    }
    let gains = split(&old.title).zip(split(&new.title));
    let Some(sum) = gains.and_then(|(before, after)| summed(&before, &after)) else {
        return (old == new).then(|| old.clone());
    };
    Some(Toast {
        title: title(&sum),
        detail: new.detail.clone().or_else(|| old.detail.clone()),
        ..old.clone()
    })
}
