// SPDX-License-Identifier: Apache-2.0
//! A planted crate: each function writes a log line that one rule refuses.

/// Writes the log line of a card, its id formatted into the message.
pub fn formatted(card: u32) {
    // The fault of LOG-002: the id is in the message, where it cannot be searched.
    tracing::warn!(event = "card.moved", "the card {card} moved");
}

/// Writes the log line of an organisation, by another name than its key's.
pub fn misnamed(key: &str) {
    // The fault of LOG-002: the organisation's key is named otherwise than `org`.
    tracing::warn!(event = "card.moved", organisation = key);
}

/// Writes a log line at `warn` that says no event.
pub fn uncounted(card: u32) {
    // The fault of LOG-003: a line at `warn` carries no dotted `event`.
    tracing::warn!(card);
}

/// Reads a number, and both logs and returns its failure.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
pub fn read(text: &str) -> Result<u32, std::num::ParseIntError> {
    text.parse().map_err(|failure| {
        // The fault of LOG-005: the failure is logged where it is returned.
        tracing::warn!(event = "number.read", outcome = "failed");
        failure
    })
}

/// Counts the bytes of `words` in a span of every argument, written whole.
// The fault of LOG-006: the span writes each argument whole.
#[tracing::instrument]
#[must_use]
pub fn spanned(words: &str) -> usize {
    words.len()
}

/// Writes a log line of a request, written whole by `Debug`.
pub fn debugged(request: &[u8]) {
    // The fault of LOG-006: `Debug` writes what the request holds.
    tracing::debug!(event = "request.read", request = ?request);
}
