// SPDX-License-Identifier: Apache-2.0
//! The calls of a pool, as its runner makes them, and why one brings no answer.

use std::fmt::{self, Display, Formatter};

use client::Stop;
use wire::Code;
use wire::flow::{
    Acknowledged, ClaimAnswer, ClaimCall, RegisterCall, RetireCall, ReturnAnswer, ReturnCall,
};

/// The calls of a pool, which its runner makes one at a time, each in the published shapes themselves. Where the program is, and what shows it who calls, are the implementation's to know.
///
/// An implementation gives up a call that is not answered, later than the call itself may wait, which is `wait_s`, and never answers one call with what came for another.
pub trait ProgramCalls {
    /// Makes the call `register`, by which its runner asks to be its pool's active one, however often it is made.
    ///
    /// # Errors
    ///
    /// Returns why no answer came that the runner can act on.
    fn register(&self, call: &RegisterCall) -> Result<Acknowledged, Unanswered>;

    /// Makes the call `claim`, and returns what the program answered.
    ///
    /// # Errors
    ///
    /// Returns why no answer came that the runner can act on.
    fn claim(&self, call: &ClaimCall) -> Result<ClaimAnswer, Unanswered>;

    /// Makes the call `return`, by which its runner hands one attempt back, and returns what the program answered. A return that was taken may be made again, and then changes nothing more.
    ///
    /// # Errors
    ///
    /// Returns why no answer came that the runner can act on.
    fn hand_back(&self, call: &ReturnCall) -> Result<ReturnAnswer, Unanswered>;

    /// Makes the call `retire`, by which its runner says that it calls no more.
    ///
    /// # Errors
    ///
    /// Returns why no answer came that the runner can act on.
    fn retire(&self, call: &RetireCall) -> Result<Acknowledged, Unanswered>;
}

/// One of a pool's calls, which a log line names by its published word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolCall {
    /// `register`.
    Register,
    /// `claim`.
    Claim,
    /// `return`.
    Return,
    /// `retire`.
    Retire,
}

impl Display for PoolCall {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Register => "register",
            Self::Claim => "claim",
            Self::Return => "return",
            Self::Retire => "retire",
        })
    }
}

/// Why a call brought no answer to act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered {
    /// Nothing answered, or a gateway did for a program that did not, so that it is not known whether the call took effect.
    Away,
    /// The program refused the call, or answered what does not read, or what answered over TLS was not believed to be the program, or asked for a certificate of the runner's own: the refusal, and what to do about it, as the program wrote both, or as the client says them where the program wrote none.
    Refused(Box<Stop>),
}

impl Unanswered {
    /// Whether the program met a fault of its own, `bug`, which may last: of this one call, and of no other.
    pub(crate) fn is_a_bug(&self) -> bool {
        match self {
            Self::Away => false,
            Self::Refused(stop) => stop.refusal.code() == Code::Bug,
        }
    }

    /// Returns the code of what may have passed by the time that the call is made again: `away`, or that of a refusal after which the client says that it may.
    ///
    /// # Errors
    ///
    /// Returns the refusal, with its fix, where the same call would be refused again, so that a person must mend it.
    pub(crate) fn passing(self) -> Result<String, Box<Stop>> {
        match self {
            Self::Away => Ok("away".to_owned()),
            Self::Refused(stop) if stop.may_pass() => Ok(stop.refusal.code().to_string()),
            Self::Refused(stop) => Err(stop),
        }
    }
}
