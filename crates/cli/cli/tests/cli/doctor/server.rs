// SPDX-License-Identifier: Apache-2.0
//! The check `server` of `doctor`: what it says of a server that is ready, of one that lacks its database, of none, of one that does not answer in time, and of what is no server of ours.

use client::testing::Answering;
use client::{Response, Stop};
use firstorder_cli::takes;
use firstorder_cli::testing::{describe_action, next_lines, shell_words};
use serde_json::{Value, json};
use wire::Code;

use super::asked::{Answer, HERE, answered, late, readiness, silence};

/// A server that is ready is told by its address, its version and its build, beside this program's own version.
///
/// Scenario: `doctor --check server` runs against a server on this machine that answers 200, of version `1.2.4`, with a field that this program does not know.
///
/// Expected behavior:
/// - it asks the server whether it is ready, and nothing else;
/// - it exits 0 with one check of one line, which stands at `ok` and is about the address, when it looked, and nothing to run next.
#[test]
fn a_server_that_is_ready_is_told_with_its_build() {
    let server = Answering::new(vec![Ok(readiness(200))]).at(HERE);

    let (exit, said) = answered("doctor --check server", &server);

    assert_eq!(exit, 0, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder doctor",
            "args": {"check": "server"},
            "result": {
                "at": "2026-12-19T08:00:00Z",
                "checks": [{
                    "name": "server",
                    "lines": [{
                        "level": "ok",
                        "about": HERE,
                        "says": "The server at `http://127.0.0.1:7171` answers, and reaches its database. It is `1.2.4`, build `unreleased`; this program is `1.2.3`.",
                    }],
                }],
            },
            "next_actions": [],
        })
    );
    assert_eq!(server.calls(), [json!("ready")]);
}

/// A server that does not reach its database is at fault, and no command mends it, so the line says who does.
///
/// Scenario: `doctor --check server` runs against a server that answers 503 with its build.
///
/// Expected behavior:
/// - it exits 6 `not_well`, with the whole of what was found in its details, where the line stands at `fail` and names no command;
/// - its fix says whom to ask, and `describe` alone is offered.
#[test]
fn a_database_that_is_away_is_a_fault_of_the_server() {
    let server = Answering::new(vec![Ok(readiness(503))]).at(HERE);

    let (exit, said) = answered("doctor --check server", &server);

    assert_eq!(exit, 6, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": false,
            "command": "firstorder doctor",
            "args": {"check": "server"},
            "error": {
                "code": "not_well",
                "class": "invalid",
                "message": "A fault was found in `server`.",
                "retryable": false,
                "details": {
                    "at": "2026-12-19T08:00:00Z",
                    "checks": [{
                        "name": "server",
                        "lines": [{
                            "level": "fail",
                            "about": HERE,
                            "says": "The server at `http://127.0.0.1:7171` answers, and does not reach its database. Whoever runs it has to look.",
                        }],
                    }],
                },
            },
            "fix": "Ask whoever runs the server to look at its database.",
            "next_actions": [describe_action()],
        })
    );
}

/// Where nothing answers, the server is at fault, and `up` mends it where it is the server that `up` brings up, and nowhere else: `up` would bring up another server, at another address, and the one that was called would answer no sooner.
///
/// Scenario: `doctor --check server` runs where nothing answers, at the address that a credentials file holds with a token of `local`, as `up` leaves it; at one of this machine that the file holds with a token of another organisation; at one of another machine, with a token of `local`; and at one of this machine that the variables name.
///
/// Expected behavior:
/// - each exits 6 `not_well`, its one line at `fail`, which says that nothing answers at that address;
/// - the first line names `up`, which the answer offers, before `describe`, and the program takes;
/// - no other names a command, its fix is to ask whoever runs the server, and names the place that holds the address, and `up` is not offered.
#[test]
fn a_server_that_does_not_answer_is_mended_by_up_where_up_brought_it_up() {
    let fault = |address: &str, server: Answering| {
        let (exit, said) = answered("doctor --check server", &server);
        assert_eq!((exit, &said["error"]["code"]), (6, &json!("not_well")));
        let line = said["error"]["details"]["checks"][0]["lines"][0].clone();
        assert_eq!(
            (&line["level"], &line["says"]),
            (
                &json!("fail"),
                &json!(format!("Nothing answers at `{address}`."))
            )
        );
        (said, line)
    };
    let unanswered = || Answering::new(vec![silence()]);
    let (elsewhere, file) = (
        "https://board.example",
        "the credentials file at `/home/ada/credentials.toml`",
    );
    let others = [
        (HERE, unanswered().filed(HERE, "acme"), file),
        (elsewhere, unanswered().filed(elsewhere, "local"), file),
        (HERE, unanswered().at(HERE), "`FIRSTORDER_URL`"),
    ];

    let (said, line) = fault(HERE, unanswered().filed(HERE, "local"));
    assert_eq!(line["next"]["command"], json!("firstorder up"), "{line}");
    assert_eq!(
        said["next_actions"],
        json!([line["next"], describe_action()])
    );
    let words = shell_words(next_lines(&said)[0]).unwrap();
    assert!(takes(&words[1..]), "{said}");
    assert_eq!(
        said["fix"],
        json!("Run `firstorder up` in a git repository on this machine, and leave it running.")
    );

    for (address, server, place) in others {
        let (said, line) = fault(address, server);

        assert_eq!(line.get("next"), None, "{line}");
        assert_eq!(said["next_actions"], json!([describe_action()]));
        assert_eq!(
            said["fix"],
            json!(format!(
                "Ask whoever runs the server whether it is up, and whether the address that {place} holds is still its own."
            ))
        );
    }
}

/// A server that does not answer in time is at fault, and is never told as one that is not there: something may be, so `up` is not offered, though the server is the one that `up` brings up.
///
/// Scenario: `doctor --check server` runs where no answer comes in time, at the address that a credentials file holds with a token of `local`.
///
/// Expected behavior:
/// - it exits 6 `not_well`, its one line at `fail`, in the client's words, which names no command;
/// - its fix is to ask whoever runs the server, and names the file that holds the address; and `describe` alone is offered.
#[test]
fn a_server_that_does_not_answer_in_time_is_mended_by_no_command() {
    let server = Answering::new(vec![late()]).filed(HERE, "local");

    let (exit, said) = answered("doctor --check server", &server);

    assert_eq!((exit, &said["error"]["code"]), (6, &json!("not_well")));
    assert_eq!(
        said["error"]["details"]["checks"][0]["lines"],
        json!([{"level": "fail", "about": HERE, "says": "The server did not answer."}])
    );
    assert_eq!(
        said["fix"],
        json!(
            "Ask whoever runs the server why it does not answer, and whether the address that the credentials file at `/home/ada/credentials.toml` holds is still its own."
        )
    );
    assert_eq!(said["next_actions"], json!([describe_action()]));
}

/// Returns what answers with `status` and a page that is no server's of ours, of which the transport says `code`.
fn page(status: u16, code: Code) -> Response {
    Response {
        status,
        body: b"<html>Another program</html>".to_vec(),
        unread: unread(code),
    }
}

/// Returns what the transport says, by `code`, where what came is no answer of a server of ours.
fn unread(code: Code) -> Stop {
    Stop::new(code, "No envelope.", "Mend the address.")
}

/// Runs `doctor --check server` against a server that answers `answer`, and returns the exit status, the refusal without its details, and the lines to run next, once its one line is seen to be unread, about the check, in the transport's words, and its fix to be the transport's.
fn left_unread(answer: Answer) -> (u8, Value, Vec<String>) {
    let server = Answering::new(vec![answer]).at(HERE);

    let (exit, mut said) = answered("doctor --check server", &server);

    let error = said["error"].as_object_mut().unwrap();
    let details = error.remove("details").unwrap();
    assert_eq!(
        details["checks"][0]["lines"],
        json!([{
            "level": "not_known",
            "about": "server",
            "says": "Server could not be read: No envelope. That is no sign that all is well.",
        }])
    );
    assert_eq!(said["fix"], json!("Mend the address."));
    let next = next_lines(&said).into_iter().map(ToOwned::to_owned);
    (exit, said["error"].clone(), next.collect())
}

/// What may be a server of ours that answers later leaves the server unread, which is neither a fault of it nor a sign that all is well, and the same line is offered again.
///
/// Scenario: `doctor --check server` runs against a page that answers 503, as a gateway does; against a server of ours that answers 500; and where the connection ended before an answer: of each, the transport says `away`.
///
/// Expected behavior:
/// - each exits 7 `away`, for the reason `unread`, its one line at `not_known`, in the words of the transport, and by its fix;
/// - each offers the same line again and then `describe`.
#[test]
fn what_may_answer_later_leaves_the_server_unread() {
    let later = Response {
        unread: unread(Code::Away),
        ..readiness(500)
    };
    let answers = [
        Ok(page(503, Code::Away)),
        Ok(later),
        Err(Box::new(unread(Code::Away))),
    ];

    for answer in answers {
        let (exit, error, next) = left_unread(answer);

        assert_eq!(exit, 7, "{error}");
        assert_eq!(
            error,
            json!({
                "code": "away",
                "class": "transient",
                "message": "No fault was found, and nothing could be read of `server`.",
                "reason": "unread",
                "retryable": true,
            })
        );
        assert_eq!(
            next,
            ["firstorder doctor --check server", "firstorder describe"]
        );
    }
}

/// What is no server of ours, and what no call reaches as it is named, leaves the server unread by the refusal that the call met, since the same line meets it again each time.
///
/// Scenario: `doctor --check server` runs against a page that answers 200; and where the call could not be made, as where the server's certificate is not believed: of each, the transport says `usage`.
///
/// Expected behavior:
/// - each exits 2 `usage`, in the transport's sentence and then the one that says what was not read, its one line at `not_known`, by the transport's fix;
/// - none says to run the same line again: each offers `describe` alone.
#[test]
fn what_is_no_server_of_ours_is_refused_as_the_call_was() {
    let answers = [
        Ok(page(200, Code::Usage)),
        Err(Box::new(unread(Code::Usage))),
    ];

    for answer in answers {
        let (exit, error, next) = left_unread(answer);

        assert_eq!(exit, 2, "{error}");
        assert_eq!(
            error,
            json!({
                "code": "usage",
                "class": "usage",
                "message": "No envelope. No fault was found, and nothing could be read of `server`.",
                "retryable": false,
            })
        );
        assert_eq!(next, ["firstorder describe"]);
    }
}
