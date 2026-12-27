// SPDX-License-Identifier: Apache-2.0
//! What a log line or a span writes: the faults of LOG-002, LOG-003, LOG-004 and LOG-006, then
//! lines that keep those rules.

use tracing::{info as note, warn as alarm};

/// Writes the log line of a card, its id formatted into the message.
pub fn formatted(card: u32) {
    // The fault of LOG-002: the id is in the message, where it cannot be searched.
    tracing::warn!(event = "card.moved", "the card {card} moved");
}

/// Writes the log line of a card, its id formatted into a raw string.
pub fn raw(card: u32) {
    // The fault of LOG-002: the id is in a raw string's message.
    tracing::warn!(event = "card.moved", r"the card {card} moved");
}

/// Writes the log line of a card, its id formatted after an escaped brace.
pub fn braced(card: u32) {
    // The fault of LOG-002: an escaped brace does not escape the placeholder after it.
    tracing::warn!(event = "card.moved", "{{{card}}}");
}

/// Writes the log line of an organisation, by another name than its key's.
pub fn misnamed(key: &str) {
    // The fault of LOG-002: the organisation's key is named otherwise than `org`.
    tracing::warn!(event = "card.moved", organisation = key);
}

/// Writes the log line of an organisation, by a name given as a string.
pub fn quoted(key: &str) {
    // The fault of LOG-002: the organisation's key is named otherwise than `org`, in a string.
    tracing::warn!(event = "card.moved", "organisation" = key);
}

/// Writes the log line of an organisation, by a dotted name.
pub fn dotted(key: &str) {
    // The fault of LOG-002: the organisation's key is named otherwise than `org`, by its first part.
    tracing::warn!(event = "card.moved", tenant.key = key);
}

/// Opens a span of an organisation, by another name than its key's.
pub fn spanned_by_name(key: &str) {
    // The fault of LOG-002: a span's field is written into each log line beneath it.
    let _span = tracing::info_span!("request.read", tenant = key);
}

/// Counts the bytes of `key` in a span whose field names the organisation otherwise.
// The fault of LOG-002: a field of `#[instrument]` is held as a log line's is.
#[tracing::instrument(skip_all, fields(organisation = key))]
#[must_use]
pub fn instrumented_by_name(key: &str) -> usize {
    key.len()
}

/// Writes a log line at `warn` that says no event.
pub fn uncounted(card: u32) {
    // The fault of LOG-003: a line at `warn` carries no dotted `event`.
    tracing::warn!(card);
}

/// Writes a log line at `info`, under `::tracing::`, that says no event.
pub fn rooted(card: u32) {
    // The fault of LOG-003: a line at `info` by its whole path carries no dotted `event`.
    ::tracing::info!(card);
}

/// Writes a log line at `info`, by the name that a `use` gives it, that says no event.
pub fn renamed(card: u32) {
    // The fault of LOG-003: a line at `info` by another name carries no dotted `event`.
    note!(card);
}

/// Writes the log line of a caller who was refused, at `warn`.
pub fn refused(code: &str) {
    // The fault of LOG-004: nobody has to mend that a caller was refused.
    tracing::warn!(event = "request.answered", outcome = "refused", code);
}

/// Writes the log line of a caller who was refused, at `error`, by a name given as a string.
pub fn refused_aloud(code: &str) {
    // The fault of LOG-004: a refusal at `error` calls for someone who has nothing to mend.
    tracing::error!("event" = "request.answered", "outcome" = "refused", code);
}

/// Writes the log line of a caller who was refused, by the name that a `use` gives the macro.
pub fn refused_by_another_name(code: &str) {
    // The fault of LOG-004: a line at `warn` by another name says a refusal.
    alarm!(event = "request.answered", outcome = "refused", code);
}

/// Counts the bytes of `words` in a span of every argument, written whole.
// The fault of LOG-006: the span writes each argument whole.
#[tracing::instrument]
#[must_use]
pub fn spanned(words: &str) -> usize {
    words.len()
}

/// Counts the bytes of `words` in a span of every argument, under `::tracing::`.
// The fault of LOG-006: the span writes each argument whole.
#[::tracing::instrument]
#[must_use]
pub fn spanned_by_path(words: &str) -> usize {
    words.len()
}

/// Copies `words` in a span that writes what it returns.
// The fault of LOG-006: `ret` writes what the function returns, by `Debug`.
#[tracing::instrument(skip_all, ret)]
#[must_use]
pub fn returned(words: &str) -> String {
    words.to_owned()
}

/// Counts the bytes of `request` in a span whose field is written by `Debug`.
// The fault of LOG-006: a field of `#[instrument]` is written by `Debug`.
#[tracing::instrument(skip_all, fields(request = ?request))]
#[must_use]
pub fn instrumented(request: &[u8]) -> usize {
    request.len()
}

/// Writes a log line of a request, written whole by `Debug`.
pub fn debugged(request: &[u8]) {
    // The fault of LOG-006: `Debug` writes what the request holds.
    tracing::debug!(event = "request.read", request = ?request);
}

/// Opens a span of a request, written whole by `Debug`.
pub fn spanned_by_debug(request: &[u8]) {
    // The fault of LOG-006: a span's field is written by `Debug` into each log line beneath it.
    let _span = tracing::info_span!("request.read", request = ?request);
}

/// Writes the log line of a route, its pattern a field's value, which is no message.
pub fn routed() {
    tracing::warn!(event = "request.answered", route = "/cards/{card}");
}

/// Logs the number that `text` holds, read by `?`, which is no sigil of `Debug`.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
pub fn counted(text: &str) -> Result<(), std::num::ParseIntError> {
    tracing::debug!(event = "text.read", count = text.parse::<u32>()?);
    Ok(())
}

/// Writes the log line of a caller who was refused, at `info`, with the refusal's code.
pub fn answered(code: &str) {
    tracing::info!(event = "request.answered", outcome = "refused", code);
}

/// Writes a log line whose dotted event is named by a string.
pub fn literally() {
    tracing::warn!("event" = "card.moved", outcome = "failed");
}
