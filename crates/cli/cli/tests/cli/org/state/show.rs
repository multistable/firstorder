// SPDX-License-Identifier: Apache-2.0
//! `org show`: how an organisation stands as a caller meets it, over a stand-in server that answers how one does, a refusal, or nothing.

use client::Stop;
use client::testing::{Answering, response};
use firstorder_cli::Program;
use firstorder_cli::testing::{answered_json, next_lines, program, words};
use serde_json::{Value, json};
use wire::flow::OrganisationState;
use wire::{Code, Envelope, Refusal, Sample};

/// Runs the words of `line` against `server`, and returns the exit status and the one line printed, parsed.
fn answered(line: &str, server: &Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// `org show` prints how the organisation stands as the server wrote it, a field of a newer server among it, and offers nothing to run next.
///
/// Scenario: `org show` runs against a server that answers that the organisation is paused, with a field `kept_at` that this program does not know; and then against one that answers that it is not.
///
/// Expected behavior:
/// - each makes one call, the read of the state;
/// - each exits 0, and prints one envelope whose result is what the server wrote, with nothing to run next.
#[test]
fn how_an_organisation_stands_is_printed_as_the_server_wrote_it() {
    let [mut paused, _, running] = OrganisationState::samples().try_into().unwrap();
    let told = |state: &Value| {
        let body = json!({"ok": true, "command": "state", "result": state, "next_actions": []});
        Ok(response(body.to_string().into_bytes()))
    };
    paused.had_turn = false;
    let mut paused = json!(paused);
    paused["kept_at"] = json!("2026-12-30T09:00:00Z");
    let running = json!(running);
    let server = Answering::new(vec![told(&paused), told(&running)]);

    let said = [(); 2].map(|()| answered("org show", &server));

    assert_eq!(
        said,
        [paused, running].map(|state| {
            let printed = json!({
                "ok": true,
                "command": "firstorder org show",
                "result": state,
                "next_actions": [],
            });
            (0, printed)
        })
    );
    assert_eq!(server.calls(), [json!("state"), json!("state")]);
}

/// A caller whom the server refuses is told its refusal and its fix, and one whom nothing answered is offered the same line again.
///
/// Scenario: `org show` runs against a server that refuses it `not_permitted`; and then against one that nothing answered.
///
/// Expected behavior:
/// - the first is the server's refusal whole, with its fix, exit 4, and `describe` to run next;
/// - the second is the transport's `away`, exit 7, with `org show` and then `describe` to run next.
#[test]
fn whom_the_server_refuses_is_told_what_it_says() {
    let refusal = Refusal::new(Code::NotPermitted, "The server's sentence.");
    let refused = Envelope::<()>::refused("state", refusal, "The server's fix.", Vec::new());
    let refused = serde_json::to_vec(&refused).unwrap();
    let away = Stop::new(Code::Away, "Nothing answered.", "Ask again.");
    let server = Answering::new(vec![Ok(response(refused)), Err(Box::new(away))]);

    let (exit, said) = answered("org show", &server);
    let (status, unanswered) = answered("org show", &server);

    assert_eq!((exit, &said["ok"]), (4, &json!(false)), "{said}");
    assert_eq!(
        (&said["error"]["code"], &said["error"]["message"]),
        (&json!("not_permitted"), &json!("The server's sentence."))
    );
    assert_eq!(said["fix"], "The server's fix.");
    assert_eq!(next_lines(&said), ["firstorder describe"]);
    assert_eq!(
        (status, &unanswered["error"]["code"]),
        (7, &json!("away")),
        "{unanswered}"
    );
    assert_eq!(
        next_lines(&unanswered),
        ["firstorder org show", "firstorder describe"]
    );
}
