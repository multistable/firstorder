// SPDX-License-Identifier: Apache-2.0
//! `repository get`: one repository as a caller meets it, over a stand-in server that answers one, or a refusal; and a name that is no id.

use client::testing::{Answering, response};
use firstorder_cli::testing::describe_action;
use serde_json::{Value, json};
use wire::object::{Object, RepositorySpec};
use wire::{Code, Envelope, Refusal, Sample};

use crate::cards::answered;

/// `repository get` asks for the one repository that its line names, and prints it as the server wrote it, what is not known of it among it.
///
/// Scenario: `repository get core` runs against a server that answers the sample repository whose name alone was said, as a newer server writes it: with a field `mood`, and in its spec another and the way to merge `newer`, none of which this program knows.
///
/// Expected behavior:
/// - it makes one call, the read of `core`;
/// - it exits 0, and prints one envelope whose result is what the server wrote, `required` from `forge` with no value among it, with its argument and nothing to run next.
#[test]
fn a_repository_is_printed_as_the_server_wrote_it() {
    let mut core = json!(Object::<RepositorySpec>::samples()[0]);
    core["mood"] = json!("newer");
    core["spec"]["mood"] = json!("newer");
    core["spec"]["merge"] = json!("newer");
    core["defaults"].as_object_mut().unwrap().remove("merge");
    let body = json!({"ok": true, "command": "repository", "result": core, "next_actions": []});
    let server = Answering::new(vec![Ok(response(body.to_string().into_bytes()))]);

    let (exit, said) = answered("repository get core", &server);

    assert_eq!(exit, 0, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder repository get",
            "args": {"repository": "core"},
            "result": core,
            "next_actions": [],
        })
    );
    assert_eq!(
        said["result"]["defaults"]["required"],
        json!({"from": "forge"})
    );
    assert_eq!(server.calls(), [json!({"repository": "core"})]);
}

/// The server's refusal is printed whole.
///
/// Scenario: `repository get missing` runs against a server that refuses it `no_object`.
///
/// Expected behavior:
/// - it exits 3 with the server's sentence and its fix, no result, and `describe` alone to run next.
#[test]
fn a_refusal_is_printed_whole() {
    let refusal = Refusal::new(Code::NoObject, "The server's sentence.");
    let refused = Envelope::<()>::refused("repository", refusal, "The server's fix.", Vec::new());
    let server = Answering::new(vec![Ok(response(serde_json::to_vec(&refused).unwrap()))]);

    let (exit, said) = answered("repository get missing", &server);

    assert_eq!(exit, 3, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": false,
            "command": "firstorder repository get",
            "args": {"repository": "missing"},
            "error": {
                "code": "no_object",
                "class": "not_found",
                "message": "The server's sentence.",
                "retryable": false,
            },
            "fix": "The server's fix.",
            "next_actions": [describe_action()],
        })
    );
}

/// A repository is named by its id, which is a slug, and never by its name at the forge: another word is refused before any call, and a line with none is.
///
/// Scenario: `repository get acme/core` runs, and then `repository get` alone, against a server that answers nothing.
///
/// Expected behavior:
/// - the first is refused `usage`, exit 2, with what the word names and how it is written in the details, and a fix that says where to find one;
/// - the second is refused `usage`, exit 2, with how many words it gave;
/// - neither calls anything.
#[test]
fn a_name_that_is_no_id_is_refused_before_any_call() {
    let nothing = Answering::new(Vec::new());
    let slug = "[a-z]([a-z0-9-]{0,61}[a-z0-9])?";

    let (exit, named) = answered("repository get acme/core", &nothing);
    let (status, none) = answered("repository get", &nothing);

    assert_eq!(
        (exit, &named["error"]["code"], &named["error"]["details"]),
        (
            2,
            &json!("usage"),
            &json!({"argument": "repository", "written": slug})
        ),
        "{named}"
    );
    assert_eq!(
        named["fix"],
        format!(
            "Give `repository get` each `repository` written `{slug}`, as `repository list` gives it under `id`."
        )
    );
    assert_eq!(
        (status, &none["error"]["code"], &none["error"]["details"]),
        (2, &json!("usage"), &json!({"places": 0})),
        "{none}"
    );
    assert_eq!(nothing.calls(), Vec::<Value>::new());
}
