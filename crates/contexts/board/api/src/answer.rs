// SPDX-License-Identifier: Apache-2.0
//! What an endpoint answers: the envelope that every command answers, with the HTTP status of its refusal's class, or 200 for a result; or lines, for a page of the feed.

use axum::body::Body;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use board_application::Doing;
use serde::Serialize;
use wire::endpoints::{LINES, Method};
use wire::log::FeedLine;
use wire::{Code, Envelope, Open, Refusal};

/// A request's refusal, with what to do about it where the step that refused it says.
#[derive(Debug)]
pub(crate) struct Stop {
    /// The refusal.
    pub(crate) refusal: Box<Refusal>,
    /// What to do about it, which never says its sentence again: the step's own, or none, where the refusal's code gives it at the endpoint that answers.
    pub(crate) fix: Option<String>,
}

impl From<Box<Refusal>> for Stop {
    /// Gives a refusal of the board's or of access's use cases, whose fix its code gives at the endpoint that answers.
    fn from(refusal: Box<Refusal>) -> Self {
        Self { refusal, fix: None }
    }
}

/// Returns the answer of `command`, which gives `result`: 200, and the envelope.
pub(crate) fn answered<R: Serialize>(command: &str, result: R) -> Response {
    written(
        StatusCode::OK,
        &Envelope::answered(command, result, Vec::new()),
    )
}

/// Returns the answer of `command`, which `stop` refused at an endpoint of `method`: the status of its class, and the envelope, with the step's fix, or the one that its code gives there.
pub(crate) fn refused(command: &str, method: Method, stop: Stop) -> Response {
    let status =
        StatusCode::from_u16(stop.refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let fix = stop
        .fix
        .unwrap_or_else(|| fix(&stop.refusal.code(), method).to_owned());
    written(
        status,
        &Envelope::<()>::refused(command, *stop.refusal, &fix, Vec::new()),
    )
}

/// Returns the answer that is `page`, a page of the feed: 200, and each line as one object of JSON, ended by a line feed.
pub(crate) fn lines(page: &[FeedLine]) -> Response {
    let mut text = Vec::new();
    for line in page {
        if serde_json::to_writer(&mut text, line).is_err() {
            return unwritten();
        }
        text.push(b'\n');
    }
    response(StatusCode::OK, LINES, text)
}

/// Returns `envelope` as JSON, with `status`.
fn written<R: Serialize>(status: StatusCode, envelope: &Envelope<R>) -> Response {
    match serde_json::to_vec(envelope) {
        Ok(text) => response(status, JSON, text),
        Err(_) => unwritten(),
    }
}

/// Returns the answer that stands for one that did not write as JSON: a `bug`, written here by hand.
fn unwritten() -> Response {
    let text = br#"{"ok":false,"command":"","error":{"code":"bug","class":"bug","message":"The answer did not write as JSON.","retryable":false},"next_actions":[]}"#;
    response(StatusCode::INTERNAL_SERVER_ERROR, JSON, text.to_vec())
}

/// The media type of an answer that is one object of JSON.
const JSON: &str = "application/json";

/// Returns the answer of `status` whose body is `text`, of the media type `media`.
fn response(status: StatusCode, media: &'static str, text: Vec<u8>) -> Response {
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(media));
    response
}

/// The fix of a refusal that this program did not expect, or of a bug.
const REPORT: &str = "Report the refusal, with the request that met it.";

/// The fix of a code that none of the board's endpoints refuses with today.
const NO_ENDPOINT: &str = "No endpoint of the board's refuses with this code today: report the refusal, with the request that met it.";

/// The fix of a request whose command's key is missing or is not a key.
pub(crate) const BAD_KEY: &str = "Send the command with a key of its own, of 1 to 255 characters of visible ASCII, and the same key again only with the same command.";

/// The fix of a refusal that only a person's own session may lift, which this door never serves.
const A_PERSON: &str = "Leave it to a person, in a session of their own: no token that this door reads is one, and a laptop's, the owner's own among them, is an agent's session. Of the asks on a card, such a session answers a `question` alone, where its person may: an acceptance, a sign-off and a trial's verdict are each a person's own act.";

/// The fix of `no_comment`.
const NO_COMMENT: &str = "Name a comment that the card holds, by an id that its card view lists under `comments`, and send the command again under a new key.";

/// The fix of `no_ask`.
const NO_ASK: &str = "Name an ask that the card holds, by an id that its card view lists under `asks`, and send the command again under a new key.";

/// The fix of `no_link`.
const NO_LINK: &str = "Name a link that the card holds, by an id that its card view lists under `links`, or send `link` first where the command needs one that the card lacks; then send the command again under a new key.";

/// The fix of `no_tag`.
const NO_TAG: &str = "Send nothing, or name under a new key a tag that the card carries, by an id that its card view lists under `tags`.";

/// The fix of `no_organisation`.
const NO_ORGANISATION: &str =
    "Name the organisation that the token is of, which the token's own text names after its type.";

/// The fix of `no_object`.
const NO_OBJECT: &str = "Name an object that the list of its collection holds, by its id.";

/// The fix of `already_settled`.
const ALREADY_SETTLED: &str =
    "Send nothing: the ask is settled, as its card view shows under `asks`.";

/// The fix of `duplicate`.
const DUPLICATE: &str = "Send nothing where the card holds what was asked already, as its card view shows; where the command makes a thing of an id that exists, make a new id of your own for it, and where it names one thing twice, name it once, and send it again under a new key.";

/// The fix of `before_acceptance`.
const BEFORE_ACCEPTANCE: &str = "Send what the card's role allows now, as its card view shows under `role`, under a new key, or wait until a person accepts the card.";

/// The fix of `no_such_move`.
const NO_SUCH_MOVE: &str = "Send a move or a command that the card's role allows, as its card view shows under `role`, under a new key.";

/// The fix of `not_signed_in`.
const NOT_SIGNED_IN: &str = "Call with a live token of a type that this endpoint takes, a laptop's or an automation's: on this machine's own server, for the organisation `local`, the laptop's that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; any other is a person's to give: ask whoever runs the server for a token.";

/// The fix of `token_ended`.
const TOKEN_ENDED: &str = "Call with a token of ours that has not ended: on this machine's own server, for the organisation `local`, the one that `up`, run again, writes in place of its own that ended; the first token that an organisation was made with is its first admin's, and no command writes another in its place yet; any other is a person's to give: ask whoever runs the server for a token.";

/// The fix of `not_yours`.
const NOT_YOURS: &str = "Leave it to whom the refusal's sentence names: the same command from this token is refused again.";

/// The fixes of `not_permitted`: where a command is sent, and where anything is read. A read of an object of the configuration is refused with `details`, and one of the feed with none, so the fix of a read says what to do in either case. The read of the whole policy asks several permissions, and answers with a fix of its own.
const NOT_PERMITTED: (&str, &str) = (
    "Leave it to a person whom the policy in force lists, in its people file, in a role that holds the `permission` that the refusal's `details` name, as an `owner` holds each and an `engineer` most, or to a person who holds `admin` at the organisation; once the policy lists this caller so, send the command again under a new key, but for an act that is a person's own, which no such listing lets a laptop take. Where `ask` in the `details` is empty, no role would allow it to this caller: leave it.",
    "Leave it to a person. Where the refusal has `details`, leave it to one whom the policy in force lists, in its people file, in a role that holds the `permission` that they name, as an `owner` holds each and an `engineer` most, or who holds `admin` at the organisation; once the policy lists this caller so, ask again, but where `ask` in them is empty: no role would allow it to this caller. Where the refusal has none, a person reads it themselves or by their laptop's token, and this caller never does, whatever it is granted.",
);

/// The fix of `never_waivable`.
const NEVER_WAIVABLE: &str = "Send nothing: no one waives the check or says that it is not needed, and it settles as its own runs say.";

/// The fix of `not_an_engineer`.
const NOT_AN_ENGINEER: &str = "Name a person whom the policy in force lists as an `engineer`: assign the card to one, or cite words that one wrote, for which an `owner`'s serve too, and those of whoever holds `admin` at the organisation; and send the command again under a new key.";

/// The fix of `not_an_owner`.
const NOT_AN_OWNER: &str = "Name a person whom the policy in force lists as an `owner`, an `engineer` or a `reporter`, or who holds `admin` at the organisation, and send the command again under a new key.";

/// The fix of `not_on_card`.
const NOT_ON_CARD: &str = "Cite a comment that stands on the card, by an id that its card view lists under `comments`, and send the command again under a new key.";

/// The fix of `empty_words`.
const EMPTY_WORDS: &str =
    "Give the words that the refusal names, and send the command again under a new key.";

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

/// The fixes of `bad_request`: where a command is sent, and where anything is read.
const BAD_REQUEST: (&str, &str) = (
    "Send the command again as the refusal's sentence says, under a new key.",
    "Ask again as the refusal's sentence says.",
);

/// The fixes of `busy`: where a command is sent, and where anything is read.
const BUSY: (&str, &str) = (
    "Send the same request again, under the same key, once the store answers: the policy kept last judges it.",
    "Send the same request again once the store answers.",
);

/// The fix of `newer_card`.
const NEWER_CARD: &str = "Read and act on the card with a newer program.";

/// Returns what to do about a refusal of `code` that an endpoint of `method` answers, but where the endpoint gives a fix of its own, as the read of the whole policy does for `not_permitted`: each code's own fix, true for every caller that can meet it over this door, where whoever is signed in is a laptop's session or an automation, and whoever is not may hold a pool's token. What it says differs by what a request of that method does alone, since a command takes a key and a read takes none. A code that this program does not know is a newer program's, and is reported.
#[must_use]
pub const fn fix(code: &Open<Code>, method: Method) -> &'static str {
    match code {
        Open::Known(code) => known(*code, doing(method)),
        Open::Unknown(_) => REPORT,
    }
}

/// Returns what a request to an endpoint of `method` does. No endpoint of the board's writes an object, and one that did would read as one that is sent a thing.
const fn doing(method: Method) -> Doing {
    match method {
        Method::Post | Method::Put => Doing::Sending,
        Method::Get => Doing::Reading,
    }
}

/// Returns what to do about a refusal of `code`, one that this program knows, to a request that does `doing`, as [`fix`] says.
const fn known(code: Code, doing: Doing) -> &'static str {
    match code {
        Code::NoCard => of(doing, NO_CARD),
        Code::NoComment => NO_COMMENT,
        Code::NoAsk => NO_ASK,
        Code::NoLink => NO_LINK,
        Code::NoTag => NO_TAG,
        Code::NoOrganisation => NO_ORGANISATION,
        Code::NoObject => NO_OBJECT,
        Code::AlreadySettled => ALREADY_SETTLED,
        Code::Duplicate => DUPLICATE,
        Code::PersonOnly => A_PERSON,
        Code::BeforeAcceptance => BEFORE_ACCEPTANCE,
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
        Code::NotOnCard => NOT_ON_CARD,
        Code::EmptyWords => EMPTY_WORDS,
        Code::BadRef => of(doing, BAD_REF),
        Code::BadRequest => of(doing, BAD_REQUEST),
        Code::BadKey => BAD_KEY,
        Code::Busy => of(doing, BUSY),
        Code::Bug => REPORT,
        Code::Taken
        | Code::NoBrief
        | Code::PersonSignoff
        | Code::ReopenWindow
        | Code::PersonColumn
        | Code::PlatformColumn
        | Code::NotCitable
        | Code::NotAPerson
        | Code::BeforeBrief
        | Code::NotTheReporter
        | Code::NoCheck
        | Code::NoPool
        | Code::HoldsNul
        | Code::TagConflict
        | Code::OverCap
        | Code::Away
        | Code::Held
        | Code::NotLive
        | Code::PersonAcceptance
        | Code::TooLong
        | Code::AddressTaken
        | Code::DatabaseDown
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
        | Code::AlreadyExists
        | Code::AnswerLost
        | Code::ManagedElsewhere
        | Code::Invalid
        | Code::Usage => NO_ENDPOINT,
    }
}

/// Returns the one of `fixes` that is true of a request that does `doing`: the first of one that sends a command, with its key, and the second of one that reads.
const fn of(doing: Doing, fixes: (&'static str, &'static str)) -> &'static str {
    match doing {
        Doing::Sending => fixes.0,
        Doing::Reading => fixes.1,
    }
}
