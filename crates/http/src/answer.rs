// SPDX-License-Identifier: Apache-2.0
//! What every endpoint answers alike: the envelope that every command answers, with 200 for a result, or the HTTP status of its refusal's class; or lines, for a page of the feed. The refusals here are those that no context words for itself. A request that the program failed is one log line too, which is written here and nowhere before.

use std::borrow::Cow;

use axum::body::Body;
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;
use percent_encoding::percent_decode_str;
use serde::Serialize;
use tokio::task::JoinError;
use wire::access::OrganisationId;
use wire::endpoints::{Address, Credential, Endpoint, LINES};
use wire::{Code, Envelope, Open, Refusal};

/// The media type of an answer that is one object of JSON.
const JSON: &str = "application/json";

/// What the text of each token of ours opens with, whatever its type, an attempt's among them.
const OPENING: &str = "fo_";

/// What to do about a refusal that is a fault of the program's own, or that the program does not know.
pub const REPORT: &str = "Report the refusal, with the request that met it.";

/// What to do about a token of another organisation than the one that the address names, whichever endpoint it is shown to.
pub const ELSEWHERE: &str =
    "Name the organisation that the token is of, which the token's own text names after its type.";

/// What to do about a request that shows no token that signs anybody in, at an endpoint that takes a laptop's token and an automation's.
pub const NOT_SIGNED_IN: &str = "Call with a live token of a type that this endpoint takes, a laptop's or an automation's: on this machine's own server, for the organisation `local`, the laptop's that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; an automation's is given once, as the automation is made, and one whose token has ended is made anew, under another id, by whoever runs the program on its database; any other is a person's to give: ask whoever runs the server for a token.";

/// What to do about a token that has ended, at such an endpoint.
pub const TOKEN_ENDED: &str = "Call with a token of ours that has not ended: on this machine's own server, for the organisation `local`, the one that `up`, run again, writes in place of its own that ended; the first token that an organisation was made with is its first admin's, and no command writes another in its place yet; an automation's is given once, as the automation is made, and one whose token has ended is made anew, under another id, by whoever runs the program on its database; any other is a person's to give: ask whoever runs the server for a token.";

/// What to do about a request that did nothing, since a store was busy.
pub const AGAIN: &str = "Make the same request again once the store answers.";

/// What to do about a command that holds a text that no card keeps, each of which the refusal names.
pub const EMPTY_WORDS: &str =
    "Give the words that the refusal names, and send the command again under a new key.";

/// What to do about a command whose body or whose card's state its refusal says is not what the command takes.
pub const BAD_REQUEST: &str =
    "Send the command again as the refusal's sentence says, under a new key.";

/// What to do about a browser that is signed in as nobody.
const SIGN_IN_AGAIN: &str =
    "Sign in again, at the program's own page of signing in, with the organisation.";

/// What to do about a browser that is signed in to another organisation than the one that the address names.
const SIGNED_IN_ELSEWHERE: &str = "Name the organisation that the browser is signed in to, which is one at a time, or sign in to the other, at the program's own page of signing in.";

/// What a request asks, as its answer names it, and as the log line says it where the program failed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The command, as the answer's envelope names it.
    command: String,
    /// The endpoint, by where it is mounted.
    at: Address,
    /// Each credential that opens the endpoint, as its row of the table says; none where the address is no endpoint of the table.
    opened_by: &'static [Credential],
    /// The organisation that the request's path names, by its id once its percent-encoding is read, as the endpoint is given it; none where that text is no organisation's id.
    organisation: Option<OrganisationId>,
}

impl Asked {
    /// Returns what a request to `uri` asks of the endpoint that is mounted at `at`, which answers it as `command`.
    #[must_use]
    pub fn new(command: &str, at: Address, uri: &Uri) -> Self {
        Self {
            command: command.to_owned(),
            at,
            opened_by: at.row().map_or(&[], |row| row.opened_by),
            organisation: part(at, "{org}", uri).and_then(|text| text.parse().ok()),
        }
    }

    /// Returns the command, as the answer's envelope names it.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Returns where the endpoint is mounted.
    #[must_use]
    pub const fn at(&self) -> Address {
        self.at
    }

    /// Returns each credential that opens the endpoint, as its row of the table says, to which whoever reads a token that the program keeps holds its type.
    #[must_use]
    pub const fn opened_by(&self) -> &'static [Credential] {
        self.opened_by
    }
}

/// Returns the text that the path of `uri` holds where that of `at` holds `name`, a part in braces, once its percent-encoding is read; none where `at` has no such part, or where that text is no text of UTF-8.
pub(crate) fn part<'a>(at: Address, name: &str, uri: &'a Uri) -> Option<Cow<'a, str>> {
    let mut parts = at.path.split('/').zip(uri.path().split('/'));
    let (_, sent) = parts.find(|(part, _)| *part == name)?;
    percent_decode_str(sent).decode_utf8().ok()
}

/// Why a request is refused, with what to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// The refusal.
    refusal: Box<Refusal>,
    /// What to do about it, which never says its sentence again.
    fix: String,
}

impl Stop {
    /// Returns the refusal of `code` that `message` words, with its `fix`.
    #[must_use]
    pub fn new(code: Code, message: &str, fix: &str) -> Self {
        Self::of(Refusal::new(code, message), fix)
    }

    /// Returns `refusal`, which another judged, with its `fix`.
    #[must_use]
    pub fn of(refusal: Refusal, fix: &str) -> Self {
        Self {
            refusal: Box::new(refusal),
            fix: fix.to_owned(),
        }
    }
}

/// Returns the refusal of a request that the program failed, as `code` says: the failure's own code, a word of the program's, which is all that whoever called is told of it. A failure's sentence is never given here, since a store's may hold what a person wrote.
#[must_use]
pub fn bug(code: &str) -> Stop {
    let message = format!("The request was not answered: it failed as `{code}`.");
    broken(code, &message)
}

/// A failure that kept a request from its answer, as the context whose failure it is tells it: by these two and by no word more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed<'a> {
    /// The failure's own code, a word of the program's.
    pub code: &'a str,
    /// Whether the same request, sent again, may meet it no more.
    pub may_pass: bool,
}

/// Returns the refusal of a request that failed as `failure`: `busy`, in the words of whoever asks, which say what may have been done of the request and what to do about it, where the failure may pass; and [`bug`], by the failure's code alone, where it may not, since a request that is sent again then fails again. It is for an `api` that is handed its failure as one. Access, which sorts its failures by more sides than these two, and the board, which words them in its use cases, give [`bug`] for what may not pass.
#[must_use]
pub fn failed(failure: Failed<'_>, busy: Stop) -> Stop {
    if failure.may_pass {
        busy
    } else {
        bug(failure.code)
    }
}

/// Returns `refusal`, which a use case gave, with what `fix` says to do about its code. A failure of a store's, which is a `bug` that names the failure's code as its reason, is answered as [`bug`] says, whatever its sentence; a `bug` that names none is answered in its own sentence, which is the context's, with the fix that `fix` gives `bug`.
#[must_use]
pub fn judged(refusal: Refusal, fix: impl FnOnce(&Open<Code>) -> &'static str) -> Stop {
    let code = refusal.code();
    if code == Code::Bug
        && let Some(failure) = refusal.reason()
    {
        return bug(failure);
    }
    Stop::of(refusal, fix(&code))
}

/// Returns the refusal of a request whose work, in a task of its own, did not end, as `error` says; none stands for a task that is gone. It is a `bug`, whose sentence says whether the work panicked or was cancelled, and never the panic's own words, which may hold a value from outside.
#[must_use]
pub(crate) fn unended(error: Option<&JoinError>) -> Stop {
    if error.is_some_and(JoinError::is_panic) {
        broken("panicked", "The request's work did not end: it panicked.")
    } else {
        broken(
            "cancelled",
            "The request's work did not end: it was cancelled.",
        )
    }
}

/// Returns the `bug` of the failure `code`, which `message` words.
fn broken(code: &str, message: &str) -> Stop {
    Stop::of(Refusal::new(Code::Bug, message).with_reason(code), REPORT)
}

/// Returns the refusal of a request whose credential could not be looked up, since the store did not answer in time, or the connection to it went: `busy`, and nothing of what the request asks was begun. `unsaid` is what the store did not say, as its sentence has it, as "whose the request's token is". It is for a context that has no words of its own there: one whose caller is told what to send again words its own.
#[must_use]
pub fn not_looked_up(unsaid: &str) -> Stop {
    let message = format!(
        "The store did not answer in time, or the connection to it went, before it said {unsaid}, so nothing that the request asks was done."
    );
    Stop::new(Code::Busy, &message, AGAIN)
}

/// Returns `refusal`, of a browser that is signed in as nobody at the address that it asks, in access's words, with what its person does, which is the same whichever endpoint it asks and is never what whoever calls with a token does.
pub(crate) fn signed_in_as_nobody(refusal: Refusal) -> Stop {
    let fix = if refusal.code() == Code::NoOrganisation {
        SIGNED_IN_ELSEWHERE
    } else {
        SIGN_IN_AGAIN
    };
    Stop::of(refusal, fix)
}

/// Returns the addresses of `rows`, rows of the table of the endpoints, as a sentence names them, each in its own marks, the last after an `and`. Rows that follow one another and share an address, as those of a card's commands do, have it named once. It is for the fix of a path that is no endpoint's, and of one that is no text, so that an address that the table gains is named there with no line changed.
#[must_use]
pub fn addresses<'a>(rows: impl IntoIterator<Item = &'a Endpoint>) -> String {
    let rows = rows.into_iter();
    let mut addresses: Vec<String> = rows.map(|row| format!("`{}`", row.address)).collect();
    addresses.dedup();
    let last = addresses.pop().unwrap_or_default();
    if addresses.is_empty() {
        return last;
    }
    format!("{} and {last}", addresses.join(", "))
}

/// Returns the answer to a request of `method` to `uri`, whose path an endpoint holds and has a part that is no text once its percent-encoding is read: `bad_request`, before anything else of the request is read. `parts` names the parts of such a path, and `fix` says how each is named and which endpoints take them, by [`addresses`], since both are the context's own. The word by which the answer names what was asked is the method and the path as they were sent, but for a part that is taken for a token's text, which `{token}` stands in the place of.
#[must_use]
pub fn unread(method: &Method, uri: &Uri, parts: &str, fix: &str) -> Response {
    let asked = named(method, uri);
    let message = format!(
        "No endpoint reads `{asked}`: {parts} of its path is no text of UTF-8 once its percent-encoding is read."
    );
    stopped(&asked, Stop::new(Code::BadRequest, &message, fix))
}

/// Returns the answer to a request of `method` to `uri`, a path or a method that no endpoint holds: `bad_request`, with `fix`, which says the endpoints that there are. It names what was asked as [`unread`] does.
#[must_use]
pub fn nowhere(method: &Method, uri: &Uri, fix: &str) -> Response {
    let asked = named(method, uri);
    let message = format!("No endpoint answers `{asked}`.");
    stopped(&asked, Stop::new(Code::BadRequest, &message, fix))
}

/// Returns the word by which an answer names a request of `method` to `uri` that no endpoint read: its method and its path, each part as it was sent, and never the query; but `{token}` in the place of each part that is taken for a token's text, since a token is put into a path by mistake, and an answer is kept where a token should not be. A part is taken for one where it opens as each token of ours does, as it was sent or once its percent-encoding is read, and a part whose encoding gives no text by what it was sent as.
fn named(method: &Method, uri: &Uri) -> String {
    let parts = uri.path().split('/').map(|sent| {
        let read = percent_decode_str(sent).decode_utf8();
        if read.as_deref().unwrap_or(sent).starts_with(OPENING) {
            "{token}"
        } else {
            sent
        }
    });
    let parts: Vec<&str> = parts.collect();
    format!("{method} {}", parts.join("/"))
}

/// Returns the answer of what was `asked`, which gives `result`: 200, and the envelope.
///
/// # Errors
///
/// `bug` where `result` does not write as JSON.
pub fn answered<R: Serialize>(asked: &Asked, result: R) -> Result<Response, Stop> {
    let envelope = Envelope::answered(&asked.command, result, Vec::new());
    let text = serde_json::to_vec(&envelope).map_err(|_| unwritten())?;
    Ok(response(StatusCode::OK, JSON, text))
}

/// Returns the answer that is `page`: 200, and each of its lines as one object of JSON, ended by a line feed.
///
/// # Errors
///
/// `bug` where a line does not write as JSON, and then none of the page is answered.
pub fn lines<L: Serialize>(page: &[L]) -> Result<Response, Stop> {
    let mut text = Vec::new();
    for line in page {
        serde_json::to_writer(&mut text, line).map_err(|_| unwritten())?;
        text.push(b'\n');
    }
    Ok(response(StatusCode::OK, LINES, text))
}

/// Returns the refusal of a request whose answer did not write as JSON.
fn unwritten() -> Stop {
    bug("unwritten")
}

/// Returns the answer of what was `asked`, which `stop` refused: the status of its class, and the envelope with its fix.
///
/// A `bug` is one log line too, at `error`, with the organisation, the endpoint and the failure's code, `bug` where the refusal names none: this is the edge at which the program handles a failure that a request met, and so the one that logs it. A refusal of any other code is the program's right answer to its caller, and is no line.
#[must_use]
pub fn refused(asked: &Asked, stop: Stop) -> Response {
    if stop.refusal.code() == Code::Bug {
        tracing::error!(
            event = "http.request",
            outcome = "failed",
            org = asked.organisation.as_ref().map(tracing::field::display),
            endpoint = %asked.at,
            code = stop.refusal.reason().unwrap_or("bug"),
        );
    }
    stopped(&asked.command, stop)
}

/// Returns the answer of `command`, which `stop` refused, as [`refused`] does, and writes no line.
fn stopped(command: &str, stop: Stop) -> Response {
    let status =
        StatusCode::from_u16(stop.refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let envelope = Envelope::<()>::refused(command, *stop.refusal, &stop.fix, Vec::new());
    // No envelope of a refusal fails to write, since all that it holds is text; its status says the refusal still.
    let text = serde_json::to_vec(&envelope).unwrap_or_default();
    response(status, JSON, text)
}

/// Returns `answer` as one that is never stored, by the browser that asked or by what stands between it and the program. It is what an endpoint answers a request that shows a cookie, so that nobody who opens the browser later, once its person is signed out, is shown what they read; and the answers by which a person signs in and out. A page and its files are none of these: they hold no fact of any organisation, and may be kept.
#[must_use]
pub fn unstored(mut answer: Response) -> Response {
    let headers = answer.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    answer
}

/// Returns the answer of `status` whose body is `text`, of the media type `media`.
fn response(status: StatusCode, media: &'static str, text: Vec<u8>) -> Response {
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(media));
    response
}

#[cfg(test)]
mod tests;
