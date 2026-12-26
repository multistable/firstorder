// SPDX-License-Identifier: Apache-2.0
//! A failure logged where it is handed on: the faults of LOG-005; then a store's failure, and
//! lines that keep the rule: the edges that handle a failure, and lines that log beside a
//! failure that they do not hand on.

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

/// Answers the first card, or its failure beside the rest, bound in a tuple's pattern, which it logs too.
///
/// # Errors
///
/// The first failure, beside the rest, where the store failed.
pub fn read_in_pair(
    first: Result<u32, Failure>,
    rest: Vec<u32>,
) -> Result<u32, (Failure, Vec<u32>)> {
    match (first, rest) {
        (Ok(card), _) => Ok(card),
        (Err(failure), rest) => {
            // The fault of LOG-005: the failure bound in a tuple's pattern is logged in its arm, and handed on whole.
            tracing::warn!(event = "card.read", outcome = "failed");
            Err((failure, rest))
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

/// Answers the bytes read, or a refusal where the reading failed: the same edge, which ends the failure by `mem::drop`.
///
/// # Errors
///
/// A refusal, where the reading failed.
pub fn ended_by_mem(read: Result<usize, std::io::Error>) -> Result<usize, Refused> {
    use std::mem;
    read.map_err(|failure| {
        tracing::warn!(
            event = "file.read",
            outcome = "failed",
            code = %failure.kind()
        );
        mem::drop(failure);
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

/// Answers the card, or a refusal that `matches!` picks by the failure's case: the same edge, which reads the failure and hands on none of it.
///
/// # Errors
///
/// A refusal, where the store failed.
pub fn shown_by_matches(read: Result<u32, Failure>) -> Result<u32, Refused> {
    let card = read.map_err(|failure| {
        tracing::warn!(
            event = "card.read",
            outcome = "failed",
            code = failure.code()
        );
        if matches!(failure, Failure { code: "busy" }) {
            Refused::Busy
        } else {
            Refused::Failed(failure.code())
        }
    })?;
    Ok(card)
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
