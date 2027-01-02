// SPDX-License-Identifier: Apache-2.0
//! What a turn does about a refusal of a command that it sent, by the refusal's code: true of a program that acts for no person, holds no role, and names no card but its own. What a person does about the same code is said where the board answers a person's.

use firstorder_http::{BAD_KEY, BAD_REQUEST, EMPTY_WORDS, REPORT};
use wire::{CONSULT_STANDS, Code, NO_CONSULT_STANDS, Open};

/// The codes that a turn does nothing about but report, as one pattern: a fault of the program's own, and each that no command of a turn's meets. They stand apart so that the match of every code with its fix is one that a reader takes in.
macro_rules! reported {
    () => {
        Code::Bug
            | Code::NotAnEngineer
            | Code::NotAnOwner
            | Code::NotTheReporter
            | Code::NotCitable
            | Code::NotOnCard
            | Code::NotAPerson
            | Code::BeforeBrief
            | Code::NoOrganisation
            | Code::NoObject
            | Code::NotSignedIn
            | Code::TokenEnded
            | Code::NoPool
            | Code::NoTurn
            | Code::HoldsNul
            | Code::NoRoute
            | Code::Away
            | Code::AlreadyPaused
            | Code::NotPaused
            | Code::NotLive
            | Code::TooLong
            | Code::AddressTaken
            | Code::DatabaseDown
            | Code::SmokeFailed
            | Code::NotWell
            | Code::NotACase
            | Code::UnknownRule
            | Code::BadPolicy
            | Code::Drifted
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
            | Code::Replaced
            | Code::AlreadyExists
            | Code::AnswerLost
            | Code::ManagedElsewhere
            | Code::Invalid
            | Code::Usage
    };
}

/// The fix of a command that names a thing that is not there, or that its turn does not see.
const NOT_THERE: &str = "Read the turn's card, name what it holds by the id that it has there, or what the refusal's sentence asks for, and send the command again under a new key.";

/// The fix of `bad_ref`, whose sentence asks, of an `attach`, for a file that no turn can store: nothing stores one yet.
const BAD_REF: &str = "Send no `attach`: no file can be attached yet, since nothing stores its bytes. Of any other command, read the turn's card, name what it holds by the id that it has there, or what the refusal's sentence asks for, and send the command again under a new key.";

/// The fix of a command that no turn of its kind sends as it stands.
const NOT_THE_TURNS: &str = "Leave it: the same command from a turn of this kind is refused again. Where the work needs it done, put an ask to a person on the card, once, and go on with what does not wait for it.";

/// The fix of a command that is a person's own act, `person_only`, and of a move that accepts the card, `person_acceptance`. An answer to an ask does none of these acts but a trial's verdict, so the ask is for the person to do the act, and its kind is the one that the act settles, where board's law 79 has an act settle one.
const A_PERSONS: &str = "Do not send it again: from a turn it is refused, whatever anybody answers. Put one ask on the card, unless the card holds one for it already, for a person to do the act themselves, by its name, and go on with what does not wait for it. Its kind is `acceptance` for the card's yes or no, `signoff` for its sign-off, `trial` for a trial's verdict, and `question` for any other act; it is to `engineer`, or to `everyone` where the card has no engineer. Of `ci` ask nothing: landing settles it.";

/// The fix of a command that changes nothing, or makes a thing anew.
const THERE_ALREADY: &str = "Read the turn's card, and send nothing where it holds what was asked already; where the command makes a thing of an id that exists, make a new id for it, and send the command again under a new key.";

/// The fix of a consult that is refused since another stands on its card: nothing that the turn sends gets another question through while it runs, and its end is what begins the investigation.
const ONE_CONSULT_STANDS: &str = "Read the turn's card: a consult stands on it already, and a card has one at a time. Ask no more of an investigation now, and end this turn: the investigation begins once it has ended, and a build of the card goes on after.";

/// The fix of a hand-over that is refused since no consult stands on its card. What the turn found is told by a comment all the same; the card may hold it already, where the same turn, or one before it, handed over first, and shows it to the turn, private or not, since an investigation's turns are one actor.
const NOTHING_TO_ANSWER: &str = "Read the turn's card, and send no hand-over: write what you found in a comment, unless the card holds it from you already. A hand-over answers a consult that stands, and none does.";

/// The fix of `before_acceptance`: a turn asks once for the yes that its card lacks, by the kind of ask that the yes settles, as [`A_PERSONS`] says of each.
const BEFORE_ACCEPTANCE: &str = "Read the turn's card. Where its `gate` is `gated` and nobody has said yes to it, put one ask of the kind `acceptance` on it, once, to `engineer`, or to `everyone` where the card has no engineer, and go on with what does not wait for it; otherwise send what its role allows now, under a new key.";

/// The fix of a command that its card does not take now.
const NOT_NOW: &str = "Read the turn's card, and send what its role allows now, under a new key.";

/// The fix of `taken`.
const TAKEN: &str = "Send the card nothing more: a person holds it until they hand it back, and what runs the attempt is told to stop.";

/// The fix of `held`, which a build meets that splits its card once somebody paused it.
const HELD: &str = "Read the turn's card, and send it nothing more: it stands paused until somebody resumes it, and what runs the attempt is told to stop.";

/// The fix of `tag_conflict`.
const TAG_CONFLICT: &str = "Keep one of the two tags that the refusal names: leave the other out, or take it off first where the turn may, and send the command again under a new key.";

/// The fix of `stale`.
const STALE: &str = "Read the turn's card again and decide on it as it stands; send what is still wanted under a new key, with the revision that the card now has.";

/// The fix of `key_reused`. The turns of one kind are one actor, and share one space of keys.
const KEY_REUSED: &str = "Send this command under a key that no other command was given, by this turn or by another of its kind.";

/// The fix of `leak`. It gives no bytes of the credential: they would be refused again.
const LEAK: &str = "Write it again without it: say which credential it is and where it is kept, never its characters, and send the command again; its key may be the same, unless the credential stands in that key. Tell a person on the card which credential you have read, so that they can end it.";

/// The fix of `newer_card`.
const NEWER_CARD: &str = "Send it again once the server runs a program as new as the one that wrote what the refusal names.";

/// The fix of `busy`.
const BUSY: &str = "Send the same command again, under the same key, once the store answers: nothing is kept of it twice.";

/// Returns what a turn does about a refusal for the finer cause `reason`, where its code is one that many a command is refused by, and this cause asks for something else than that code does: a consult while another stands, and a hand-over where none does. Every other cause gives nothing, so that its code says what to do.
pub(super) fn reasons_fix(reason: &str) -> Option<&'static str> {
    match reason {
        CONSULT_STANDS => Some(ONE_CONSULT_STANDS),
        NO_CONSULT_STANDS => Some(NOTHING_TO_ANSWER),
        _ => None,
    }
}

/// Returns what a turn does about a refusal of `code` that the board gives a command of its. A code that no turn meets there is reported, as one that this program does not know is. A fix that sends the turn to its card says to read it, by the words `read the turn's card`, by which the program's test holds what the command line offers a turn beside it.
#[must_use]
pub const fn turns_fix(code: &Open<Code>) -> &'static str {
    match code {
        Open::Known(code) => known(*code),
        Open::Unknown(_) => REPORT,
    }
}

/// Returns what a turn does about a refusal of `code`, one that this program knows, as [`turns_fix`] says.
const fn known(code: Code) -> &'static str {
    match code {
        Code::NoCard
        | Code::NoComment
        | Code::NoAsk
        | Code::NoLink
        | Code::NoTag
        | Code::NoCheck => NOT_THERE,
        Code::BadRef => BAD_REF,
        Code::PersonOnly | Code::PersonAcceptance => A_PERSONS,
        Code::PersonColumn
        | Code::PlatformColumn
        | Code::PersonSignoff
        | Code::NotYours
        | Code::NotPermitted
        | Code::ReopenWindow
        | Code::ReservedTag
        | Code::NeverWaivable => NOT_THE_TURNS,
        Code::AlreadySettled | Code::Duplicate => THERE_ALREADY,
        Code::BeforeAcceptance => BEFORE_ACCEPTANCE,
        Code::NoBrief | Code::NoSuchMove => NOT_NOW,
        Code::Taken => TAKEN,
        Code::Held => HELD,
        Code::TagConflict => TAG_CONFLICT,
        Code::Stale => STALE,
        Code::KeyReused => KEY_REUSED,
        Code::BadKey => BAD_KEY,
        Code::EmptyWords => EMPTY_WORDS,
        Code::BadRequest | Code::OverCap => BAD_REQUEST,
        Code::Leak => LEAK,
        Code::NewerCard => NEWER_CARD,
        Code::Busy => BUSY,
        reported!() => REPORT,
    }
}
