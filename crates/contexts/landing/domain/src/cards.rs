// SPDX-License-Identifier: Apache-2.0
//! The cards that a pull is for, as law 11 of landing's page states: those that the card lines of its text name.

use wire::board::CardKey;

/// What opens a card line, before the card's key.
const OPENS: &str = "Card:";

/// Returns the cards that a pull whose text is `text` is for: those that its card lines name, in the order written, each once. A card line holds `Card:`, then a card's key, and nothing else but white space, which is Unicode's; a line that holds anything else names no card, and a line ends at a line feed, with or without a carriage return before it, and at nothing else.
#[must_use]
pub fn cards(text: &str) -> Vec<CardKey> {
    let mut named: Vec<CardKey> = Vec::new();
    for key in text.lines().filter_map(card_line) {
        if !named.contains(&key) {
            named.push(key);
        }
    }
    named
}

/// Returns the card that `line` names, where it is a card line.
fn card_line(line: &str) -> Option<CardKey> {
    line.trim()
        .strip_prefix(OPENS)
        .and_then(|key| key.trim_start().parse().ok())
}
