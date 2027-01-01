// SPDX-License-Identifier: Apache-2.0
//! GitHub's answer that holds no pull, read into the failure (of the forge) that says why.
//!
//! GitHub states its limits in its documentation of the REST API's rate limits: where it answers 403 or 429 with `retry-after`, it takes questions again that many seconds after the answer; else, where `x-ratelimit-remaining` is `0`, at the second since the Unix epoch that `x-ratelimit-reset` names; else, a minute after the answer at the least.
//!
//! A 429 is always a limit. A 403 is one only where a header above says so, or where its message says so: this is the one place where the adapter reads what GitHub wrote for a person. It reads the `message` of the answer's JSON, and takes the 403 for a limit where that message holds the words `rate limit`, as GitHub writes both its primary limit's (`API rate limit exceeded for …`) and its secondary one's (`You have exceeded a secondary rate limit …`). Any other 403 is GitHub forbidding the account the pull, which is missing.
//!
//! A limit is known here, where the status is read, and kept apart from every other failure as an [`Unanswered::Limit`], since it ends the asking of its call, whether or not it says until when. One that says no time, as a 429 with no `date`, is unreachable, since GitHub may answer later and the adapter keeps no clock to count from.
//!
//! An answer that holds no token, or that did not end one, is read by the same statuses and headers.

use http::header::{DATE, HeaderMap, RETRY_AFTER};
use http::{HeaderName, StatusCode};
use jiff::Timestamp;
use outward::Answer;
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

/// Why GitHub gave no pull, as the adapter reads it from GitHub's answer: a limit, until a time or none, or any other failure. It is the adapter's own, and never published: the call answers [`Unanswered::failure`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unanswered {
    /// GitHub is limiting the account, until the time that it said, or none where it said no time.
    Limit(Option<Time>),
    /// Any other failure (of the forge).
    Failed(ForgeFailure),
}

impl Unanswered {
    /// Returns the failure (of the forge) that the call answers: a limit until its time, or unreachable where it said none.
    pub(crate) fn failure(&self) -> ForgeFailure {
        match self {
            Self::Limit(Some(until)) => ForgeFailure::Limited { until: *until },
            Self::Limit(None) => ForgeFailure::Unreachable,
            Self::Failed(failure) => failure.clone(),
        }
    }
}

/// Returns `answer` where its status is a success, and else why GitHub gave nothing of what it was asked.
///
/// An answer that did not come whole in time is one of a forge that did not answer; and one that is too long is read by its status, as GitHub may say with a long page that it cannot answer, and else is one that the adapter cannot read.
pub(crate) fn succeeded(answer: Result<Answer, outward::Unanswered>) -> Result<Answer, Unanswered> {
    match answer {
        Ok(answer) if answer.status.is_success() => Ok(answer),
        Ok(answer) => Err(failure(answer.status, &answer.headers, &answer.body)),
        Err(outward::Unanswered::TooLong { status, headers }) if !status.is_success() => {
            Err(failure(status, &headers, &[]))
        }
        Err(outward::Unanswered::TooLong {
            status: _,
            headers: _,
        }) => Err(Unanswered::Failed(ForgeFailure::Unreadable)),
        Err(
            outward::Unanswered::Address
            | outward::Unanswered::Late
            | outward::Unanswered::Unconnected
            | outward::Unanswered::Unreachable
            | outward::Unanswered::Unbelieved,
        ) => Err(Unanswered::Failed(ForgeFailure::Unreachable)),
    }
}

/// Returns the limit that GitHub's GraphQL API says in an answer of `headers` whose errors say `messages`, since it says one with a success and by no status of its own: where a header says it, or a message; none where neither does.
pub(crate) fn limit_said<'a>(
    headers: &HeaderMap,
    mut messages: impl Iterator<Item = &'a str>,
) -> Option<Unanswered> {
    match limited(headers) {
        Some(until) => Some(Unanswered::Limit(Some(until))),
        None => messages
            .any(says_a_limit)
            .then(|| Unanswered::Limit(a_minute_after(headers))),
    }
}

/// Returns why GitHub, which answered `status` with `headers` and `body`, did not give what it was asked.
fn failure(status: StatusCode, headers: &HeaderMap, body: &[u8]) -> Unanswered {
    match status {
        StatusCode::UNAUTHORIZED => Unanswered::Failed(ForgeFailure::Refused),
        StatusCode::FORBIDDEN if names_a_limit(body) => {
            Unanswered::Limit(limited(headers).or_else(|| a_minute_after(headers)))
        }
        StatusCode::FORBIDDEN => limited(headers)
            .map_or(Unanswered::Failed(ForgeFailure::Missing), |until| {
                Unanswered::Limit(Some(until))
            }),
        StatusCode::TOO_MANY_REQUESTS => {
            Unanswered::Limit(limited(headers).or_else(|| a_minute_after(headers)))
        }
        StatusCode::NOT_FOUND | StatusCode::GONE => Unanswered::Failed(ForgeFailure::Missing),
        StatusCode::REQUEST_TIMEOUT => Unanswered::Failed(ForgeFailure::Unreachable),
        other if other.is_server_error() => Unanswered::Failed(ForgeFailure::Unreachable),
        _ => Unanswered::Failed(ForgeFailure::Unreadable),
    }
}

/// Returns until when `headers` say that GitHub limits the account, where they say: `retry-after` after the answer's time, else the reset where no question remains.
fn limited(headers: &HeaderMap) -> Option<Time> {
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
    after.or_else(reset)
}

/// Returns whether `body`'s message names a rate limit.
fn names_a_limit(body: &[u8]) -> bool {
    serde_json::from_slice::<Said>(body).is_ok_and(|said| says_a_limit(&said.message))
}

/// Returns whether `message`, which GitHub wrote for a person, names a rate limit.
fn says_a_limit(message: &str) -> bool {
    message.contains("rate limit")
}

/// Returns the end of a limit that says no time of its own: a minute after the answer, or none where the answer says no time either.
fn a_minute_after(headers: &HeaderMap) -> Option<Time> {
    answered(headers).map(|at| at.plus_seconds(WAIT_AFTER_A_LIMIT_SECONDS))
}

/// Returns when GitHub answered, as its `date` header says.
fn answered(headers: &HeaderMap) -> Option<Time> {
    let date = headers.get(DATE)?.to_str().ok()?;
    let at = jiff::fmt::rfc2822::parse(date).ok()?;
    Some(Time::from(at.timestamp()))
}
