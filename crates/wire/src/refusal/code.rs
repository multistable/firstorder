// SPDX-License-Identifier: Apache-2.0
//! The code of a refusal: what kind of failure it was, and what follows from it, its class first.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Class;
use crate::open::Grows;

/// The codes of the class [`Class::Invalid`], as one pattern: what a request says cannot be done as it is. They stand apart so that the match of every code with its class is one that a reader takes in.
macro_rules! invalid {
    () => {
        Self::ReservedTag
            | Self::NotCitable
            | Self::NotOnCard
            | Self::NotAPerson
            | Self::BeforeBrief
            | Self::EmptyWords
            | Self::TooLong
            | Self::BadRef
            | Self::BadRequest
            | Self::HoldsNul
            | Self::Leak
            | Self::BadKey
            | Self::NotACase
            | Self::UnknownRule
            | Self::BadPolicy
            | Self::Drifted
            | Self::SmokeFailed
            | Self::NotWell
            | Self::PlanShape
            | Self::PlanWithoutAim
            | Self::PlanWithoutProof
            | Self::PlanWithoutBehind
            | Self::CriterionUnknown
            | Self::PieceWithoutProof
            | Self::PieceNeedsUnknown
            | Self::PieceCycle
            | Self::MilestoneFollowsUnknown
            | Self::SignerUnknown
            | Self::TypeUnknown
            | Self::DecisionUnknown
            | Self::BudgetOverCeiling
            | Self::Invalid
    };
}

/// What kind of failure it was. A caller branches on it, and never on the message. A reader that meets a code that it does not know acts on the refusal's class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// No card has this id, key or alias.
    NoCard,
    /// The card has no comment with this id.
    NoComment,
    /// The card has no ask with this id.
    NoAsk,
    /// The card has no link with this id.
    NoLink,
    /// The card has no check of this name.
    NoCheck,
    /// The card carries no tag of this id.
    NoTag,
    /// The address names no organisation of the caller's: it is another's, none has that id, or the text is no organisation's id. Which it was is never said. Or a command that works on the database itself names one that the database does not keep, or keeps as removed.
    NoOrganisation,
    /// The address names no pool that its organisation has: it is another's, none has that id, or the text is no id; or the request's token is of another pool of the organisation. Which it was is never said.
    NoPool,
    /// The address is of another turn than the one whose attempt the request's token is of, or writes that turn's card or its number in another text than the attempt's claim gives. Which it was is never said.
    NoTurn,
    /// The address names no object of its collection that the caller may see: none has that id, it is hidden, or the text is no id. Which it was is never said.
    NoObject,
    /// The tag cannot stand beside a tag that the card already has.
    TagConflict,
    /// A hold on the card stops what was asked.
    Held,
    /// The ask is settled already: answered, withdrawn or defaulted. Where an investigation's turn hands over while no consult stands on its card, `reason` says so: `no_consult_stands`.
    AlreadySettled,
    /// Whoever asks the pause paused it already, themselves or by an agent of theirs, so it writes nothing; `details` says since when, `since`, by whom, `by`, and why, `reason`, where that pause said it.
    AlreadyPaused,
    /// It is not paused, so there is nothing to resume.
    NotPaused,
    /// What the command would add is on the card already. Where a build's turn asks a question while one of its card's stands, `reason` says so: `consult_stands`.
    Duplicate,
    /// A limit of the policy is reached.
    OverCap,
    /// The agent that asked no longer works on the card. Where a turn host asked, for the attempt that it runs, `reason` says why: `gone`, `stopped` or `lapsed`.
    NotLive,
    /// A person took the card over, and no agent acts on it.
    Taken,
    /// The move needs a brief, and the card has none.
    NoBrief,
    /// The card's work waits for a sign-off, which only a person gives.
    PersonSignoff,
    /// The card closed too long ago to be taken back into work.
    ReopenWindow,
    /// A person moves a card into that role, never an agent.
    PersonColumn,
    /// A person moves a card into waiting to start, never an agent: out of a role that waits for a yes, that move accepts it.
    PersonAcceptance,
    /// The platform moves a card into that role, never an agent.
    PlatformColumn,
    /// The card lacks the yes that what was asked waits for: it stands in a role that waits for one, or its type waits for one and nobody has said it.
    BeforeAcceptance,
    /// Nothing opens what was asked of the card as it stands.
    NoSuchMove,
    /// The card is not at the revision that the command expected: a line was written on it since the caller read it. Read the card again, and send what is still wanted under a new key. Or the object is not at the etag that a write sent: it changed, or is gone, since the caller read it. Read it again, and write what is still wanted under its etag. Or a plan was not written against its project's newest revision: read that revision, and hand the plan in again written against it.
    Stale,
    /// The key was given before with another command, and a key names one command: send this one under a new key.
    KeyReused,
    /// A newer program wrote something that this one does not know: a line of the card, which this program then neither shows nor decides anything on; the sort of the ask that is answered; or the kind of the turn that asks.
    NewerCard,
    /// The address to listen on is held by another program.
    AddressTaken,
    /// The database that the program runs itself, where none is named, is not up; `reason` says why: `root`, `no_build`, `bad_archive`, `folder`, `socket_folder`, `another_major`, `in_use`, `not_run` or `ended`.
    DatabaseDown,
    /// Another runner (of a pool) registered for the pool in the place of the one that was refused, which is not the pool's active one any more and calls no more. Where that was no roll-out, the pool is installed twice, or another runner of it runs.
    Replaced,
    /// A write would make an object whose id another object holds already.
    AlreadyExists,
    /// What was asked was sent, and its answer was lost: it may have been done and kept, with the secret that it made, or nothing was kept, and which it was is not known. Where it was kept, the same again does not give what was asked: the fix says how to see which it was.
    AnswerLost,
    /// The request shows no token of ours that its endpoint takes and the program keeps: none, one that does not read as a token, one of another type than the endpoint takes, or one that the program does not know. Or, at an endpoint that takes the forge's signature in a token's place, it carries none, or one that is not the forge's of the body that arrived. Or a person who signs in from a browser was not signed in: their browser did not come back from the issuer as the one that asked, or what the issuer gave does not say who they are, or there is no such organisation, or it has nobody whom they could be signed in as, or their invitation's code is wrong or missing. Which of these it was is never said: they start again, see that the organisation's id is right, and, if it goes on, ask an admin of it. Or the code that a page shows at `up` signs nobody in, and the message says why: it was used already; or it is not the one that `up` said, or its minute is over, which two are told alike; or this `up` said none. Its person stops `up`, runs it again and opens the address that it says. Or the request shows a browser's sign-in that has ended, or never was one, which its message says: its person signs in again.
    NotSignedIn,
    /// The token that the request shows has ended.
    TokenEnded,
    /// The card, or what was asked of it, is another's.
    NotYours,
    /// Only a person may ask this, never an agent. Where it would let a card go on that somebody else paused, took or closed, or the program, `details` says since when, `since`, by whom, `by`, and why, `reason`, where the stop said it.
    PersonOnly,
    /// No grant or relation gives the caller what was asked, or their credential does not hold it, whoever they are; `details` names the permission, the step that refused and the roles whose holders can grant it.
    NotPermitted,
    /// No one may waive this check: continuous integration, a sign-off or an approval.
    NeverWaivable,
    /// The actor named is no engineer of the policy.
    NotAnEngineer,
    /// The actor named as the card's owner may not own a card on its board.
    NotAnOwner,
    /// The cited words are neither the reporter's nor the owner's of the card, and only theirs drop it. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published.
    NotTheReporter,
    /// Another manager manages the object, and only it writes the object or hands it over; `details` names it.
    ManagedElsewhere,
    /// Commands of its own put the tag on a card and take it off, `pause` and `resume` for `paused`, so no other command names it.
    ReservedTag,
    /// The move takes no citation. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published.
    NotCitable,
    /// The cited words are not on the card. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published.
    NotOnCard,
    /// The cited words are no person's. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published.
    NotAPerson,
    /// The cited words came before the brief that they would answer. Nothing is refused with it any longer, since no command cites a person's words: it is kept because it was published.
    BeforeBrief,
    /// The words are empty.
    EmptyWords,
    /// The words are longer than the program takes.
    TooLong,
    /// A reference is malformed, or names something of the wrong sort.
    BadRef,
    /// The request is one that the program cannot take as it is written, where a command line would have been refused before any request left: a `check` that says `waived`, a `split` with no piece, or, in the order that an endpoint reads a request, a path or a method that no endpoint holds, a part of its path that is no text, a command that the program does not know, a making that does not say `If-None-Match: *`, a query that its endpoint does not read, a body past its endpoint's limit, or a body that is not the command's. Or it holds words of an agent whose words are held, and has no private form to keep them in, as a new card has none. Or a delivery of a forge's carries no id or no name of its event, or an id that is longer than the program keeps. Or it shows two credentials, a token and a browser's sign-in or two tokens; or it is a request by the sign-in of a person's browser, or one by which a page signs its person in or out, that does not say that it comes from a page of the program's own, or a sign-in by an issuer, at a program that is told of none. The message says which, and what to send instead.
    BadRequest,
    /// A text of the request's body holds a NUL character, which the program's store keeps in no text.
    HoldsNul,
    /// A text of a command, or its key, reads as holding a credential, whoever sent it: a token of this program's, or one of the other forms that the program knows. The command is not taken, and nothing of it is written. `details` says where each stands and of which form it is, and never what stands there.
    Leak,
    /// The command is given no key, or one that is not a key: 1 to 255 characters of visible ASCII.
    BadKey,
    /// A line of input is no recorded case: it is no JSON, names no rule, or holds a value that its rule cannot read, or one by reference.
    NotACase,
    /// A case names a rule that this program does not know.
    UnknownRule,
    /// The policy does not hold: a file of it is missing, is none of its files or cannot be read as a file of text, or a file holds what its shape or the context that judges it refuses; `details` lists its problems.
    BadPolicy,
    /// A card as kept differs from the fold of its lines, so what the store keeps of it is not what its log says; or the chain of a log is broken, so the log is not as it was written. `details` names each such card by its organisation and its id, and each such log by its organisation, the first line where its chain is broken and how, beside the replay's counts.
    Drifted,
    /// The walk of the card that `smoke` created is not whole. `reason` says why: the step whose line did not come in its time, `created`, `begun`, `claimed`, `started`, `ended` or `closed`; or `other_pool`, where another pool claimed the attempt, `lost`, where the attempt was lost, `ended_otherwise`, where the turn ended and not completed, `spent`, where it spent something, or `interrupted`, where a signal stopped the command. `details` says how far the walk came, and by which line the card was closed.
    SmokeFailed,
    /// A check that `doctor` made found a fault. `details` holds each check that it made, with what it found, those that found none among them.
    NotWell,
    /// The text does not read as a plan: it holds a key that a plan does not hold, a card's headline or acceptance block among them, a value of the wrong form, or a shape of a brief other than the second; or the plan names one id twice. `details` says where.
    PlanShape,
    /// The plan says no aim: what will be true when its project is done.
    PlanWithoutAim,
    /// The plan names no criterion: nothing that will be proven, and how.
    PlanWithoutProof,
    /// The plan says nothing of what keeps unfinished work from users.
    PlanWithoutBehind,
    /// A piece proves, or a milestone asks for, a criterion that the plan does not hold.
    CriterionUnknown,
    /// A piece neither proves a criterion nor says when it is done.
    PieceWithoutProof,
    /// A piece needs an id that is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed.
    PieceNeedsUnknown,
    /// Pieces and milestones of the plan need one another in a circle, so none of them can be cut.
    PieceCycle,
    /// A milestone follows an id that is no piece of the plan, nor a piece already cut.
    MilestoneFollowsUnknown,
    /// A milestone's signer is a person, named by their id, who is none of the organisation's.
    SignerUnknown,
    /// A piece or a milestone takes an id that an earlier revision of the plan held and a later one dropped.
    PieceIdReused,
    /// A criterion takes a number that an earlier revision of the plan held and a later one dropped.
    CriterionNumberReused,
    /// A piece's type is none of those that its board takes.
    TypeUnknown,
    /// A decision of the plan names, or reverses, an ask that its project's card does not hold.
    DecisionUnknown,
    /// The plan's budget is above the ceiling of a budget that is given beside it.
    BudgetOverCeiling,
    /// The piece is already cut, and its card's brief speaks for it now: a plan changes it, or a cut would make its card again.
    PieceAlreadyCut,
    /// The command could not be decided this time: the store did not answer, as a lock or a connection was not given in time, or the connection went; or a policy was kept after the command was judged and before it was decided. Or a delivery of a forge's was not taken in within the time that one is held for, whether its store was asked or not; or the body of a request did not arrive whole within the time that one is waited for, and nothing of the request was done. The same command, run again, may succeed, and so may the same delivery, sent again; one sent under a key, and a delivery, is kept once at most.
    Busy,
    /// A delivery is the forge's, and the installation of the program's app that it is for is no organisation's that is active, so nothing of it is kept. The same delivery, sent again once an organisation has that installation, may be kept.
    NoRoute,
    /// A write does not hold: a field that it does not know, or a value that does not read; `details` lists its problems, each where it is.
    Invalid,
    /// Something that the program needs in order to answer, the database, the server that it calls, the forge that `dev guards` asks, the issuer that people sign in at or the one that vouches for a pool's runner, cannot be reached now or did not answer in time; a refusal names the first two by their host, with its port or its database's name, and never by a user or a password. Or an act was stopped, or its answer was lost, and the same line again ends as was asked, or says that it was done. Where there is a finer cause, `reason` says which: `no_connection`, where nothing took a call of the server; `late`, where no answer to one came in its time; `no_issuer`, where an issuer cannot be asked, or does not answer as one; `no_credentials`, where the cloud gave the program no credentials for its database; `not_fetched`, where the archive of the Postgres that `up` runs was not fetched; `stopped`, where a signal stopped `up` before it served, and the same line again goes on from what it made; `making_lost`, where the making of an organisation with no token was sent and its answer was lost, and the same line again makes it, or finds it there; `invitation_lost`, where a member's invitation was sent and its answer was lost, so the file of its code is removed, and the same line again makes another code; `unread`, where no check of `doctor` found a fault, and one read nothing that the same line may read when it is run again, or where `dev guards` read nothing of any repository, and may then. Of `unread`, `details` says what each check found, or what is told of each repository; where the same line may read nothing more, `doctor` answers the first such check's own refusal, and `dev guards` `usage` or `bug`, with the same `details`.
    Away,
    /// The program failed, or what its store keeps does not read, as a line of a log. Where the refusal holds a `reason` or `details`, they say which; else the program's trace says where.
    Bug,
    /// The command line names no command, or gives one what it does not take: a word, a value that does not read, or an address that cannot be listened on or that its database's server refuses.
    Usage,
}

impl Code {
    /// Every code that this program refuses with, in the order of the cases, each once: a test holds the list to the codes that the published schema knows, but for the five that nothing is refused with any longer.
    pub const ALL: &[Self] = &[
        Self::NoCard,
        Self::NoComment,
        Self::NoAsk,
        Self::NoLink,
        Self::NoCheck,
        Self::NoTag,
        Self::NoOrganisation,
        Self::NoPool,
        Self::NoTurn,
        Self::NoObject,
        Self::TagConflict,
        Self::Held,
        Self::AlreadySettled,
        Self::AlreadyPaused,
        Self::NotPaused,
        Self::Duplicate,
        Self::OverCap,
        Self::NotLive,
        Self::Taken,
        Self::NoBrief,
        Self::PersonSignoff,
        Self::ReopenWindow,
        Self::PersonColumn,
        Self::PersonAcceptance,
        Self::PlatformColumn,
        Self::BeforeAcceptance,
        Self::NoSuchMove,
        Self::Stale,
        Self::KeyReused,
        Self::NewerCard,
        Self::AddressTaken,
        Self::DatabaseDown,
        Self::Replaced,
        Self::AlreadyExists,
        Self::AnswerLost,
        Self::NotSignedIn,
        Self::TokenEnded,
        Self::NotYours,
        Self::PersonOnly,
        Self::NotPermitted,
        Self::NeverWaivable,
        Self::NotAnEngineer,
        Self::NotAnOwner,
        Self::ManagedElsewhere,
        Self::ReservedTag,
        Self::EmptyWords,
        Self::TooLong,
        Self::BadRef,
        Self::BadRequest,
        Self::HoldsNul,
        Self::Leak,
        Self::BadKey,
        Self::NotACase,
        Self::UnknownRule,
        Self::BadPolicy,
        Self::Drifted,
        Self::SmokeFailed,
        Self::NotWell,
        Self::PlanShape,
        Self::PlanWithoutAim,
        Self::PlanWithoutProof,
        Self::PlanWithoutBehind,
        Self::CriterionUnknown,
        Self::PieceWithoutProof,
        Self::PieceNeedsUnknown,
        Self::PieceCycle,
        Self::MilestoneFollowsUnknown,
        Self::SignerUnknown,
        Self::PieceIdReused,
        Self::CriterionNumberReused,
        Self::TypeUnknown,
        Self::DecisionUnknown,
        Self::BudgetOverCeiling,
        Self::PieceAlreadyCut,
        Self::Busy,
        Self::NoRoute,
        Self::Invalid,
        Self::Away,
        Self::Bug,
        Self::Usage,
    ];

    /// Returns the class that the code belongs to.
    #[must_use]
    pub const fn class(self) -> Class {
        match self {
            Self::NoCard
            | Self::NoComment
            | Self::NoAsk
            | Self::NoLink
            | Self::NoCheck
            | Self::NoTag
            | Self::NoOrganisation
            | Self::NoPool
            | Self::NoTurn
            | Self::NoObject => Class::NotFound,
            Self::TagConflict
            | Self::Held
            | Self::AlreadySettled
            | Self::AlreadyPaused
            | Self::NotPaused
            | Self::Duplicate
            | Self::OverCap
            | Self::NotLive
            | Self::Taken
            | Self::NoBrief
            | Self::PersonSignoff
            | Self::ReopenWindow
            | Self::PersonColumn
            | Self::PersonAcceptance
            | Self::PlatformColumn
            | Self::BeforeAcceptance
            | Self::NoSuchMove
            | Self::Stale
            | Self::KeyReused
            | Self::NewerCard
            | Self::AddressTaken
            | Self::DatabaseDown
            | Self::PieceIdReused
            | Self::CriterionNumberReused
            | Self::PieceAlreadyCut
            | Self::Replaced
            | Self::AlreadyExists
            | Self::AnswerLost => Class::Conflict,
            Self::NotSignedIn | Self::TokenEnded => Class::Unauthenticated,
            Self::NotYours
            | Self::PersonOnly
            | Self::NotPermitted
            | Self::NeverWaivable
            | Self::NotAnEngineer
            | Self::NotAnOwner
            | Self::NotTheReporter
            | Self::ManagedElsewhere => Class::Forbidden,
            invalid!() => Class::Invalid,
            Self::Busy | Self::NoRoute | Self::Away => Class::Transient,
            Self::Bug => Class::Bug,
            Self::Usage => Class::Usage,
        }
    }

    /// Returns the status that the program exits with, which its class gives.
    #[must_use]
    pub const fn exit(self) -> u8 {
        self.class().exit()
    }

    /// Returns whether the same command, run again unchanged, may succeed, which its class gives.
    #[must_use]
    pub const fn retryable(self) -> bool {
        self.class().retryable()
    }
}

impl Grows for Code {}
