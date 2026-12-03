//! Reading text that names keys: each name marked with [`mark`] is a keycap, and the text around
//! the marks is words of a sentence, or more keys and the words that join them.

use super::said::Said;

/// Opens the name of a key in a text of `KeyWords`. No keyboard prints it.
pub const OPEN: char = '\u{27E6}';

/// Closes the name of a key in a text of `KeyWords`.
pub const CLOSE: char = '\u{27E7}';

/// The words between two keycaps of a line of keys that are not keys: "Hold Shift", "K or Esc",
/// "1 to 6", "Shift + Click".
const GLUE: [&str; 7] = ["or", "to", "+", "then", "and", "/", "Hold"];

/// The marks a word may start with and still stand against the piece before it.
const STUCK: [char; 7] = ['.', ',', ':', ';', '!', '?', ')'];

/// Returns `name` marked as the name of a key, so `KeyWords` draws it in a keycap.
pub fn mark(name: &str) -> String {
    format!("{OPEN}{name}{CLOSE}")
}

/// One piece of a row of `KeyWords`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// The name of a key, in a keycap.
    Cap(String),
    /// A word between keys of a line of keys.
    Glue(String),
    /// A word of a sentence, and whether it stands against the piece before it, as a full stop.
    Word(String, bool),
}

/// Pushes onto `out` the pieces of `loose`, a stretch of text outside the marks, read as `read`
/// says: a sentence gives its words, a line of keys its keys and the words that join them. In a
/// line of keys each word is a key, "Up Down" two of them, but a word in lower case goes on the
/// name before it: "Left mouse" is one key.
fn unmarked(loose: &str, read: Said, out: &mut Vec<Piece>) {
    let mut name: Vec<&str> = Vec::new();
    for word in loose.split_whitespace() {
        let lower = word.starts_with(char::is_lowercase);
        match read {
            Said::Words(_) => out.push(Piece::Word(word.to_string(), word.starts_with(STUCK))),
            Said::Keys if GLUE.contains(&word) => {
                flush(&mut name, out);
                out.push(Piece::Glue(word.to_string()));
            }
            Said::Keys if lower && !name.is_empty() => name.push(word),
            Said::Keys => {
                flush(&mut name, out);
                name.push(word);
            }
        }
    }
    flush(&mut name, out);
}

/// Pushes the words of `name` onto `out` as the name of one key, and empties it.
fn flush(name: &mut Vec<&str>, out: &mut Vec<Piece>) {
    if !name.is_empty() {
        out.push(Piece::Cap(name.join(" ")));
        name.clear();
    }
}

/// Returns the pieces of `said` read as `read` says: each marked name a keycap, and the text
/// around the marks words or keys. Marks with nothing between them share one keycap: the four
/// keys that pan, marked one after the other, read "WASD" in one box.
pub fn pieces(said: &str, read: Said) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut touching = false;
    for (at, part) in said.split([OPEN, CLOSE]).enumerate() {
        let name = part.trim();
        match (at % 2, out.last_mut()) {
            (1, Some(Piece::Cap(cap))) if touching => cap.push_str(name),
            (1, _) if !name.is_empty() => out.push(Piece::Cap(name.to_string())),
            (1, _) => {}
            _ => unmarked(part, read, &mut out),
        }
        touching = at % 2 == 0 && part.is_empty() && at > 0;
    }
    out
}
