// SPDX-License-Identifier: Apache-2.0
//! `describe`: what the program is, and the parts that it is made of.

use wire::{Description, Envelope};

use crate::commands::DESCRIBE;

/// Answers `describe`: the program of `version`, described.
pub(crate) fn answer(version: &'static str) -> Envelope<Description> {
    let command = format!("firstorder {}", DESCRIBE.words);
    Envelope::answered(&command, Description::of(version), Vec::new())
}
