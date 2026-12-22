// SPDX-License-Identifier: Apache-2.0
//! What an endpoint answers: the envelope that every command answers, with the HTTP status of its refusal's class, or 200 for a result.

use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::Response;
use serde::Serialize;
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

/// Which endpoint answers a request, since what a refusal's fix says differs by it: a read takes no key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endpoint {
    /// `POST /v1/cards`, which creates a card.
    Create,
    /// `POST /v1/cards/{card}/{command}`, which sends a command to a card.
    Command,
    /// `GET /v1/cards/{card}`, which reads a card.
    Read,
}

/// Returns the answer of `command`, which gives `result`: 200, and the envelope.
pub(crate) fn answered<R: Serialize>(command: &str, result: R) -> Response {
    written(
        StatusCode::OK,
        &Envelope::answered(command, result, Vec::new()),
    )
}

/// Returns the answer of `command`, which `stop` refused at `endpoint`: the status of its class, and the envelope, with the step's fix, or the one that its code gives at `endpoint`.
pub(crate) fn refused(command: &str, endpoint: Endpoint, stop: Stop) -> Response {
    let status =
        StatusCode::from_u16(stop.refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let fix = stop
        .fix
        .unwrap_or_else(|| fix(&stop.refusal.code(), endpoint).to_owned());
    written(
        status,
        &Envelope::<()>::refused(command, *stop.refusal, &fix, Vec::new()),
    )
}

/// Returns `envelope` as JSON, with `status`.
fn written<R: Serialize>(status: StatusCode, envelope: &Envelope<R>) -> Response {
    let (status, text) = match serde_json::to_vec(envelope) {
        Ok(text) => (status, text),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            br#"{"ok":false,"command":"","error":{"code":"bug","class":"bug","message":"The answer did not write as JSON.","retryable":false},"next_actions":[]}"#.to_vec(),
        ),
    };
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/json"),
    );
    response
}

/// The fix of a refusal that this program did not expect, or of a bug.
const REPORT: &str = "Report the refusal, with the request that met it.";

/// The fix of a code that no endpoint refuses with today.
const NO_ENDPOINT: &str =
    "No endpoint refuses with this code today: report the refusal, with the request that met it.";

/// The fix of a request whose command's key is missing or is not a key.
pub(crate) const BAD_KEY: &str = "Send the command with a key of its own, of 1 to 255 characters of visible ASCII, in the header `Idempotency-Key`, and the same key again only with the same command.";

/// The fix of a refusal that only a person's own session may lift, which this door never serves.
const A_PERSON: &str = "Leave it to a person, in a session of their own: every token that this door reads is a laptop's session, an agent's, the owner's own among them.";

/// The fix of `no_comment`.
const NO_COMMENT: &str = "Name a comment that the card holds, by an id that its card view lists under `comments`, and send the command again under a new key.";

/// The fix of `no_ask`.
const NO_ASK: &str = "Name an ask that the card holds, by an id that its card view lists under `asks`, and send the command again under a new key.";

/// The fix of `no_link`.
const NO_LINK: &str = "Name a link that the card holds, by an id that its card view lists under `links`, or send `link` first where the command needs one that the card lacks; then send the command again under a new key.";

/// The fix of `no_check`.
const NO_CHECK: &str = "Name a check that the card holds, by a name that its card view lists under `checks`, and send the command again under a new key.";

/// The fix of `no_tag`.
const NO_TAG: &str = "Send nothing, or name under a new key a tag that the card carries, by a name that its card view lists under `tags`.";

/// The fix of `tag_conflict`.
const TAG_CONFLICT: &str = "Keep one tag of a group on a card: leave the other out of the command, or send `untag` of the one that the card carries first; then send the command again under a new key.";

/// The fix of `already_settled`.
const ALREADY_SETTLED: &str =
    "Send nothing: the ask is settled, as its card view shows under `asks`.";

/// The fix of `duplicate`.
const DUPLICATE: &str = "Send nothing where the card holds what was asked already, as its card view shows; where the command makes a thing of an id that exists, make a new id of your own for it, and where it names one thing twice, name it once, and send it again under a new key.";

/// The fix of `over_cap`.
const OVER_CAP: &str =
    "Create the card without the tag whose cap it met, or with it on a later day, under a new key.";

/// The fix of `taken`.
const TAKEN: &str = "Send the command again under a new key once the person who holds the card hands it back, as its card view shows under `holder`.";

/// The fix of `no_brief`.
const NO_BRIEF: &str = "Read the card's brief on its card view, under `brief`: a move that needs one waits until one is handed in, and an answer names the revision of the one that stands. Then send the command again under a new key.";

/// The fix of `person_signoff`.
const PERSON_SIGNOFF: &str = "Leave the move to a person, who gives the sign-off first: every token that this door reads is a laptop's session, an agent's, and no agent gives it.";

/// The fix of `reopen_window`.
const REOPEN_WINDOW: &str =
    "Leave the card to a person, or create a new card for the work with `POST /v1/cards`.";

/// The fix of `platform_column`.
const PLATFORM_COLUMN: &str =
    "Send nothing: the platform makes the move when the card's work calls for it.";

/// The fix of `before_acceptance`.
const BEFORE_ACCEPTANCE: &str = "Send what the card's role allows now, as its card view shows under `role`, under a new key, or wait until a person accepts the card.";

/// The fix of `no_such_move`.
const NO_SUCH_MOVE: &str = "Send a move or a command that the card's role allows, as its card view shows under `role`, under a new key.";

/// The fix of `not_signed_in`.
const NOT_SIGNED_IN: &str = "Send the request with a live token of ours, as `Authorization: Bearer <token>`: today the first token alone, which `serve --first-token` writes for the first owner.";

/// The fix of `token_ended`.
const TOKEN_ENDED: &str = "Send the request with a token of ours that has not ended, as `Authorization: Bearer <token>`: today a new first token, which `serve --first-token` writes for the first owner once no owner holds a live one.";

/// The fix of `not_yours`.
const NOT_YOURS: &str = "Leave it to whom the refusal's sentence names: the same command from this token is refused again.";

/// The fix of `never_waivable`.
const NEVER_WAIVABLE: &str = "Send nothing: no one waives the check or says that it is not needed, and it settles as its own runs say.";

/// The fix of `not_an_engineer`.
const NOT_AN_ENGINEER: &str = "Name an engineer of the policy in force: cite words that one wrote, or assign the card to one, and send the command again under a new key.";

/// The fix of `not_the_reporter`.
const NOT_THE_REPORTER: &str = "Cite words that the card's reporter wrote, as its card view names them under `reporter`, and send the move again under a new key; else leave the drop to an engineer.";

/// The fix of `not_on_card`.
const NOT_ON_CARD: &str = "Cite a comment that stands on the card, by an id that its card view lists under `comments`, and send the command again under a new key.";

/// The fix of `not_a_person`.
const NOT_A_PERSON: &str = "Cite words that a person wrote, not an agent, an extension or the platform, and send the command again under a new key.";

/// The fix of `before_brief`.
const BEFORE_BRIEF: &str = "Cite words written after the card's brief, which its card view shows under `brief`, and send the command again under a new key.";

/// The fix of `empty_words`.
const EMPTY_WORDS: &str =
    "Give the words that the refusal names, and send the command again under a new key.";

/// The fix of `stale`.
const STALE: &str = "Read the card again, and send what is still wanted under a new key.";

/// The fix of `key_reused`.
const KEY_REUSED: &str = "Send this command under a key that no other command was given.";

/// The fix of `newer_card`.
const NEWER_CARD: &str = "Read and act on the card with a newer program.";

/// The fix of `not_citable`.
const NOT_CITABLE: &str = "Send the move again without a citation, under a new key.";

/// Returns what to do about a refusal of `code` that `endpoint` answers: each code's own fix, true for every caller that can meet it over this door, where each caller is a laptop's session. A code that this program does not know is a newer program's, and is reported.
#[must_use]
pub const fn fix(code: &Open<Code>, endpoint: Endpoint) -> &'static str {
    let code = match code {
        Open::Known(code) => code,
        Open::Unknown(_) => return REPORT,
    };
    match *code {
        Code::NoCard => by_endpoint(
            endpoint,
            "Name a card that the board holds, by its id or its key, and send the command again under a new key: `POST /v1/cards` makes a card.",
            "Name a card that the board holds, by its id or its key: `POST /v1/cards` makes one.",
        ),
        Code::NoComment => NO_COMMENT,
        Code::NoAsk => NO_ASK,
        Code::NoLink => NO_LINK,
        Code::NoCheck => NO_CHECK,
        Code::NoTag => NO_TAG,
        Code::TagConflict => TAG_CONFLICT,
        Code::AlreadySettled => ALREADY_SETTLED,
        Code::Duplicate => DUPLICATE,
        Code::OverCap => OVER_CAP,
        Code::Taken => TAKEN,
        Code::NoBrief => NO_BRIEF,
        Code::PersonSignoff => PERSON_SIGNOFF,
        Code::ReopenWindow => REOPEN_WINDOW,
        Code::PersonColumn | Code::PersonOnly => A_PERSON,
        Code::PlatformColumn => PLATFORM_COLUMN,
        Code::BeforeAcceptance => BEFORE_ACCEPTANCE,
        Code::NoSuchMove => NO_SUCH_MOVE,
        Code::Stale => STALE,
        Code::KeyReused => KEY_REUSED,
        Code::NewerCard => NEWER_CARD,
        Code::NotSignedIn => NOT_SIGNED_IN,
        Code::TokenEnded => TOKEN_ENDED,
        Code::NotYours => NOT_YOURS,
        Code::NeverWaivable => NEVER_WAIVABLE,
        Code::NotAnEngineer => NOT_AN_ENGINEER,
        Code::NotTheReporter => NOT_THE_REPORTER,
        Code::NotCitable => NOT_CITABLE,
        Code::NotOnCard => NOT_ON_CARD,
        Code::NotAPerson => NOT_A_PERSON,
        Code::BeforeBrief => BEFORE_BRIEF,
        Code::EmptyWords => EMPTY_WORDS,
        Code::BadRef => by_endpoint(
            endpoint,
            "Name, under a new key, each thing of the sort that the refusal asks for: a board that the policy states, a card by its id or its key, an option that the ask offers. No endpoint stores a file's bytes yet, so `attach` is not sent here.",
            "Read the card by its id or by its key, as its card view gives both.",
        ),
        Code::BadRequest => by_endpoint(
            endpoint,
            "Send the command again as the refusal's sentence says, under a new key.",
            "Read a card by `GET /v1/cards/{card}`, with its id or its key.",
        ),
        Code::BadKey => BAD_KEY,
        Code::Busy | Code::Away => by_endpoint(
            endpoint,
            "Send the same request again, under the same key, once the store answers.",
            "Send the same request again once the store answers.",
        ),
        Code::Bug => REPORT,
        Code::Held
        | Code::NotLive
        | Code::PersonAcceptance
        | Code::TooLong
        | Code::AddressTaken
        | Code::NotACase
        | Code::UnknownRule
        | Code::BadPolicy
        | Code::Usage => NO_ENDPOINT,
    }
}

/// Returns `sent`, the fix where `endpoint` takes a command and its key, or `read`, where it reads a card.
const fn by_endpoint(endpoint: Endpoint, sent: &'static str, read: &'static str) -> &'static str {
    match endpoint {
        Endpoint::Create | Endpoint::Command => sent,
        Endpoint::Read => read,
    }
}
