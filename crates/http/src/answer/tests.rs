// SPDX-License-Identifier: Apache-2.0
//! How work that did not end is refused, held here since the two endings alone ask it, and neither can be made to meet a task that was cancelled or is gone.

use std::future::pending;

use wire::{Code, Refusal};

use super::{Stop, unended};

/// Work that did not end is refused as a fault of the program's own, by a sentence that says whether it panicked or was cancelled, and that holds none of the panic's words.
///
/// Scenario: a task panics with marked words, and another is cancelled; the refusal is asked for each, and for a task that is gone.
///
/// Expected behavior:
/// - the first says that the work panicked, for the reason `panicked`, and nothing of the marked words;
/// - each other says that it was cancelled, for the reason `cancelled`;
/// - each says to report the refusal, with the request that met it.
#[tokio::test]
async fn work_that_did_not_end_is_refused_by_how_it_stopped() {
    let panicked = tokio::spawn(async { panic!("marked words") }).await;
    let cancelled = tokio::spawn(pending::<()>());
    cancelled.abort();
    let cancelled = cancelled.await.unwrap_err();

    let refusals = [
        unended(panicked.as_ref().err()),
        unended(Some(&cancelled)),
        unended(None),
    ];

    let because = |(reason, why): (&str, &str)| {
        let message = format!("The request's work did not end: it {why}.");
        Stop::of(
            Refusal::new(Code::Bug, &message).with_reason(reason),
            "Report the refusal, with the request that met it.",
        )
    };
    let cancelled = ("cancelled", "was cancelled");
    let expected = [("panicked", "panicked"), cancelled, cancelled].map(because);
    assert_eq!(refusals, expected);
}
