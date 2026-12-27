// SPDX-License-Identifier: Apache-2.0
//! The calls of a pool, as its runner makes them, and why one brings no answer.

use wire::Refusal;
use wire::flow::{ClaimAnswer, ClaimCall};

/// The calls of a pool, which its runner makes one at a time, each in the published shapes themselves. Where the program is, and what shows it who calls, are the implementation's to know.
///
/// An implementation gives up a call that is not answered, later than the call itself may wait, which is `wait_s`, and never answers one call with what came for another.
pub trait PoolCalls {
    /// Makes the call `claim`, and returns what the program answered.
    ///
    /// # Errors
    ///
    /// Returns why no answer came that the runner can act on.
    fn claim(&self, call: &ClaimCall) -> Result<ClaimAnswer, Unanswered>;
}

/// Why a call brought no answer to act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered {
    /// Nothing answered, so that it is not known whether the call took effect.
    Away,
    /// The program refused the call, which changed nothing.
    Refused(Box<Refusal>),
}
