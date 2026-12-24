// SPDX-License-Identifier: Apache-2.0
//! What a part of the host answers when it cannot do what a command asks of it: the refusal, and what to do about it.

use wire::Refusal;

/// Why a part of the host could not do what a command asked of it, as the command then answers: its refusal, and what to do about it. Each part answers with this one value, so that a command hands it on as it came.
#[derive(Debug)]
pub struct Refused {
    /// The refusal.
    pub refusal: Refusal,
    /// What to do about it, as instructions.
    pub fix: String,
}
