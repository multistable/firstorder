// SPDX-License-Identifier: Apache-2.0
//! GitHub's answer that holds no pull, read into the failure (of the forge) that says why.
//!
//! GitHub states its limits in its documentation of the REST API's rate limits: where it answers 403 or 429 with `retry-after`, it takes questions again that many seconds after the answer; else, where `x-ratelimit-remaining` is `0`, at the second since the Unix epoch that `x-ratelimit-reset` names; else, a minute after the answer at the least.
//!
//! A 429 is always a limit. A 403 is one only where a header above says so, or where its message says so: this is the one place where the adapter reads what GitHub wrote for a person. It reads the `message` of the answer's JSON, and takes the 403 for a limit where that message holds the words `rate limit`, as GitHub writes both its primary limit's (`API rate limit exceeded for …`) and its secondary one's (`You have exceeded a secondary rate limit …`). Any other 403 is GitHub forbidding the account the pull, which is missing.

use http::header::{DATE, HeaderMap, RETRY_AFTER};
use http::{HeaderName, StatusCode};
use jiff::Timestamp;
use serde::Deserialize;
use wire::Time;
use wire::landing::ForgeFailure;

/// How many questions GitHub still takes before its limit's reset.
pub(crate) const REMAINING: HeaderName = HeaderName::from_static("x-ratelimit-remaining");

/// When GitHub's limit resets, in seconds since the Unix epoch.
pub(crate) const RESET: HeaderName = HeaderName::from_static("x-ratelimit-reset");

/// The seconds that GitHub asks a program to wait at the least after a limit that says no time.
const WAIT_AFTER_A_LIMIT_SECONDS: u32 = 60;

/// The JSON of an answer that holds no pull, of which only its message is read.
#[derive(Deserialize)]
struct Said {
    /// What GitHub wrote for a person.
    message: String,
}

/// Returns why GitHub, which answered `status` with `headers` and `body`, did not give the pull.
pub(crate) fn failure(status: StatusCode, headers: &HeaderMap, body: &[u8]) -> ForgeFailure {
    match status {
        StatusCode::UNAUTHORIZED => ForgeFailure::Refused,
        StatusCode::FORBIDDEN if names_a_limit(body) => {
            limited(headers).unwrap_or_else(|| a_minute_after(headers))
        }
        StatusCode::FORBIDDEN => limited(headers).unwrap_or(ForgeFailure::Missing),
        StatusCode::TOO_MANY_REQUESTS => {
            limited(headers).unwrap_or_else(|| a_minute_after(headers))
        }
        StatusCode::NOT_FOUND | StatusCode::GONE => ForgeFailure::Missing,
        StatusCode::REQUEST_TIMEOUT => ForgeFailure::Unreachable,
        other if other.is_server_error() => ForgeFailure::Unreachable,
        _ => ForgeFailure::Unreadable,
    }
}

/// Returns the limit that `headers` state, where they state one: `retry-after` after the answer's time, else the reset where no question remains.
fn limited(headers: &HeaderMap) -> Option<ForgeFailure> {
    let text = |name: &HeaderName| headers.get(name).and_then(|value| value.to_str().ok());
    let after = text(&RETRY_AFTER)
        .and_then(|seconds| seconds.trim().parse::<u32>().ok())
        .and_then(|seconds| answered(headers).map(|at| at.plus_seconds(seconds)));
    let reset = || {
        (text(&REMAINING).map(str::trim) == Some("0"))
            .then(|| text(&RESET))
            .flatten()
            .and_then(|second| second.trim().parse::<i64>().ok())
            .and_then(|second| Timestamp::from_second(second).ok())
            .map(Time::from)
    };
    after
        .or_else(reset)
        .map(|until| ForgeFailure::Limited { until })
}

/// Returns whether `body`'s message names a rate limit.
fn names_a_limit(body: &[u8]) -> bool {
    serde_json::from_slice::<Said>(body).is_ok_and(|said| said.message.contains("rate limit"))
}

/// Returns a limit that says no time of its own: until a minute after the answer, or unreachable where the answer says no time either, since it may answer later.
fn a_minute_after(headers: &HeaderMap) -> ForgeFailure {
    answered(headers).map_or(ForgeFailure::Unreachable, |at| ForgeFailure::Limited {
        until: at.plus_seconds(WAIT_AFTER_A_LIMIT_SECONDS),
    })
}

/// Returns when GitHub answered, as its `date` header says.
fn answered(headers: &HeaderMap) -> Option<Time> {
    let date = headers.get(DATE)?.to_str().ok()?;
    let at = jiff::fmt::rfc2822::parse(date).ok()?;
    Some(Time::from(at.timestamp()))
}
