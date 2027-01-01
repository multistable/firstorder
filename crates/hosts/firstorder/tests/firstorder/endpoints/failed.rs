// SPDX-License-Identifier: Apache-2.0
//! What the built program tells of a request that its store failed: to whoever called, the failure's code and nothing of the store's own words; and to whoever runs it one log line, whichever context's endpoint was asked. What is logged of a request that fails once its caller is gone is in `gone`.

mod gone;

use serde_json::{Value, json};

use super::runners::path;
use crate::calls::{CARD, by, cards_of, http, pairs, pools_token, served};
use crate::logged::logged;
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, stopped_with_errors};

/// Returns the answer of the command `command` to a request that failed as `code`.
fn failed(command: &str, code: &str) -> Value {
    let error = json!({
        "code": "bug",
        "class": "bug",
        "message": format!("The request was not answered: it failed as `{code}`."),
        "reason": code,
        "retryable": false,
    });
    let fix = "Report the refusal, with the request that met it.";
    json!({ "ok": false, "command": command, "error": error, "fix": fix, "next_actions": [] })
}

/// Returns the log line of a request to `endpoint`, for `local`, that failed as `code`.
pub(super) fn line(endpoint: &str, code: &str) -> Value {
    json!({
        "level": "ERROR",
        "event": "http.request",
        "outcome": "failed",
        "org": LOCAL,
        "endpoint": endpoint,
        "code": code,
        "target": "firstorder_http::answer",
    })
}

/// A request that the store failed is told to its caller by the failure's code alone, and is one log line of the program's, at the board's endpoints and at flow's alike.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, with nothing said of its log; a live token of its pool `main` is kept, and then access's table of tokens is given another name by hand, so that Postgres refuses to look any token up. A card is read by the first token, and `register` is called by the pool's; and the program is stopped.
///
/// Expected behavior:
/// - each is answered 500 `bug`, whose sentence and `reason` say the code of access's failure, `access_corrupt`, since access's table is the one that Postgres refused, whichever context asked for it, and whose every other byte is as this test writes it, so that nothing of what Postgres said is in it;
/// - standard error is two lines, each at `error`, with the organisation, the endpoint and that code, and nothing else.
#[tokio::test]
async fn a_request_that_the_store_failed_is_told_by_its_code_and_is_one_log_line() {
    let test = fresh().await;
    let policy = folder("endpoints failed", "OPS", "grace@example.com");
    let server = served(&test, &policy, "failed", &[]);
    let listen = server.listen;
    let pools = pools_token(&test).await;
    test.kept("ALTER TABLE tokens RENAME TO quokkas")
        .await
        .unwrap();

    let card = format!("{}/{CARD}", cards_of(LOCAL));
    let laptops = by(&server.token, None);
    let read = http(listen, "GET", &card, &pairs(&laptops), "");
    let pools = by(&pools, None);
    let registered = http(listen, "POST", &path("register"), &pairs(&pools), "{}");
    let (_, _, errors) = stopped_with_errors(server.running, "TERM");
    test.remove().await.unwrap();

    assert_eq!(read, (500, failed("card", "access_corrupt")));
    assert_eq!(registered, (500, failed("register", "access_corrupt")));
    let lines: Vec<Value> = errors.iter().map(|line| logged(line)).collect();
    let expected = [
        line("GET /v1/orgs/{org}/cards/{card}", "access_corrupt"),
        line(
            "POST /v1/orgs/{org}/pools/{pool}/runner/register",
            "access_corrupt",
        ),
    ];
    assert_eq!(lines, expected);
}
