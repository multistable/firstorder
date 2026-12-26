// SPDX-License-Identifier: Apache-2.0
//! What a log line writes by another name, in a file that gives a new name to more macros than one:
//! each is read by its own, whichever `use` comes first.

use tracing::error as loud;
use tracing::{info as note, warn as alarm};

/// Writes a log line at `error`, by the first new name, that says no event.
pub fn first(card: u32) {
    // The fault of LOG-003: a line at `error` by the file's first new name carries no dotted `event`.
    loud!(card);
}

/// Writes a log line at `warn`, by the last new name, that says no event.
pub fn last(card: u32) {
    // The fault of LOG-003: a line at `warn` by the file's last new name carries no dotted `event`.
    alarm!(card);
}

/// Writes the log line of a caller who was refused, by the first new name.
pub fn refused_first(code: &str) {
    // The fault of LOG-004: a line at `error` by the file's first new name says a refusal.
    loud!(event = "request.answered", outcome = "refused", code);
}

/// Writes the log line of a caller who was refused, by the last new name.
pub fn refused_last(code: &str) {
    // The fault of LOG-004: a line at `warn` by the file's last new name says a refusal.
    alarm!(event = "request.answered", outcome = "refused", code);
}

/// Writes the log line of a card, by the last new name, its id formatted into the message.
pub fn formatted_last(card: u32) {
    // The fault of LOG-002: the id is in the message of a line by the file's last new name.
    alarm!(event = "card.moved", "the card {card} moved");
}

/// Writes the log line of a caller who was refused, at `info` by another name, with the code.
pub fn answered_by_another_name(code: &str) {
    note!(event = "request.answered", outcome = "refused", code);
}
