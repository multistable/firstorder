// SPDX-License-Identifier: Apache-2.0
//! The state (of a card): what holds of a card, as whoever asks why it waits is told it. Each has one code and one sentence, and says whom the card waits on by their role alone.
//!
//! A sentence is said to a person, so it holds no time, no name of a person, of a pool or of a board, and no number of a turn.

use wire::board::TagId;
use wire::flow::{StateCode, WaitsOn};

use super::HandedOnFor;

/// What holds of a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardState {
    /// How far an agent's work on the card is, from the call of the agent to its end.
    Agent(AgentState),
    /// A person holds it: an open one, or a closed one whose reporter is still to be told of its decline.
    Taken,
    /// The tag `paused` holds its turns.
    Paused,
    /// This tag, another of the policy's, holds its turns, and `paused` does not.
    HeldByTag(TagId),
    /// It owes a turn, whose beginning the pause of its organisation keeps back.
    OrganisationPaused,
    /// It is closed, was declined, and owes its reporter the telling.
    DeclineUntold,
    /// It stands short of the gate and carries no yes, its news is read, and its type, or that it has none, asks one.
    AwaitsYes,
    /// It carries no yes, where it would await one or a build would begin, and this tag says that nobody accepts it.
    NobodyAccepts(TagId),
    /// It stands short of the gate with its yes, which its type, or that it has none, asks; its news is read, and no tag says that nobody accepts it.
    HasItsYes,
    /// Its role gives a build, which a card with no yes never has, and no tag says that nobody accepts it.
    NoYes,
    /// It needs a person, and its last turn gives its next no kind.
    PutToAPerson,
    /// It owes a build for the answer to its consult, whose ask is open, and nothing else is due.
    AnswerHeld,
    /// An ask on it is open, and nothing else is due.
    Asked(AskedOf),
    /// The program handed it on for this, and nothing new was said since.
    HandedOn(HandedOnFor),
    /// Its last turn did its work, and nothing new was said since.
    NothingNew,
    /// It awaits a person's sign-off, and this comes after.
    AwaitsSignoff(AfterSignoff),
    /// It is landing, and owes no turn.
    Landing,
    /// The program's step of it fails, whatever the step is.
    Late,
    /// No engine has the lease (of the engine).
    StoodStill,
    /// It owes a step that begins no turn and stops none: a turn's end at its limit, a hand-on or a move of the platform's.
    NextStepOwed,
    /// It is closed, and its reporter is not to be told of a decline, whoever holds it.
    Closed,
}

/// How far an agent's work on a card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentState {
    /// The card owes a turn now.
    Calling,
    /// Its news gathers, and then owes a turn.
    Gathering,
    /// It owes a turn, or its turn's next attempt, and its organisation has no pool.
    NowhereToRun,
    /// It owes a turn, and the store keeps an attempt of an earlier one, whose pool calls, or which was just heard of.
    LastNotGone,
    /// Its attempt is offered to a pool with a slot of its kind, whose runner (of a pool) calls.
    InLine,
    /// The pool of its attempt has no active runner (of a pool), or its active one is silent; and the attempt is offered to it, with a slot of its kind there, or is one that the card waits to see gone and that nobody has heard of for as long: it has to go, it was not heard of for as long as a claim lasts, or it is of an earlier turn than the one owed.
    Offline,
    /// Its attempt is offered to a pool with no slot of its kind.
    NoRoom,
    /// A pool claimed its attempt.
    AtWork,
    /// Its attempt was lost, and its next is not offered yet.
    AnotherCalled,
    /// Its attempt was not heard of for as long as a claim lasts, and is not known to be gone, and its pool calls.
    GoneQuiet,
    /// Its turn has to stop, and has not ended, or its attempt was asked to go by the lapse of its claim, and was heard of since; and the pool of an attempt that one claimed calls, or the attempt was just heard of.
    Stopping,
}

/// What comes after the sign-off that a card awaits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterSignoff {
    /// A person's move: the card stands in the column that awaits a sign-off.
    Move,
    /// Its end, which a last merge still owes it: a person holds it.
    Done,
}

/// Whom an open ask waits for, as the card's readers are told it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskedOf {
    /// The card's engineer.
    Engineer,
    /// The card's reporter.
    Reporter,
    /// Anyone on the card, the reporters of the cards that duplicate it among them.
    Anyone,
}

impl CardState {
    /// Returns its code, as it is published.
    #[must_use]
    pub const fn code(&self) -> StateCode {
        match self {
            Self::Agent(state) => state.code(),
            Self::Taken => StateCode::Taken,
            Self::Paused => StateCode::Paused,
            Self::HeldByTag(_) => StateCode::HeldByTag,
            Self::OrganisationPaused => StateCode::OrganisationPaused,
            Self::DeclineUntold => StateCode::DeclineUntold,
            Self::AwaitsYes => StateCode::AwaitsYes,
            Self::NobodyAccepts(_) => StateCode::NobodyAccepts,
            Self::HasItsYes => StateCode::HasItsYes,
            Self::NoYes => StateCode::NoYes,
            Self::PutToAPerson => StateCode::PutToAPerson,
            Self::AnswerHeld => StateCode::AnswerHeld,
            Self::Asked(_) => StateCode::Asked,
            Self::HandedOn(_) => StateCode::HandedOn,
            Self::NothingNew => StateCode::NothingNew,
            Self::AwaitsSignoff(_) => StateCode::AwaitsSignoff,
            Self::Landing => StateCode::Landing,
            Self::Late => StateCode::Late,
            Self::StoodStill => StateCode::StoodStill,
            Self::NextStepOwed => StateCode::NextStepOwed,
            Self::Closed => StateCode::Closed,
        }
    }

    /// Returns whom the card waits on, by their role, or none of a closed card. A tag that holds turns is one that the policy declares, so an engineer may take it off, whoever else its setters are.
    #[must_use]
    pub const fn waits_on(&self) -> Option<WaitsOn> {
        match self {
            Self::Agent(state) => Some(state.waits_on()),
            Self::DeclineUntold | Self::Late | Self::StoodStill | Self::NextStepOwed => {
                Some(WaitsOn::Program)
            }
            Self::OrganisationPaused => Some(WaitsOn::Admin),
            Self::Taken
            | Self::Paused
            | Self::HeldByTag(_)
            | Self::AwaitsYes
            | Self::NobodyAccepts(_)
            | Self::HasItsYes
            | Self::NoYes
            | Self::PutToAPerson
            | Self::AnswerHeld
            | Self::AwaitsSignoff(_)
            | Self::Landing => Some(WaitsOn::Engineer),
            Self::Asked(whom) => Some(whom.waits_on()),
            Self::HandedOn(_) | Self::NothingNew => Some(WaitsOn::Anyone),
            Self::Closed => None,
        }
    }

    /// Returns the sentence that says it to a person.
    #[must_use]
    pub fn says(&self) -> String {
        let plain = match self {
            Self::HeldByTag(tag) => {
                return format!(
                    "The tag \"{tag}\" keeps agents off the card. One can work on it again once the tag is taken off."
                );
            }
            Self::NobodyAccepts(tag) => {
                return format!(
                    "The tag \"{tag}\" says that nobody accepts this card. An engineer takes it over, or takes the tag off."
                );
            }
            Self::Asked(whom) => {
                let whom = whom.says();
                return format!(
                    "The card waits for an answer from {whom}. An agent goes on once the answer is there."
                );
            }
            Self::HandedOn(on) => {
                let on = on.says();
                return format!("{on} A comment calls an agent again.");
            }
            Self::Agent(state) => state.says(),
            Self::Taken => {
                "A person has taken the card over. No agent works on it until it is handed back."
            }
            Self::Paused => {
                "The card is paused. No agent works on it until an engineer lets it go on."
            }
            Self::OrganisationPaused => {
                "The organisation is paused, so no agent starts. An admin has to resume it."
            }
            Self::DeclineUntold => {
                "The card was declined. An agent is still to tell whoever asked for it."
            }
            Self::AwaitsYes => {
                "The card waits for an engineer's yes. Work begins once an engineer accepts it."
            }
            Self::HasItsYes => {
                "The card has its yes, and stands before the work. An engineer moves it on, and an agent starts."
            }
            Self::NoYes => {
                "The card has no yes, so no agent builds it. An engineer accepts it where it stands."
            }
            Self::PutToAPerson => {
                "The card waits for a person, and no comment brings an agent. An engineer moves it on once it has its yes, where it needs one."
            }
            Self::AnswerHeld => {
                "An agent has answered what the card's build asked, and the answer is held for the card's engineer. The engineer passes it on, as it is or changed, or withdraws the ask that holds it: the build goes on from there."
            }
            Self::NothingNew => {
                "The agent has done what it could, and nothing new has come since. A comment calls an agent again."
            }
            Self::AwaitsSignoff(after) => after.says(),
            Self::Landing => {
                "The card waits to land. A person merges its work and closes the card: the program does neither yet."
            }
            Self::Late => {
                "The program itself is late with this card, and waits for nobody. It keeps trying."
            }
            Self::StoodStill => {
                "The program itself stands still, so no card moves. This one goes on once the program runs again."
            }
            Self::NextStepOwed => "The program is about to take its next step with the card.",
            Self::Closed => {
                "The card is closed. Nothing more happens on it unless an engineer opens it again."
            }
        };
        plain.to_owned()
    }
}

impl AgentState {
    /// Returns its code, as it is published.
    const fn code(self) -> StateCode {
        match self {
            Self::Calling => StateCode::Calling,
            Self::Gathering => StateCode::Gathering,
            Self::NowhereToRun => StateCode::NowhereToRun,
            Self::LastNotGone => StateCode::LastNotGone,
            Self::InLine => StateCode::InLine,
            Self::Offline => StateCode::Offline,
            Self::NoRoom => StateCode::NoRoom,
            Self::AtWork => StateCode::AtWork,
            Self::AnotherCalled => StateCode::AnotherCalled,
            Self::GoneQuiet => StateCode::GoneQuiet,
            Self::Stopping => StateCode::Stopping,
        }
    }

    /// Returns whom the card waits on: an admin, where what is wrong is the place where agents run, else the program.
    const fn waits_on(self) -> WaitsOn {
        match self {
            Self::NowhereToRun | Self::Offline | Self::NoRoom => WaitsOn::Admin,
            Self::Calling
            | Self::Gathering
            | Self::LastNotGone
            | Self::InLine
            | Self::AtWork
            | Self::AnotherCalled
            | Self::GoneQuiet
            | Self::Stopping => WaitsOn::Program,
        }
    }

    /// Returns the sentence that says it to a person.
    const fn says(self) -> &'static str {
        match self {
            Self::Calling => "The program is about to call an agent to the card.",
            Self::Gathering => {
                "Something was just said or changed on the card. The program waits half a minute at most for more, and then calls an agent."
            }
            Self::NowhereToRun => {
                "No agent can start: the organisation has no place where agents run. An admin has to add one."
            }
            Self::LastNotGone => {
                "The agent before is not known to be gone, and two never work on one card. The next one is called once it is."
            }
            Self::InLine => {
                "The card is in line. An agent starts as soon as there is room for one."
            }
            Self::Offline => {
                "The place where agents run is offline, so none starts. An admin has to look at it."
            }
            Self::NoRoom => {
                "The place where agents run takes no work of this kind, so none starts. An admin has to make room for it there."
            }
            Self::AtWork => {
                "An agent is at work on the card. When it needs a person, it asks on the card."
            }
            Self::AnotherCalled => {
                "The agent that had the card was lost. Another is called, and starts as soon as there is room."
            }
            Self::GoneQuiet => {
                "The agent has not been heard from for fifteen minutes. Another is called once it is known to be gone."
            }
            Self::Stopping => {
                "The agent has to stop, and has not stopped yet. No other starts on the card until it has."
            }
        }
    }
}

impl AfterSignoff {
    /// Returns the sentence of a card that awaits a sign-off.
    const fn says(self) -> &'static str {
        match self {
            Self::Move => {
                "The card waits for a person's sign-off, and no comment brings an agent. An engineer signs it off, and then moves it on."
            }
            Self::Done => {
                "The card's work has merged, and the card waits for a person's sign-off. An engineer signs it off, and the program then closes it."
            }
        }
    }
}

impl AskedOf {
    /// Returns the role that the card waits on.
    const fn waits_on(self) -> WaitsOn {
        match self {
            Self::Engineer => WaitsOn::Engineer,
            Self::Reporter => WaitsOn::Reporter,
            Self::Anyone => WaitsOn::Anyone,
        }
    }

    /// Returns the words that name them in the sentence of an ask.
    const fn says(self) -> &'static str {
        match self {
            Self::Engineer => "its engineer",
            Self::Reporter => "whoever asked for it",
            Self::Anyone => "anyone on it",
        }
    }
}
