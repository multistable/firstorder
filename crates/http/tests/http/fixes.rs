// SPDX-License-Identifier: Apache-2.0
//! What the fix of a refusal may name, since a caller meets the same refusal at the command line and over HTTP.

use firstorder_http::testing::of_http_alone;
use firstorder_http::{A_PERSONS_PAUSE, ELSEWHERE, REPORT};
use serde_json::{Value, json};

/// Returns the answer that is refused by `code`, with `fix`, as its caller reads it.
fn refused(code: &str, fix: &str) -> Value {
    let error = json!({ "code": code, "message": "It was not done." });
    json!({ "ok": false, "command": "edit", "error": error, "fix": fix, "next_actions": [] })
}

/// A fix is true at both doors, the command line's and HTTP's, so it names nothing that HTTP alone has, a header, a method or a path, but where the refusal is of a request's form, which no command line meets.
///
/// Scenario: the rule is asked of a refusal `busy` with the fix of a token of another organisation, with the one that says to report, and with that of a pause that only a person sends; of one with a fix that names the header of a key, the header of a token, how a token is shown, a header by that word, each of the three methods, and a path; of a refusal `bad_request` with the last; and of a result, which has no fix.
///
/// Expected behavior:
/// - the three that the crate gives name nothing of HTTP's alone, and neither does the result;
/// - each other of `busy` names what this test writes beside it;
/// - the path is no fault in a `bad_request`.
#[test]
fn a_fix_names_nothing_that_http_alone_has() {
    let path = "Read `/v1/orgs/acme/cards` again.";
    let named = [
        ("Send another `Idempotency-Key`.", "Idempotency-Key"),
        ("Send the token as `Authorization`.", "Authorization"),
        ("Send the token as `Bearer fo_laptop_1`.", "Bearer"),
        ("Send the token in a header.", "header"),
        ("Send a GET of the card.", "GET "),
        ("Send a POST of the command.", "POST "),
        ("Send a PUT of the pool.", "PUT "),
        (path, "/v1/"),
    ];

    let given =
        [ELSEWHERE, REPORT, A_PERSONS_PAUSE].map(|fix| of_http_alone(&refused("busy", fix)));
    let of_the_form = of_http_alone(&refused("bad_request", path));
    let result = of_http_alone(&json!({ "ok": true, "result": { "fix": path } }));

    assert_eq!(given, [None; 3]);
    assert_eq!([of_the_form, result], [None; 2]);
    for (fix, of_http) in named {
        assert_eq!(of_http_alone(&refused("busy", fix)), Some(of_http), "{fix}");
    }
}
