// SPDX-License-Identifier: Apache-2.0
//! What a test holds the fix of a refusal to, whichever context's endpoint answers it: that it is true at both doors of the program, the command line's and HTTP's. It is asked of the answer, whose fix is the one that its [`Stop`](crate::Stop) held, so that a fix which an endpoint gives for itself is held as one that a code gives is.

use serde_json::Value;

/// What a fix names HTTP's door alone by: a header, a method or a path.
const OF_HTTP: [&str; 9] = [
    "Idempotency-Key",
    "Authorization",
    "Bearer",
    "header",
    "GET ",
    "POST ",
    "PUT ",
    "DELETE ",
    "/v1/",
];

/// Returns what the fix of `answer` names that HTTP alone has, a header, a method or a path; none where it names none, and so is true at both doors, and where `answer` holds no fix, as a result does.
///
/// The fix of a `bad_request` may name them: that refusal is of the form of a request, which a command line is refused for before any request leaves it, so that HTTP is the one door at which it is met.
#[must_use]
pub fn of_http_alone(answer: &Value) -> Option<&'static str> {
    let code = answer.pointer("/error/code")?;
    if code == "bad_request" {
        return None;
    }
    let fix = answer.get("fix")?.as_str()?;
    OF_HTTP.into_iter().find(|named| fix.contains(named))
}
