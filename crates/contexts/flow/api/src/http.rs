// SPDX-License-Identifier: Apache-2.0
//! How a call of a pool, or the making of one, is read from its request, and answered: the envelope that every command answers, with 200 for a result, or the HTTP status of the refusal's class.

use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::MethodFilter;
use flow_application::{Failure, NoBearer};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wire::endpoints::{LIMIT, LONGEST_RUNNER, Method};
use wire::flow::RunnerId;
use wire::{Code, Envelope, Refusal};

/// What to do about a token of another organisation than the address's, whichever of flow's endpoints it is shown to: word for word what the endpoints of every context say.
pub(crate) const ELSEWHERE: &str =
    "Name the organisation that the token is of, which the token's own text names after its type.";

/// The refusal of a call, or of a pool's making, with what to do about it.
#[derive(Debug)]
pub(crate) struct Stop {
    /// The refusal.
    refusal: Box<Refusal>,
    /// What to do about it, which never says its sentence again.
    fix: String,
}

impl Stop {
    /// Returns the refusal of `code` that `message` words, with its `fix`.
    pub(crate) fn new(code: Code, message: &str, fix: &str) -> Self {
        Self::of(Refusal::new(code, message), fix)
    }

    /// Returns `refusal`, which another judged, with its `fix`.
    pub(crate) fn of(refusal: Refusal, fix: &str) -> Self {
        Self {
            refusal: Box::new(refusal),
            fix: fix.to_owned(),
        }
    }
}

/// Returns what the router matches a request's method by, for a `method` of the published language.
pub(crate) const fn filter(method: Method) -> MethodFilter {
    match method {
        Method::Get => MethodFilter::GET,
        Method::Post => MethodFilter::POST,
        Method::Put => MethodFilter::PUT,
    }
}

/// Returns the text of the token that `headers` show, as `Authorization: Bearer <token>`; none where they show none, or one not written so.
pub(crate) fn shown(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// The refusal of a call whose request signs no pool in, for the reason `none`, in access's words, with a fix for whoever runs the pool's runner (of a pool).
pub(crate) fn unproven(none: NoBearer) -> Stop {
    let fix = match none {
        NoBearer::Unknown => {
            "Make the call with the token of the pool that the address names, as `Authorization: Bearer fo_pool_…`."
        }
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended => "Give the runner a new token of its pool's, and make the call with it.",
    };
    Stop::of(none.refusal(), fix)
}

/// Holds `runner`, the id that a call's runner (of a pool) gives itself, to [`LONGEST_RUNNER`] characters.
///
/// # Errors
///
/// `bad_request` where it is longer, with a fix that says the most.
pub(crate) fn bounded(runner: &RunnerId) -> Result<(), Stop> {
    if runner.as_str().chars().count() <= LONGEST_RUNNER {
        return Ok(());
    }
    Err(Stop::new(
        Code::BadRequest,
        &format!(
            "The body's `runner` is longer than {LONGEST_RUNNER} characters, the most that a runner's id holds."
        ),
        &format!(
            "Give the runner an id of {LONGEST_RUNNER} characters at most, and make the call with it."
        ),
    ))
}

/// Returns `body`, read whole where it holds [`LIMIT`] bytes at most: more than a `claim` that names two thousand attempts. A body past it is refused at its first byte past it.
///
/// # Errors
///
/// `bad_request` where the body is past the limit, or did not arrive whole, with a fix that says the limit.
pub(crate) async fn body(body: Body) -> Result<Bytes, Stop> {
    to_bytes(body, LIMIT).await.map_err(|_| {
        Stop::new(
            Code::BadRequest,
            &format!("The body was not read whole: it holds more than {LIMIT} bytes, the most that this endpoint reads, or did not arrive whole."),
            &format!("Send a body of {LIMIT} bytes at most, whole."),
        )
    })
}

/// Reads `body` as what the call `name` takes.
///
/// # Errors
///
/// `bad_request` where the body is no JSON, or is not what the call takes; `holds_nul` where a text of it holds a NUL character, in a field that the call does not read among them.
pub(crate) fn read<T: DeserializeOwned>(name: &str, body: &[u8]) -> Result<T, Stop> {
    let fields = "Send the call's fields as JSON, as the contract of a pool's calls states them.";
    serde_json::from_value(json(name, body, fields)?).map_err(|why| {
        let message = format!("The body is not what a `{name}` takes: {why}.");
        Stop::new(Code::BadRequest, &message, fields)
    })
}

/// Reads `body`, that of the request `name`, as JSON, whatever it says.
///
/// # Errors
///
/// `bad_request` where the body is no JSON, with `fields`, the fix that says what to send; `holds_nul` where a text of it holds a NUL character.
pub(crate) fn json(name: &str, body: &[u8], fields: &str) -> Result<Value, Stop> {
    let value: Value = serde_json::from_slice(body).map_err(|why| {
        let message = format!("The body of the `{name}` is no JSON: {why}.");
        Stop::new(Code::BadRequest, &message, fields)
    })?;
    if holds_nul(&value) {
        return Err(Stop::new(
            Code::HoldsNul,
            "A text of the body holds a NUL character, which the store keeps in no text.",
            "Make the call with no NUL character in any text of its body.",
        ));
    }
    Ok(value)
}

/// Returns whether a text of `value`, or the name of one of its fields, holds a NUL character.
fn holds_nul(value: &Value) -> bool {
    match value {
        Value::String(text) => text.contains('\0'),
        Value::Array(values) => values.iter().any(holds_nul),
        Value::Object(fields) => fields
            .iter()
            .any(|(name, value)| name.contains('\0') || holds_nul(value)),
        Value::Null | Value::Bool(_) | Value::Number(_) => false,
    }
}

/// Returns the answer to the call `name` that `said` gives: 200 and the envelope, for an answer.
///
/// # Errors
///
/// `no_pool` where it says that there is no such pool, and what [`failed`] refuses for a failure.
pub(crate) fn said<A: Serialize>(
    name: &str,
    said: Result<Option<A>, Failure>,
) -> Result<Response, Stop> {
    match said {
        Ok(Some(answer)) => Ok(written(
            StatusCode::OK,
            &Envelope::answered(name, answer, Vec::new()),
        )),
        Ok(None) => Err(no_pool()),
        Err(failure) => Err(failed(&failure)),
    }
}

/// The refusal of a call that failed as `failure`: `busy` for one that may pass, and `bug` for any other, by its code alone.
pub(crate) fn failed(failure: &Failure) -> Stop {
    if failure.may_pass() {
        return Stop::new(
            Code::Busy,
            "The store did not answer in time, or the connection to it went, so the call may have been kept, or not.",
            "Make the same call again once the store answers: nothing is kept of it twice.",
        );
    }
    bug(&format!(
        "The call was not answered: it failed as `{}`.",
        failure.code()
    ))
}

/// Returns the answer to the call `name`, which `stop` refused: the status of its class, and the envelope with its fix.
pub(crate) fn refused(name: &str, stop: &Stop) -> Response {
    let status =
        StatusCode::from_u16(stop.refusal.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let refusal = Refusal::clone(&stop.refusal);
    written(
        status,
        &Envelope::<()>::refused(name, refusal, &stop.fix, Vec::new()),
    )
}

/// Returns `envelope` as JSON, with `status`.
pub(crate) fn written<R: Serialize>(status: StatusCode, envelope: &Envelope<R>) -> Response {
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
        HeaderValue::from_static("application/json"),
    );
    response
}

/// The refusal of a call whose address names no pool of its organisation's, or none that its token is of. It is the same whether the organisation has the pool, another has it, none has it, or the path's text is no id.
pub(crate) fn no_pool() -> Stop {
    Stop::new(
        Code::NoPool,
        "The address names no pool that its organisation has.",
        "Call with the id of the pool whose token the call shows.",
    )
}

/// The refusal of a call that the program did not answer by a fault of its own, which `message` words.
pub(crate) fn bug(message: &str) -> Stop {
    Stop::new(
        Code::Bug,
        message,
        "Report the refusal, with the call that met it.",
    )
}
