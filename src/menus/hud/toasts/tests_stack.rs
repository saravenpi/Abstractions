//! Tests of the toast stack: repeats merge, the stack is capped and the rest queue, each weight
//! holds its time, and nothing enters while a menu hides the HUD.

use super::stack::Stack;
use super::time::{hold, life, opacity};
use super::tune::{QUEUE, STALE_NOTE, VISIBLE};
use crate::ui::{Icon, Toast, Weight, motion};

/// Every weight, from the lightest.
const WEIGHTS: [Weight; 4] = [Weight::Note, Weight::Good, Weight::Warn, Weight::Great];

/// Returns an ordinary toast that says `title`.
fn note(title: &str) -> Toast {
    Toast::note(Icon::Pack, title)
}

/// Returns the titles on screen, oldest first.
fn titles(stack: &Stack) -> Vec<&str> {
    let shown = stack.shown().iter();
    shown.map(|entry| entry.toast.title.as_str()).collect()
}

/// Two gains of the same thing count up in one toast, with or without a unit, and gains of
/// different things or of different weights stay apart.
#[test]
fn repeats_of_a_gain_count_up() {
    let mut stack = Stack::default();
    stack.push(note("Iron ore +3"));
    stack.push(note("Iron ore +3"));
    stack.push(note("Flint +0.4 kg"));
    stack.push(note("Flint +1.0 kg"));
    stack.push(note("Flint +1").weighing(Weight::Good));
    assert_eq!(stack.waiting(), 3);
    stack.tick(0.0, true);
    assert_eq!(titles(&stack), ["Iron ore +6", "Flint +1.4 kg", "Flint +1"]);
}

/// A repeat joins the toast on screen, which holds again from the start, and a toast said twice
/// word for word shows once. A toast on its way out is not joined: the repeat is a new toast.
#[test]
fn a_repeat_joins_the_toast_on_screen_until_it_leaves() {
    let mut stack = Stack::default();
    stack.push(note("Iron ore +1"));
    stack.push(note("Pack full"));
    stack.tick(0.0, true);
    stack.tick(2.0, true);
    let stamp = stack.shown()[0].stamp;
    stack.push(note("Iron ore +2"));
    stack.push(note("Pack full"));
    assert_eq!(titles(&stack), ["Iron ore +3", "Pack full"]);
    assert_eq!(stack.waiting(), 0);
    assert_ne!(stack.shown()[0].stamp, stamp);
    assert_eq!(stack.shown()[0].age, motion::TOAST_IN);
    stack.tick(hold(Weight::Note) + 0.01, true);
    stack.push(note("Iron ore +5"));
    stack.tick(0.0, true);
    assert_eq!(titles(&stack), ["Iron ore +3", "Pack full", "Iron ore +5"]);
}

/// At most `VISIBLE` toasts show; the rest wait and enter, oldest first, as places free.
#[test]
fn the_stack_is_capped_and_the_rest_queue() {
    let mut stack = Stack::default();
    let names = ["one", "two", "three", "four", "five"];
    names.into_iter().for_each(|name| stack.push(note(name)));
    stack.tick(0.0, true);
    assert_eq!(VISIBLE, 3);
    assert_eq!(titles(&stack), ["one", "two", "three"]);
    assert_eq!(stack.waiting(), 2);
    stack.tick(life(Weight::Note), true);
    assert_eq!(titles(&stack), ["four", "five"]);
    assert_eq!(stack.waiting(), 0);
    stack.tick(life(Weight::Note), true);
    assert!(stack.idle());
}

/// A full queue drops its lightest, oldest toast for one that matters as much or more, and drops
/// the new one when everything waiting is heavier.
#[test]
fn a_full_queue_keeps_what_matters() {
    let mut stack = Stack::default();
    for at in 0..QUEUE + 4 {
        stack.push(note(&format!("note {at}")).weighing(Weight::Warn));
    }
    assert_eq!(stack.waiting(), QUEUE);
    stack.push(note("light"));
    stack.push(note("rare").weighing(Weight::Great));
    assert_eq!(stack.waiting(), QUEUE);
    stack.tick(0.0, true);
    assert_eq!(titles(&stack), ["note 5", "note 6", "note 7"]);
    let mut seen = Vec::new();
    while !stack.idle() {
        stack.tick(life(Weight::Note), true);
        seen.extend(titles(&stack).into_iter().map(str::to_string));
    }
    assert!(seen.contains(&"rare".to_string()));
    assert!(!seen.contains(&"light".to_string()));
}

/// Each weight holds for its duration of `ui::motion`, heavier ones longer, whole all the while,
/// and is gone once it has faded out.
#[test]
fn each_weight_holds_its_time() {
    let holds = WEIGHTS.map(hold);
    let named = [
        motion::TOAST_NOTE,
        motion::TOAST_GOOD,
        motion::TOAST_WARN,
        motion::TOAST_GREAT,
    ];
    assert_eq!(holds, named);
    assert!(holds.is_sorted_by(|a, b| a < b));
    for weight in WEIGHTS {
        let mut stack = Stack::default();
        stack.push(note("held").weighing(weight));
        stack.tick(0.0, true);
        assert_eq!(opacity(0.0, weight), 0.0);
        stack.tick(motion::TOAST_IN, true);
        assert_eq!(opacity(stack.shown()[0].age, weight), 1.0);
        stack.tick(hold(weight), true);
        assert_eq!(opacity(stack.shown()[0].age, weight), 1.0, "{weight:?}");
        stack.tick(motion::TOAST_OUT * 0.5, true);
        let fading = opacity(stack.shown()[0].age, weight);
        assert!(fading > 0.0 && fading < 1.0, "{weight:?} {fading}");
        stack.tick(motion::TOAST_OUT * 0.5 + 0.001, true);
        assert!(stack.idle(), "{weight:?}");
    }
}

/// While a menu hides the HUD nothing enters and nothing on screen ages. An ordinary toast that
/// waited too long is dropped unseen; a rare one waits as long as it takes.
#[test]
fn nothing_shows_while_a_menu_is_open() {
    let mut stack = Stack::default();
    stack.push(note("seen"));
    stack.tick(0.0, true);
    stack.tick(1.0, true);
    stack.push(note("stale"));
    stack.push(note("rare").weighing(Weight::Great));
    assert_eq!(stack.tick(STALE_NOTE + 1.0, false), None);
    assert_eq!(titles(&stack), ["seen"]);
    assert_eq!(stack.shown()[0].age, 1.0);
    assert_eq!(stack.waiting(), 2);
    assert_eq!(stack.tick(1000.0, false), None);
    assert_eq!(stack.tick(0.0, true), Some(Weight::Great));
    assert_eq!(titles(&stack), ["seen", "rare"]);
    assert_eq!(stack.waiting(), 0);
    let mut fresh = Stack::default();
    fresh.push(note("in time"));
    fresh.tick(STALE_NOTE - 1.0, false);
    assert_eq!(fresh.tick(0.0, true), Some(Weight::Note));
}
