// SPDX-License-Identifier: Apache-2.0
//! What is flow's own of a call of a pool, of the making of one, or of what a turn host tells, as a request over HTTP brings it: the fix for a request that signs no pool in, what a body holds, and what a use case's answer, or its failure, says to whoever called. What every endpoint reads and answers alike is `firstorder_http`'s.

use axum::http::{Method, Uri};
use axum::response::Response;
use firstorder_http::{
    Asked, ELSEWHERE, Failed, Stop, Why, addresses, answered, misshapen, not_looked_up,
};
use flow_application::{Failure, NoBearer};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wire::endpoints::{LONGEST_RUNNER, declared};
use wire::flow::RunnerId;
use wire::object::PoolSpec;
use wire::{Code, Refusal};

/// Answers a request of `method` to `uri`, whose path one of the endpoints of a pool holds, and whose `{org}` or `{pool}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
pub(crate) fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}` or a `{pool}`",
        &format!(
            "Name the organisation and the pool each by its id, as {} take them.",
            addresses(declared().filter(|row| row.collection == PoolSpec::COLLECTION))
        ),
    )
}

/// The refusal of a call whose request signs no pool in, for the reason `none`, in access's words, with a fix for whoever runs the pool's runner (of a pool).
pub(crate) fn unproven(none: NoBearer) -> Stop {
    let fix = match none {
        NoBearer::Unknown => {
            "Make the call with what proves the pool that the address names: its token, whose text begins with `fo_pool_`; or, where the pool is kept with an issuer and a subject, a token that the issuer signs for that subject and for the audience `firstorder:<organisation>/pool/<pool>`."
        }
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended(_) => {
            "Ask whoever runs the server for a new token of the pool's, since no request gives one yet, and make the call with it."
        }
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

/// Reads `body` as what the call of a pool that was `asked` takes, as [`read_by`] does, with a fix that names the contract of a pool's calls.
///
/// # Errors
///
/// What [`read_by`] refuses.
pub(crate) fn read<T: DeserializeOwned>(asked: &Asked, body: &[u8]) -> Result<T, Stop> {
    let fields = "Send the call's fields as JSON, as the contract of a pool's calls states them.";
    read_by(asked, body, fields)
}

/// Reads `body` as what the call or the request that was `asked` takes.
///
/// # Errors
///
/// `bad_request` where the body is no JSON, or is not what that takes, with `fields`, the fix that says what to send; `holds_nul` where a text of it holds a NUL character, in a field that is not read among them.
pub(crate) fn read_by<T: DeserializeOwned>(
    asked: &Asked,
    body: &[u8],
    fields: &str,
) -> Result<T, Stop> {
    serde_json::from_value(json(asked, body, fields)?)
        .map_err(|why| misshapen(asked, &why.to_string(), fields))
}

/// Reads `body`, that of the request for what was `asked`, as JSON, whatever it says.
///
/// # Errors
///
/// `bad_request` where the body is no JSON, with `fields`, the fix that says what to send; `holds_nul` where a text of it holds a NUL character.
pub(crate) fn json(asked: &Asked, body: &[u8], fields: &str) -> Result<Value, Stop> {
    let value: Value = firstorder_http::json(asked, body, Why::Told, fields)?;
    if holds_nul(&value) {
        return Err(Stop::new(
            Code::HoldsNul,
            "A text of the body holds a NUL character, which the store keeps in no text.",
            "Send the request with no NUL character in any text of its body.",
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

/// Returns the answer to what was `asked` that `said` gives: 200 and the envelope, for an answer.
///
/// # Errors
///
/// `no_pool` where it says that there is no such pool, what [`failed`] refuses for a failure, and `bug` for an answer that does not write as JSON.
pub(crate) fn said<A: Serialize>(
    asked: &Asked,
    said: Result<Option<A>, Failure>,
) -> Result<Response, Stop> {
    match said {
        Ok(Some(answer)) => answered(asked, answer),
        Ok(None) => Err(no_pool()),
        Err(failure) => Err(failed(&failure)),
    }
}

/// The refusal of a request that failed as `failure`, as [`firstorder_http::failed`] gives it: `busy` for one that may pass.
pub(crate) fn failing(failure: &Failure, busy: Stop) -> Stop {
    let failure = Failed {
        code: failure.code(),
        may_pass: failure.may_pass(),
    };
    firstorder_http::failed(failure, busy)
}

/// The refusal of a call, or of what a turn host tells, that failed as `failure`, and that may have been kept.
pub(crate) fn failed(failure: &Failure) -> Stop {
    let busy = Stop::new(
        Code::Busy,
        "The store did not answer in time, or the connection to it went, so the call may have been kept, or not.",
        "Make the same call again once the store answers: nothing is kept of it twice.",
    );
    failing(failure, busy)
}

/// What a store that did not answer had to say of a token.
pub(crate) const WHOSE_TOKEN: &str = "whose the request's token is";

/// The refusal of a request that failed as `failure` before anything that it asks was done: [`not_looked_up`] of `unsaid`, what the store did not say, for a failure that may pass.
pub(crate) fn unlooked(failure: &Failure, unsaid: &str) -> Stop {
    failing(failure, not_looked_up(unsaid))
}

/// The refusal of a call of a pool whose issuer is away, for the reason `no_issuer`, so that nothing says yet whose the call is. It may be made again, and ends nothing.
pub(crate) fn away() -> Stop {
    let refusal = Refusal::new(
        Code::Away,
        "The issuer that vouches for the pool's runner cannot be asked now, so nothing that the request asks was done.",
    );
    Stop::of(
        refusal.with_reason("no_issuer"),
        "Make the same call again later; while it stays so, whoever runs the program finds in its log which case it is.",
    )
}

/// The refusal of a call whose address names no pool of its organisation's, or none that its token is of. It is the same whether the organisation has the pool, another has it, none has it, or the text is no id.
pub(crate) fn no_pool() -> Stop {
    Stop::new(
        Code::NoPool,
        "The address names no pool that its organisation has.",
        "Call with the id of the pool whose token the call shows.",
    )
}
