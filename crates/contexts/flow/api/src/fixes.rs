// SPDX-License-Identifier: Apache-2.0
//! What to do about a refusal of a read, by the refusal's code: of why a card waits, for whoever may read it, of the card of a turn, for what runs the turn, and of how an organisation stands, for whoever asks it. What a turn does about a refusal of a command that it sent is said beside its commands.

use firstorder_http::{AGAIN, ELSEWHERE, NOT_SIGNED_IN, REPORT, TOKEN_ENDED};
use wire::{Code, Open};

/// What to do about a read, of why a card waits or of how an organisation stands, that a store was too busy for.
pub(crate) const BUSY: &str = "Send the same request again once the store answers.";

/// The codes that a read has no fix of its own for, as one pattern: those that no read has one for, which none meets but a `bug` that says in its own sentence what it met, and those of `also`. They stand apart so that the match of every other code with its fix is one that a reader takes in.
macro_rules! no_fix {
    ($($also:ident)|*) => {
        Code::NoComment
            | Code::NoAsk
            | Code::NoLink
            | Code::NoCheck
            | Code::NoTag
            | Code::NoPool
            | Code::NoTurn
            | Code::NoObject
            | Code::TagConflict
            | Code::Held
            | Code::AlreadySettled
            | Code::AlreadyPaused
            | Code::NotPaused
            | Code::Duplicate
            | Code::OverCap
            | Code::NotLive
            | Code::Taken
            | Code::NoBrief
            | Code::PersonSignoff
            | Code::ReopenWindow
            | Code::PersonColumn
            | Code::PersonAcceptance
            | Code::PlatformColumn
            | Code::BeforeAcceptance
            | Code::NoSuchMove
            | Code::Stale
            | Code::KeyReused
            | Code::AddressTaken
            | Code::DatabaseDown
            | Code::Replaced
            | Code::AlreadyExists
            | Code::AnswerLost
            | Code::NotYours
            | Code::PersonOnly
            | Code::NeverWaivable
            | Code::NotAnEngineer
            | Code::NotAnOwner
            | Code::NotTheReporter
            | Code::ManagedElsewhere
            | Code::ReservedTag
            | Code::NotCitable
            | Code::NotOnCard
            | Code::NotAPerson
            | Code::BeforeBrief
            | Code::EmptyWords
            | Code::TooLong
            | Code::BadRequest
            | Code::HoldsNul
            | Code::Leak
            | Code::BadKey
            | Code::NotACase
            | Code::UnknownRule
            | Code::BadPolicy
            | Code::Drifted
            | Code::SmokeFailed
            | Code::NotWell
            | Code::PlanShape
            | Code::PlanWithoutAim
            | Code::PlanWithoutProof
            | Code::PlanWithoutBehind
            | Code::CriterionUnknown
            | Code::PieceWithoutProof
            | Code::PieceNeedsUnknown
            | Code::PieceCycle
            | Code::MilestoneFollowsUnknown
            | Code::SignerUnknown
            | Code::PieceIdReused
            | Code::CriterionNumberReused
            | Code::TypeUnknown
            | Code::DecisionUnknown
            | Code::BudgetOverCeiling
            | Code::PieceAlreadyCut
            | Code::NoRoute
            | Code::Invalid
            | Code::Away
            | Code::Bug
            | Code::Usage
            $(| Code::$also)*
    };
}

/// Returns what to do about a refusal of `code` of a read of why a card waits. Those of a token are the words of every endpoint that a laptop's token opens. A code that the read does not meet is reported, as one that this program does not know is.
pub(crate) const fn of_why(code: &Open<Code>) -> &'static str {
    match code {
        Open::Known(Code::NotSignedIn) => NOT_SIGNED_IN,
        Open::Known(Code::TokenEnded) => TOKEN_ENDED,
        Open::Known(Code::NoOrganisation) => ELSEWHERE,
        Open::Known(Code::NoCard) => "Name a card that the board holds, by its id or its key.",
        Open::Known(Code::BadRef) => {
            "Name the card by its id or by its key, as its card view gives both."
        }
        Open::Known(Code::NewerCard) => "Ask a newer program why the card waits.",
        Open::Known(Code::Busy) => BUSY,
        Open::Known(no_fix!(NotPermitted)) | Open::Unknown(_) => REPORT,
    }
}

/// Returns what to do about a refusal of `code` that the read of a turn's card meets, whose token is judged before any card is read, and whose card is its attempt's own. A code that the read does not meet is reported, as one that this program does not know is.
pub(crate) const fn of_a_turns_card(code: &Open<Code>) -> &'static str {
    match code {
        Open::Known(Code::Busy) => AGAIN,
        Open::Known(Code::NewerCard) => {
            "Ask again once the server runs a program as new as the one that wrote what the refusal names."
        }
        Open::Known(
            no_fix!(NotSignedIn | TokenEnded | NoOrganisation | NoCard | BadRef | NotPermitted),
        )
        | Open::Unknown(_) => REPORT,
    }
}

/// Returns what to do about a refusal of `code` of a read of how an organisation stands. Those of a token are the words of every endpoint that a laptop's token opens, and a code that the read does not meet is reported, as by [`of_why`].
pub(crate) const fn of_state(code: &Open<Code>) -> &'static str {
    match code {
        Open::Known(Code::NotSignedIn) => NOT_SIGNED_IN,
        Open::Known(Code::TokenEnded) => TOKEN_ENDED,
        Open::Known(Code::NoOrganisation) => ELSEWHERE,
        Open::Known(Code::NotPermitted) => {
            "Leave it to whoever reads every board of the organisation, as each person whom the policy lists does, but a guest."
        }
        Open::Known(Code::Busy) => BUSY,
        Open::Known(no_fix!(NoCard | BadRef | NewerCard)) | Open::Unknown(_) => REPORT,
    }
}
