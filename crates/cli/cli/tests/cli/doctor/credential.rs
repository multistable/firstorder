// SPDX-License-Identifier: Apache-2.0
//! The check `credential` of `doctor`: what it says of a caller whom the server knows, of a credential that is nobody's, and of a server that says nothing of it.

use client::testing::{Answering, response};
use firstorder_cli::testing::{describe_action, next_lines};
use serde_json::{Value, json};
use wire::access::CallerView;
use wire::{Code, Sample};

use super::asked::{HERE, answered, refuses, silence, takes_for};

/// Returns the one line of the one check that `said` tells, under `place`: its result, or the details of its error.
fn line(said: &Value, place: &str) -> Value {
    let checks = said.pointer(&format!("{place}/checks")).unwrap();
    let lines = &checks[0]["lines"];
    assert_eq!(
        (&checks[0]["name"], lines.as_array().map(Vec::len)),
        (&json!("credential"), Some(1)),
        "{said}"
    );
    lines[0].clone()
}

/// A caller is told as the server takes them: by their name or their actor, by the sort of their credential, in their organisation by its name or its id, and the day on which the credential ends.
///
/// Scenario: `doctor --check credential` runs against a server that answers each caller of the samples, a person at a page, a laptop's and an automation; and one of a sort that this program does not know.
///
/// Expected behavior:
/// - it asks the server who the caller is, and nothing else;
/// - each exits 0 with one line at `ok`, about the caller's actor, which says those four.
#[test]
fn a_caller_is_told_as_the_server_takes_them() {
    let mut callers: Vec<Value> = CallerView::samples()
        .iter()
        .map(|caller| json!(caller))
        .collect();
    let mut newer = callers[1].clone();
    newer["sort"] = json!("watch");
    callers.push(newer);
    let sentences = [
        "You call as `Ada`, by a browser's sign-in, in `Acme`. It ends on 2026-12-19.",
        "You call as `00000000-0000-0000-0000-000000000004`, by a laptop's token, in `acme`. It ends on 2026-12-19.",
        "You call as `00000000-0000-0000-0000-000000000005`, by an automation's token, in `acme`. It ends on 2026-12-19.",
        "You call as `00000000-0000-0000-0000-000000000004`, by a credential of the sort `watch`, in `acme`. It ends on 2026-12-19.",
    ];

    for (caller, sentence) in callers.iter().zip(sentences) {
        let server = Answering::new(vec![Ok(takes_for(caller))]).at(HERE);

        let (exit, said) = answered("doctor --check credential", &server);

        assert_eq!(exit, 0, "{said}");
        assert_eq!(
            line(&said, "/result"),
            json!({"level": "ok", "about": caller["actor"], "says": sentence})
        );
        assert_eq!(server.calls(), [json!("caller")]);
    }
}

/// A credential that the server takes for nobody's is at fault, in the server's words and by its fix.
///
/// Scenario: `doctor --check credential` runs against a server that refuses it `not_signed_in`; against one that refuses it `token_ended`; and against one that refuses it `not_signed_in` and writes no fix.
///
/// Expected behavior:
/// - each exits 6 `not_well`, its one line at `fail`, which holds the server's sentence and names no command, and `describe` alone is offered;
/// - the first two have the server's fix, and the last one that sends the caller to the lines.
#[test]
fn a_credential_that_is_nobodys_is_a_fault_in_the_servers_words() {
    let fixless = json!({
        "ok": false,
        "command": "caller",
        "error": {"code": "not_signed_in", "class": "unauthenticated", "message": "The server's sentence.", "retryable": false},
        "next_actions": [],
    });
    let cases = [
        (Ok(refuses(Code::NotSignedIn)), "The server's fix."),
        (Ok(refuses(Code::TokenEnded)), "The server's fix."),
        (
            Ok(response(fixless.to_string().into_bytes())),
            "Read each line in the refusal's details, and mend what it says.",
        ),
    ];

    for (answer, fix) in cases {
        let server = Answering::new(vec![answer]).at(HERE);

        let (exit, said) = answered("doctor --check credential", &server);

        assert_eq!((exit, &said["error"]["code"]), (6, &json!("not_well")));
        assert_eq!(
            line(&said, "/error/details"),
            json!({
                "level": "fail",
                "about": "credential",
                "says": "The server takes this credential for nobody's: The server's sentence.",
            })
        );
        assert_eq!(said["fix"], json!(fix));
        assert_eq!(said["next_actions"], json!([describe_action()]));
    }
}

/// A server that does not say whom it takes the caller for leaves the credential unread, and never at fault, nor as it should be.
///
/// Scenario: `doctor --check credential` runs where nothing answers; and against a server that refuses it `busy`, since its store does not answer.
///
/// Expected behavior:
/// - each exits 7 `away`, its one line at `not_known`, in the words of whoever refused;
/// - each offers the same line again and then `describe`.
#[test]
fn a_server_that_does_not_say_leaves_the_credential_unread() {
    let cases = [
        (silence(), "The server did not answer."),
        (Ok(refuses(Code::Busy)), "The server's sentence."),
    ];

    for (answer, why) in cases {
        let server = Answering::new(vec![answer]).at(HERE);

        let (exit, said) = answered("doctor --check credential", &server);

        assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
        assert_eq!(
            line(&said, "/error/details"),
            json!({
                "level": "not_known",
                "about": "credential",
                "says": format!("Credential could not be read: {why} That is no sign that all is well."),
            })
        );
        assert_eq!(
            next_lines(&said),
            [
                "firstorder doctor --check credential",
                "firstorder describe"
            ]
        );
    }
}
