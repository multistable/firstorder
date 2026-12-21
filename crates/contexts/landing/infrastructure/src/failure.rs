// SPDX-License-Identifier: Apache-2.0
//! GitHub's answer that holds no pull, read into the failure (of the forge) that says why.
//!
//! GitHub states its limits in its documentation of the REST API's rate limits: where it answers 403 or 429 with `retry-after`, it takes questions again that many seconds after the answer; else, where `x-ratelimit-remaining` is `0`, at the second since the Unix epoch that `x-ratelimit-reset` names; else, after a 429, a minute after the answer.

use http::header::{DATE, HeaderMap, RETRY_AFTER};
use http::{HeaderName, StatusCode};
use jiff::Timestamp;
use wire::Time;
use wire::landing::ForgeFailure;

/// How many questions GitHub still takes before its limit's reset.
pub(crate) const REMAINING: HeaderName = HeaderName::from_static("x-ratelimit-remaining");

/// When GitHub's limit resets, in seconds since the Unix epoch.
pub(crate) const RESET: HeaderName = HeaderName::from_static("x-ratelimit-reset");

/// The seconds that GitHub asks a program to wait after a 429 that says no time.
const WAIT_AFTER_A_LIMIT_SECONDS: u32 = 60;

/// Returns why GitHub, which answered `status` with `headers`, did not give the pull.
pub(crate) fn failure(status: StatusCode, headers: &HeaderMap) -> ForgeFailure {
    match status {
        StatusCode::UNAUTHORIZED => ForgeFailure::Refused,
        StatusCode::FORBIDDEN => limited(headers).unwrap_or(ForgeFailure::Missing),
        StatusCode::TOO_MANY_REQUESTS => limited(headers)
            .or_else(|| {
                answered(headers).map(|at| ForgeFailure::Limited {
                    until: at.plus_seconds(WAIT_AFTER_A_LIMIT_SECONDS),
                })
            })
            .unwrap_or(ForgeFailure::Unreachable),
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

/// Returns when GitHub answered, as its `date` header says.
fn answered(headers: &HeaderMap) -> Option<Time> {
    let date = headers.get(DATE)?.to_str().ok()?;
    let at = jiff::fmt::rfc2822::parse(date).ok()?;
    Some(Time::from(at.timestamp()))
}
