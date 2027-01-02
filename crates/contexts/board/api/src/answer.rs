// SPDX-License-Identifier: Apache-2.0
//! What an endpoint of the board's says to do about a refusal: what the step that refused the request says, or else what the refusal's code gives at that endpoint. How an answer is written is `firstorder_http`'s, alike at every endpoint.

use board_application::Doing;
use firstorder_http::{
    BAD_KEY, BAD_REQUEST, ELSEWHERE, EMPTY_WORDS, NOT_SIGNED_IN, REPORT, TOKEN_ENDED, judged,
};
use wire::endpoints::Method;
use wire::{Code, Open, Refusal};

/// Why a request is refused, by who says what to do about it.
#[derive(Debug)]
pub(crate) enum Stop {
    /// The step that refused it, as each does that reads the request.
    Said(firstorder_http::Stop),
    /// The refusal's code, at the endpoint that answers, where a use case of the board's or of access's refused it.
    Judged(Box<Refusal>),
}

impl From<firstorder_http::Stop> for Stop {
    /// Gives the refusal of a step that says what to do about it.
    fn from(stop: firstorder_http::Stop) -> Self {
        Self::Said(stop)
    }
}

impl From<Box<Refusal>> for Stop {
    /// Gives a refusal of the board's or of access's use cases, whose fix its code gives at the endpoint that answers.
    fn from(refusal: Box<Refusal>) -> Self {
        Self::Judged(refusal)
    }
}

impl Stop {
    /// Returns the refusal with its fix, as every endpoint answers one: the step's own fix, or the one that the refusal's code gives at an endpoint of `method`.
    pub(crate) fn fixed(self, method: Method) -> firstorder_http::Stop {
        match self {
            Self::Said(stop) => stop,
            Self::Judged(refusal) => judged(*refusal, |code| fix(code, method)),
        }
    }
}

/// The fix of a code that none of the board's endpoints refuses with today.
const NO_ENDPOINT: &str = "No endpoint of the board's refuses with this code today: report the refusal, with the request that met it.";

/// The fix of a refusal that only a person's own session may lift, which a browser that they signed in from has and no token is.
pub(crate) const A_PERSON: &str = "Leave it to a person, who does it signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's.";

/// The fix of `no_comment`.
const NO_COMMENT: &str = "Name a comment that the card holds, by an id that its card view lists under `comments`, and send the command again under a new key.";

/// The fix of `no_ask`.
const NO_ASK: &str = "Name an ask that the card holds, by an id that its card view lists under `asks`, and send the command again under a new key.";

/// The fix of `no_link`.
const NO_LINK: &str = "Name a link that the card holds, by an id that its card view lists under `links`, or send `link` first where the command needs one that the card lacks; then send the command again under a new key.";

/// The fix of `no_tag`.
const NO_TAG: &str = "Send nothing, or name under a new key a tag that the card carries, by an id that its card view lists under `tags`.";

/// The fix of `no_object`.
const NO_OBJECT: &str = "Name an object that the list of its collection holds, by its id.";

/// The fix of `no_brief`.
const NO_BRIEF: &str = "Read the card again and answer the brief that it holds now, by that brief's own revision, under a new key.";

/// The fix of `no_check`.
const NO_CHECK: &str = "Name a check that the card holds, by its name and its subject, and send the command again under a new key.";

/// The fix of `tag_conflict`.
const TAG_CONFLICT: &str = "Under a new key, name one alone of the tags that disagree; or, where the card carries the other already, send `untag` for that one first.";

/// The fix of `over_cap`.
const OVER_CAP: &str = "Under a new key, create the card without the tag that the refusal names, or create it with the tag tomorrow.";

/// The fix of `already_settled`.
const ALREADY_SETTLED: &str =
    "Send nothing: the ask is settled, as its card view shows under `asks`.";

/// The fix of `already_paused`, which a person meets whose own pause stands, or an agent of theirs.
const ALREADY_PAUSED: &str = "Send nothing: the card stands paused in your name already, by you or by an agent of yours, whoever else paused it. Since when and why stand in the refusal's `details` and on the card itself.";

/// The fix of `not_paused`.
const NOT_PAUSED: &str = "Send nothing: the card stands as the command would leave it.";

/// The fix of `held`, which a split of a paused card meets.
const HELD: &str = "Read the card, whose card view says under `paused` who paused it, and once it is resumed, send the command again under a new key.";

/// The fix of `reserved_tag`.
const RESERVED_TAG: &str = "Leave the tag out. An engineer, or an agent on their laptop, sends `pause` to a card to put it there and `resume` to take it off.";

/// The fix of `duplicate`.
const DUPLICATE: &str = "Send nothing where the card holds what was asked already, as its card view shows; where the command makes a thing of an id that exists, make a new id of your own for it, and where it names one thing twice, name it once, and send it again under a new key.";

/// The fix of `before_acceptance`, whose yes is a person's own act, as [`A_PERSON`] says of each.
const BEFORE_ACCEPTANCE: &str = "Where the card is to go on, leave its yes to an engineer, who accepts it signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's. A card that went on with no yes is moved back into waiting for a yes, where its page asks for one, and whoever takes the card works on it without one. Until then, and where the command was for something else, send only what the card takes as it stands, as its card view shows under `role`, under a new key.";

/// The fix of `person_signoff`, whose sign-off is a person's own act, as [`A_PERSON`] says of each.
const PERSON_SIGNOFF: &str = "Leave it to the card's engineer or an owner, who signs its work off signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's. Once the card's check `signoff` has passed, send the command again under a new key.";

/// The fix of `no_such_move`.
const NO_SUCH_MOVE: &str = "Send a move or a command that the card's role allows, as its card view shows under `role`, under a new key.";

/// The fix of `not_yours`.
const NOT_YOURS: &str = "Leave it to whom the refusal's sentence names: the same command from this caller is refused again.";

/// The fixes of `not_permitted`: where a command is sent, and where anything is read. A read of an object of the configuration is refused with `details`, and one of the feed with none, so the fix of a read says what to do in either case. The read of the whole policy asks several permissions, and answers with a fix of its own.
const NOT_PERMITTED: (&str, &str) = (
    "Leave it to a person whom the policy in force lists, in its people file, in a role that holds the `permission` that the refusal's `details` name, as an `owner` holds each and an `engineer` most, or to a person who holds `admin` at the organisation; once the policy lists this caller so, send the command again under a new key, but for an act that is a person's own, which no such listing lets a laptop take. Where `ask` in the `details` is empty, no role would allow it to this caller: leave it.",
    "Leave it to a person. Where the refusal has `details`, leave it to one whom the policy in force lists, in its people file, in a role that holds the `permission` that they name, as an `owner` holds each and an `engineer` most, or who holds `admin` at the organisation; once the policy lists this caller so, ask again, but where `ask` in them is empty: no role would allow it to this caller. Where the refusal has none, a person reads it themselves or by their laptop's token, and this caller never does, whatever it is granted.",
);

/// The fix of `never_waivable`.
const NEVER_WAIVABLE: &str = "Send nothing: no one waives the check or says that it is not needed, and it settles as its own runs say.";

/// The fix of `not_an_engineer`.
const NOT_AN_ENGINEER: &str = "Name a person whom the policy in force lists as an `engineer` and who has signed in; where none of them has, the first whom it lists as an `owner` and who has; and where no owner has either, the organisation's first admin. Then send the command again under a new key.";

/// The fix of `not_an_owner`.
const NOT_AN_OWNER: &str = "Name a person whom the policy in force lists as an `owner`, an `engineer` or a `reporter`, or who holds `admin` at the organisation, and send the command again under a new key.";

/// The fix of `leak`, for a person who wrote the words and for a program that sends them.
const LEAK: &str = "Write it again without it: say which credential it is and where it is kept, never its characters. An example is written as its beginning and `…`. If anybody else saw it, end the key where it was made. Then send the command again; the command's own key may be the same, unless the credential stands in that key.";

/// The fix of `key_reused`.
const KEY_REUSED: &str = "Send this command under a key that no other command was given.";

/// The fix of `stale`, which adds to its sentence what to expect next.
const STALE: &str = "Read the card again and decide on it as it stands; send what is still wanted under a new key, expecting the revision that its card view now shows.";

/// The fixes of `no_card`: where a command is sent, and where a card is read.
const NO_CARD: (&str, &str) = (
    "Name a card that the board holds, by its id or its key, and send the command again under a new key: the command `create` makes a card.",
    "Name a card that the board holds, by its id or its key: the command `create` makes one.",
);

/// The fixes of `bad_ref`: where a command is sent, and where a card is read.
const BAD_REF: (&str, &str) = (
    "Name, under a new key, each thing of the sort that the refusal asks for: a board that the policy states and that this caller sees, a channel that the board has, a card by its id or its key, an option that the ask offers. A caller who sees no board has none to name: leave it until a person lists them in the policy's people file, as an `engineer` or a `reporter`, and then send the create again under a new key. No endpoint stores a file's bytes yet, so `attach` is not sent here.",
    "Read the card by its id or by its key, as its card view gives both.",
);

/// The fix of `bad_request` where anything is read. Where a command is sent it is the one that whoever sends one is given.
const ASK_AGAIN: &str = "Ask again as the refusal's sentence says.";

/// The fixes of `busy`: where a command is sent, and where anything is read.
const BUSY: (&str, &str) = (
    "Send the same request again, under the same key, once the store answers: the policy kept last judges it.",
    "Send the same request again once the store answers.",
);

/// The fix of `newer_card`.
const NEWER_CARD: &str = "Read and act on the card with a newer program.";

/// Returns what to do about a refusal of `code` that an endpoint of `method` answers, but where the endpoint gives a fix of its own, as the read of the whole policy does for `not_permitted` and a resume does for `person_only`: each code's own fix, true for every caller that can meet it over this door, where whoever is signed in is a laptop's session, an automation or a person at a page, and whoever is not may hold a pool's token. A request that shows a browser's sign-in which signs nobody in there, or that shows nothing, is refused as it is read, with a fix that says what a person at a page does, so `not_signed_in` and `no_organisation` have here what is true of a token. What it says differs by what a request of that method does alone, since a command takes a key and a read takes none. A code that this program does not know is a newer program's, and is reported.
#[must_use]
pub fn fix(code: &Open<Code>, method: Method) -> &'static str {
    match code {
        Open::Known(code) => known(*code, doing(method)),
        Open::Unknown(_) => REPORT,
    }
}

/// Returns what a request to an endpoint of `method` does. No endpoint of the board's writes an object or ends one, and one that did would read as one that is sent a thing.
pub(crate) const fn doing(method: Method) -> Doing {
    match method {
        Method::Post | Method::Put | Method::Delete => Doing::Sending,
        Method::Get => Doing::Reading,
    }
}

/// The codes that no request to an endpoint of the board's meets today, as one pattern; why each is met by none, the tests say. They stand apart so that the match of every other code with its fix is one that a reader takes in.
macro_rules! unmet {
    () => {
        Code::Taken
            | Code::ReopenWindow
            | Code::PersonColumn
            | Code::PlatformColumn
            | Code::NotCitable
            | Code::NotOnCard
            | Code::NotAPerson
            | Code::BeforeBrief
            | Code::NotTheReporter
            | Code::NoPool
            | Code::NoTurn
            | Code::HoldsNul
            | Code::NoRoute
            | Code::Away
            | Code::NotLive
            | Code::PersonAcceptance
            | Code::TooLong
            | Code::AddressTaken
            | Code::DatabaseDown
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
            | Code::Replaced
            | Code::AlreadyExists
            | Code::AnswerLost
            | Code::ManagedElsewhere
            | Code::Invalid
            | Code::Usage
    };
}

/// Returns what to do about a refusal of `code`, one that this program knows, to a request that does `doing`, as [`fix`] says.
const fn known(code: Code, doing: Doing) -> &'static str {
    match code {
        Code::NoCard => of(doing, NO_CARD),
        Code::NoComment => NO_COMMENT,
        Code::NoAsk => NO_ASK,
        Code::NoLink => NO_LINK,
        Code::NoTag => NO_TAG,
        Code::NoBrief => NO_BRIEF,
        Code::NoCheck => NO_CHECK,
        Code::TagConflict => TAG_CONFLICT,
        Code::OverCap => OVER_CAP,
        Code::NoOrganisation => ELSEWHERE,
        Code::NoObject => NO_OBJECT,
        Code::AlreadySettled => ALREADY_SETTLED,
        Code::AlreadyPaused => ALREADY_PAUSED,
        Code::NotPaused => NOT_PAUSED,
        Code::ReservedTag => RESERVED_TAG,
        Code::Held => HELD,
        Code::Duplicate => DUPLICATE,
        Code::PersonOnly => A_PERSON,
        Code::BeforeAcceptance => BEFORE_ACCEPTANCE,
        Code::PersonSignoff => PERSON_SIGNOFF,
        Code::NoSuchMove => NO_SUCH_MOVE,
        Code::Stale => STALE,
        Code::KeyReused => KEY_REUSED,
        Code::NewerCard => NEWER_CARD,
        Code::NotSignedIn => NOT_SIGNED_IN,
        Code::TokenEnded => TOKEN_ENDED,
        Code::NotYours => NOT_YOURS,
        Code::NotPermitted => of(doing, NOT_PERMITTED),
        Code::NeverWaivable => NEVER_WAIVABLE,
        Code::NotAnEngineer => NOT_AN_ENGINEER,
        Code::NotAnOwner => NOT_AN_OWNER,
        Code::EmptyWords => EMPTY_WORDS,
        Code::Leak => LEAK,
        Code::BadRef => of(doing, BAD_REF),
        Code::BadRequest => of(doing, (BAD_REQUEST, ASK_AGAIN)),
        Code::BadKey => BAD_KEY,
        Code::Busy => of(doing, BUSY),
        Code::Bug => REPORT,
        unmet!() => NO_ENDPOINT,
    }
}

/// Returns the one of `fixes` that is true of a request that does `doing`: the first of one that sends a command, with its key, and the second of one that reads.
const fn of(doing: Doing, fixes: (&'static str, &'static str)) -> &'static str {
    match doing {
        Doing::Sending => fixes.0,
        Doing::Reading => fixes.1,
    }
}
