//! What narrows a list and fits a name to its row: a search that answers every word typed, and
//! a name cut with an ellipsis where its row ends.

/// Returns true when `name` answers the search `query`: every word of the query is found in the
/// name, whatever their case. An empty query answers every name.
pub fn matches(name: &str, query: &str) -> bool {
    let name = name.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| name.contains(word))
}

/// Returns `name` cut to `room` characters, the last of them an ellipsis when it was cut, so a
/// name too long for its row is seen to go on.
pub fn clipped(name: &str, room: usize) -> String {
    if name.chars().count() <= room {
        return name.to_string();
    }
    let kept: String = name.chars().take(room.saturating_sub(1)).collect();
    format!("{}\u{2026}", kept.trim_end())
}
