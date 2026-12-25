// SPDX-License-Identifier: Apache-2.0
//! A planted crate: each function writes a log line that one rule refuses, apart from those at
//! its end, each of which keeps its rule and is refused by none.

use tracing::info as note;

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

/// Reads a number, and both logs and returns its failure.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
pub fn read(text: &str) -> Result<u32, std::num::ParseIntError> {
    text.parse().inspect_err(|_| {
        // The fault of LOG-005: the failure is logged where it is returned.
        tracing::warn!(event = "number.read", outcome = "failed");
    })
}

/// Reads a number, and both logs and returns its failure, through the path of `Result`.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
pub fn read_by_path(text: &str) -> Result<u32, std::num::ParseIntError> {
    Result::inspect_err(text.parse(), |_| {
        // The fault of LOG-005: the failure is logged where it is returned.
        tracing::warn!(event = "number.read", outcome = "failed");
    })
}

/// Reads a number, and logs its failure in its arm before it returns it.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
pub fn read_in_arm(text: &str) -> Result<u32, std::num::ParseIntError> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(failure) => {
            // The fault of LOG-005: the failure is logged in its arm, and returned.
            tracing::warn!(event = "number.read");
            Result::Err(failure)
        }
    }
}

/// Reads a number, and logs its failure under an `if let` before it returns it.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
pub fn read_in_condition(text: &str) -> Result<u32, std::num::ParseIntError> {
    let read = text.parse::<u32>();
    if let Err(failure) = &read {
        // The fault of LOG-005: the failure is logged under its `if let`, and handed on whole by `clone`.
        tracing::warn!(event = "number.read", outcome = "failed");
        return Err(failure.clone());
    }
    read
}

/// Answers the card, or a refusal that holds the whole failure, which it logs too.
///
/// # Errors
///
/// A refusal, where the store failed.
pub fn refused_from(read: Result<u32, Failure>) -> Result<u32, Refused> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            // The fault of LOG-005: the failure is logged in its arm, and handed on whole in the refusal.
            tracing::warn!(event = "card.read", outcome = "failed");
            Err(Refused::from(failure))
        }
    }
}

/// Answers the card, or the failure in a tuple beside the card's number, which it logs too.
///
/// # Errors
///
/// The failure, beside the number, where the store failed.
pub fn tupled(read: Result<u32, Failure>) -> Result<u32, (u32, Failure)> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            // The fault of LOG-005: the failure is logged in its arm, and handed on whole in a tuple.
            tracing::warn!(event = "card.read", outcome = "failed");
            Err((7, failure))
        }
    }
}

/// Answers the card, or the failure in an array, which it logs too.
///
/// # Errors
///
/// The failure, in an array, where the store failed.
pub fn arrayed(read: Result<u32, Failure>) -> Result<u32, [Failure; 1]> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            // The fault of LOG-005: the failure is logged in its arm, and handed on whole in an array.
            tracing::warn!(event = "card.read", outcome = "failed");
            Err([failure])
        }
    }
}

/// Answers the card, or the failure in a list that a macro makes, which it logs too.
///
/// # Errors
///
/// The failure, in a list, where the store failed.
pub fn listed(read: Result<u32, Failure>) -> Result<u32, Vec<Failure>> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            // The fault of LOG-005: the failure is logged in its arm, and handed on whole as a macro's argument.
            tracing::warn!(event = "card.read", outcome = "failed");
            Err(vec![failure])
        }
    }
}

/// Answers the card, or a copy of the failure that its arm binds by `ref`, which it logs too.
///
/// # Errors
///
/// The failure, where the store failed.
pub fn read_by_ref(read: &Result<u32, Failure>) -> Result<u32, Failure> {
    match *read {
        Ok(card) => Ok(card),
        Err(ref failure) => {
            // The fault of LOG-005: the failure bound by `ref` is logged in its arm, and handed on whole by `clone`.
            tracing::warn!(event = "card.read", outcome = "failed");
            Err(failure.clone())
        }
    }
}

/// Reads a number in a span that logs the failure that it returns.
///
/// # Errors
///
/// The failure of the reading, where `text` is no number.
// The fault of LOG-005: `err` logs the failure that the function returns.
#[tracing::instrument(skip_all, err)]
pub fn read_in_span(text: &str) -> Result<u32, std::num::ParseIntError> {
    text.parse()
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

/// Reads a number, and falls back to none where it is none: the edge that handles the failure, which logs it once and gives no failure back.
///
/// # Errors
///
/// None: the failure is handled here.
pub fn fell_back(text: &str) -> Result<u32, std::num::ParseIntError> {
    text.parse::<u32>().or_else(|_| {
        tracing::warn!(event = "number.read", outcome = "defaulted");
        Ok(0)
    })
}

/// Logs what began, then fails by a failure of its own that it does not log.
///
/// # Errors
///
/// Always.
pub fn begun(text: &str) -> Result<usize, std::fmt::Error> {
    tracing::debug!(event = "text.read", outcome = "begun", count = text.len());
    Err(std::fmt::Error)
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

/// Writes a log line whose dotted event is named by a string.
pub fn literally() {
    tracing::warn!("event" = "card.moved", outcome = "failed");
}

/// A store's failure, which says only its code.
#[derive(Clone, Debug)]
pub struct Failure {
    /// What failed, by its code.
    code: &'static str,
}

impl Failure {
    /// Returns what failed, by its code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.code
    }
}

/// What a caller is answered where the store failed.
#[derive(Debug)]
pub enum Refused {
    /// The store did not answer.
    Busy,
    /// The store failed, by the code of its failure.
    Failed(&'static str),
}

impl From<Failure> for Refused {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure.code)
    }
}

/// Answers the card, or a refusal where the store failed: the edge that handles the failure, which logs it once and answers a refusal of its own.
///
/// # Errors
///
/// A refusal, where the store failed.
pub fn shown(read: Result<u32, Failure>) -> Result<u32, Refused> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            tracing::warn!(
                event = "card.read",
                outcome = "failed",
                code = failure.code()
            );
            Err(Refused::Busy)
        }
    }
}

/// Answers the card, or a refusal where the store failed, its failure looked at under an `if let`.
///
/// # Errors
///
/// A refusal, where the store failed.
pub fn shown_or_refused(read: Result<u32, Failure>) -> Result<u32, Refused> {
    if let Err(failure) = &read {
        tracing::warn!(
            event = "card.read",
            outcome = "failed",
            code = failure.code()
        );
        return Err(Refused::Busy);
    }
    read.map_err(|_| Refused::Busy)
}

/// Reads a number, or none: the failure is logged once where the chain drops it.
#[must_use]
pub fn read_or_none(text: &str) -> u32 {
    text.parse::<u32>()
        .inspect_err(|_| {
            tracing::warn!(event = "number.read", outcome = "failed");
        })
        .unwrap_or_default()
}

/// Reads a number, or nothing: the failure is logged once where the chain drops it.
#[must_use]
pub fn read_or_nothing(text: &str) -> Option<u32> {
    text.parse::<u32>()
        .map_err(|_| {
            tracing::warn!(event = "number.read", outcome = "failed");
        })
        .ok()
}

/// Reads a number, plus one, or nothing: the failure is logged once, and the chain drops it after another call.
#[must_use]
pub fn read_or_nothing_after(text: &str) -> Option<u32> {
    text.parse::<u32>()
        .inspect_err(|_| {
            tracing::warn!(event = "number.read", outcome = "failed");
        })
        .map(|number| number.saturating_add(1))
        .ok()
}

/// Answers the bytes read, or a refusal where the reading failed: the edge that logs the failure once, by its kind, and ends it by `drop`.
///
/// # Errors
///
/// A refusal, where the reading failed.
pub fn ended(read: Result<usize, std::io::Error>) -> Result<usize, Refused> {
    read.map_err(|failure| {
        tracing::warn!(
            event = "file.read",
            outcome = "failed",
            code = %failure.kind()
        );
        drop(failure);
        Refused::Busy
    })
}

/// Answers the card, or a list that a macro makes of the failure's code: the edge that logs the failure once, and answers its code alone.
///
/// # Errors
///
/// The failure's code, in a list, where the store failed.
pub fn listed_by_code(read: Result<u32, Failure>) -> Result<u32, Vec<&'static str>> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            tracing::warn!(
                event = "card.read",
                outcome = "failed",
                code = failure.code()
            );
            Err(vec![failure.code()])
        }
    }
}

/// Answers the card, or a refusal made from the failure's code: the edge that logs the failure once, with its code, and answers the code alone.
///
/// # Errors
///
/// A refusal, where the store failed.
pub fn shown_by_code(read: Result<u32, Failure>) -> Result<u32, Refused> {
    match read {
        Ok(card) => Ok(card),
        Err(failure) => {
            tracing::warn!(
                event = "card.read",
                outcome = "failed",
                code = failure.code()
            );
            Err(Refused::Failed(failure.code()))
        }
    }
}

/// Answers the card, or a refusal made in `map_err` from the failure's code: the same edge, in the form of a chain.
///
/// # Errors
///
/// A refusal, where the store failed.
pub fn shown_by_map(read: Result<u32, Failure>) -> Result<u32, Refused> {
    let card = read.map_err(|failure| {
        tracing::warn!(
            event = "card.read",
            outcome = "failed",
            code = failure.code()
        );
        Refused::Failed(failure.code())
    })?;
    Ok(card)
}
