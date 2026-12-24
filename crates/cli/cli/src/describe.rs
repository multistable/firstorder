// SPDX-License-Identifier: Apache-2.0
//! `describe`: what the program is, and the parts that it is made of; and `describe` as the next action that every refusal offers.

use wire::{Description, Envelope, NextAction};

use crate::commands::DESCRIBE;

/// Answers `describe`: the program of `version`, described.
pub(crate) fn answer(version: &'static str) -> Envelope<Description> {
    Envelope::answered(&DESCRIBE.line(), Description::of(version), Vec::new())
}

/// Returns `describe`, as a next action: the one way that a command offers it.
pub(crate) fn describe() -> NextAction {
    NextAction::literal(&DESCRIBE.line(), DESCRIBE.says)
}
