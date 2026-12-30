// SPDX-License-Identifier: Apache-2.0
//! `policy show`: the whole policy as a caller meets it, over a stand-in server that answers one, a refusal, or nothing.

use client::Stop;
use client::testing::{Answering, response};
use firstorder_cli::Program;
use firstorder_cli::testing::{answered_json, describe_action, next_lines, program, words};
use serde_json::{Map, Value, json};
use wire::policy::PolicyWhole;
use wire::{Code, Envelope, Refusal, Sample};

/// Runs the words of `line` against `server`, and returns the exit status and the one line printed, parsed.
fn answered(line: &str, server: &Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// `policy show` prints the policy as the server wrote it, a file and a field of a newer server among it, and offers nothing to run next.
///
/// Scenario: `policy show` runs against a server that answers the sample policy, which is the default one, with a file `newer.toml` and a field `kept_at` that this program does not know.
///
/// Expected behavior:
/// - it makes one call, the read of the policy;
/// - it exits 0, and prints one envelope whose result is what the server wrote, with no argument and nothing to run next.
#[test]
fn the_policy_is_printed_as_the_server_wrote_it() {
    let mut policy = json!(PolicyWhole::sample());
    policy["files"]["newer.toml"] = json!("# A newer program's.\n");
    policy["kept_at"] = json!("2026-12-30T09:00:00Z");
    let body = json!({"ok": true, "command": "policy", "result": policy, "next_actions": []});
    let server = Answering::new(vec![Ok(response(body.to_string().into_bytes()))]);

    let (exit, said) = answered("policy show", &server);

    assert_eq!(exit, 0, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder policy show",
            "result": policy,
            "next_actions": [],
        })
    );
    assert_eq!(server.calls(), [json!("policy")]);
}

/// A refusal of the server is printed whole, with the permission that it names, and a call that nothing answered is offered to be run again.
///
/// Scenario: `policy show` runs against a server that refuses it `not_permitted`, naming `member.read`; and then against one that nothing answered.
///
/// Expected behavior:
/// - the first exits 4 with the server's sentence, its details and its fix, no result, and `describe` alone to run next;
/// - the second is the transport's `away`, exit 7, with `policy show` and then `describe` to run next.
#[test]
fn a_refusal_is_printed_whole_and_an_unanswered_call_is_offered_again() {
    let details = Map::from_iter([("permission".to_owned(), json!("member.read"))]);
    let refusal = Refusal::new(Code::NotPermitted, "The server's sentence.").with_details(details);
    let refused = Envelope::<()>::refused("policy", refusal, "The server's fix.", Vec::new());
    let away = Stop::new(Code::Away, "Nothing answered.", "Read it again.");
    let server = Answering::new(vec![
        Ok(response(serde_json::to_vec(&refused).unwrap())),
        Err(Box::new(away)),
    ]);

    let (exit, said) = answered("policy show", &server);
    let (status, unanswered) = answered("policy show", &server);

    assert_eq!(exit, 4, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": false,
            "command": "firstorder policy show",
            "error": {
                "code": "not_permitted",
                "class": "forbidden",
                "message": "The server's sentence.",
                "retryable": false,
                "details": {"permission": "member.read"},
            },
            "fix": "The server's fix.",
            "next_actions": [describe_action()],
        })
    );
    assert_eq!((status, &unanswered["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        next_lines(&unanswered),
        ["firstorder policy show", "firstorder describe"]
    );
}

/// What the command says of itself says that it reads, and who meets it first: whoever owns what the program does for a whole organisation.
///
/// Scenario: `policy show --help` is answered.
///
/// Expected behavior:
/// - it reads, is met first by those of level 3, and takes no flag;
/// - no server is called.
#[test]
fn it_reads_and_is_met_first_by_whoever_owns_the_policy() {
    let server = Answering::new(Vec::new());

    let (exit, said) = answered("policy show --help", &server);

    let command = &said["result"]["command"];
    assert_eq!(exit, 0, "{said}");
    assert_eq!(
        (&command["effect"], &command["level"], &command["flags"]),
        (&json!("reads"), &json!(3), &json!([])),
        "{said}"
    );
    assert_eq!(server.calls(), Vec::<Value>::new());
}
