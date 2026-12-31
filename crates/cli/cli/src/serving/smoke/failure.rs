// SPDX-License-Identifier: Apache-2.0
//! Why a card's walk failed, as a value, and the refusal that says it: `smoke_failed`, with the step or the finding as its reason, what to do about it, and how far the walk came as its details.

use std::time::Duration;

use wire::flow::{Ending, Loss, UsdMicros};
use wire::object::Id;
use wire::{Code, Open, Refusal, Step, Unfinished};

use super::waits;
use crate::Refused;

/// Why a card's walk failed: what its lines show, a step that they did not show in time, or a request to end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Failure {
    /// A step's line did not come.
    Late {
        /// The step.
        step: Step,
        /// How long the walk waited for it.
        waited: Duration,
    },
    /// Another pool than the one that the line names claimed the attempt: this one.
    OtherPool(Id),
    /// The attempt was lost, though its turn would go on with another.
    Lost(Open<Loss>),
    /// The turn ended, and not by doing its work.
    EndedOtherwise(Open<Ending>),
    /// The turn did its work, and spent this much, which no scripted turn does.
    Spent(UsdMicros),
    /// The program was asked to end, or a line that it says could not be written.
    Interrupted,
}

impl Failure {
    /// Returns the refusal that says this failure of a walk that came as far as `unfinished` says.
    pub(super) fn refused(&self, unfinished: &Unfinished) -> Box<Refused> {
        let refusal = Refusal::new(Code::SmokeFailed, &self.message())
            .with_reason(&self.reason())
            .with_shape(unfinished);
        Refused::of(refusal, &self.fix())
    }

    /// Returns the finer cause: of a step that did not come, its name, and else a word of the code's own sentence.
    pub(super) fn reason(&self) -> String {
        match self {
            Self::Late { step, waited: _ } => Open::from(*step).to_string(),
            Self::OtherPool(_) => "other_pool".to_owned(),
            Self::Lost(_) => "lost".to_owned(),
            Self::EndedOtherwise(_) => "ended_otherwise".to_owned(),
            Self::Spent(_) => "spent".to_owned(),
            Self::Interrupted => "interrupted".to_owned(),
        }
    }

    /// Returns the sentence of the refusal. A step that `--within` cut short is said to be so, with the causes of one that had its whole wait, a real agent's turn among them, and with the one that is its own: that it had too little time.
    fn message(&self) -> String {
        match self {
            Self::Late { step, waited } => {
                let (name, wait) = (Open::from(*step), waits::of(*step));
                let (seconds, longest) = (waited.as_secs(), wait.longest.as_secs());
                let because = wait.because;
                if seconds < longest {
                    return format!(
                        "The step `{name}` did not come within the {seconds} seconds that `--within` left it, of the {longest} that it may take: {because}; or those seconds were too few."
                    );
                }
                format!("The step `{name}` did not come within {seconds} seconds: {because}.")
            }
            Self::OtherPool(pool) => {
                format!("The pool `{pool}` claimed the card's turn, and `--pool` names another.")
            }
            Self::Lost(how) => format!("The attempt of the card's turn was lost: `{how}`."),
            Self::EndedOtherwise(how) => {
                format!("The card's turn ended `{how}`, and a scripted turn ends `completed`.")
            }
            Self::Spent(spent) => {
                let spent = i64::from(*spent);
                format!(
                    "The card's turn spent {spent} millionths of a US dollar, and a scripted turn spends nothing: the pool runs a real agent."
                )
            }
            Self::Interrupted => "A signal stopped the walk before its end.".to_owned(),
        }
    }

    /// Returns what to do about the failure. It names another walk only after what its reader has to learn of this one, and of the pool, since a real agent is paid for each walk.
    fn fix(&self) -> String {
        match self {
            Self::Late { step, waited } => {
                let wait = waits::of(*step);
                let more = if *waited < wait.longest {
                    " Only then give `--within` more seconds, or leave it out, and only where the pool plays scripted turns."
                } else {
                    ""
                };
                format!("{}{more}", wait.fix)
            }
            Self::OtherPool(_) => "Give `--pool` the organisation's first pool, which takes the cards of every board, where it plays scripted turns; else walk a card in an organisation whose first pool does.".to_owned(),
            Self::Lost(_) => "Ask whoever runs the pool what its runner logged of the attempt.".to_owned(),
            Self::EndedOtherwise(_) => "Read the card's lines with `feed --card`, and ask whoever runs the pool what the attempt itself logged.".to_owned(),
            Self::Spent(_) => "Walk no card in this organisation, on any board, until its pool plays scripted turns.".to_owned(),
            Self::Interrupted => format!(
                "Read what this walk left with `feed --card`, and close its card where it stands open. Where its turn had begun, make sure that the pool plays scripted turns. Then run `smoke` again and let it end by itself: it may last up to {} seconds longer than `--within`, for a call under way and for the close, and up to {} minutes with no `--within`.",
                waits::over().as_secs(),
                waits::longest().as_secs().div_ceil(60)
            ),
        }
    }
}
