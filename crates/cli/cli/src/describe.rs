// SPDX-License-Identifier: Apache-2.0
//! `describe`: what the program is, and the parts that it is made of; and `describe` as the next action that a refusal offers last, after the line run again where that may mend it, or `card show` where a card command's refusal sends its caller to the card, but for a policy's problems, which offer `policy check` of its folder alone.

use wire::{Description, Envelope, NextAction, Refusal};

use crate::commands::DESCRIBE;

/// Answers `describe`: the program of `version`, described.
pub(crate) fn answer(version: &'static str) -> Envelope<Description> {
    Envelope::answered(&DESCRIBE.line(), Description::of(version), Vec::new())
}

/// Returns `describe`, as a next action: the one way that a command offers it.
pub(crate) fn describe() -> NextAction {
    NextAction::literal(&DESCRIBE.line(), DESCRIBE.says)
}

/// Returns what a command refused with `refusal` offers to run next: `again`, the line run again, first where there is one and running it again may mend the refusal, and then `describe`. A part's refusal is offered by it, and a server's, but for one that sends its caller to the card, whether the server's or a card command's of its own line, which `looking` in `card.rs` offers.
pub(crate) fn offered(refusal: &Refusal, again: Option<NextAction>) -> Vec<NextAction> {
    match again {
        Some(again) if refusal.retryable() => vec![again, describe()],
        Some(_) | None => vec![describe()],
    }
}
