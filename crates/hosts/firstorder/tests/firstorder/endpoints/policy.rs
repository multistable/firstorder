// SPDX-License-Identifier: Apache-2.0
//! The read of the whole policy, as `serve` answers it: the files as they were given, which pass `policy check` in a folder of their own; and to whom it is answered, its own organisation's caller alone, where they hold each of the four permissions that it asks; and the command that prints it, `policy show`. Which policy judges a command whose body comes later than its head is in `judged`, and the reads of what a policy states, each as an object, are in `boards` and in `repositories`.

mod boards;
mod judged;
mod repositories;

use std::fs;

use serde_json::{Value, json};

use crate::calls::{beta, kept_token, place, policy_of, served};
use crate::cards::served::commanded;
use crate::organisations::{files, policy_kept};
use crate::policy::folder;
use crate::running::{ended, program};
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local};

/// The schema of what `GET /v1/orgs/{org}/policy` answers, as the repository holds it.
const POLICY: &str = include_str!("../../../../../../contracts/policy.json");

/// What the read answers is the policy itself: each file that was given, with its comments, under the number that the policy was kept by, so that the files, written to a folder, are a policy that holds.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy of four files, whose `settings.toml` holds a comment, kept as the policy 2, after the default one; a comment is then written into `board.toml` and the files are kept again; the first token reads the policy; and each file of the answer is written, under its name, into an empty folder, which the program checks.
///
/// Expected behavior:
/// - the answer is 200, and is admitted by the contract;
/// - `policy check` of the folder that was written from it exits 0, having read the four files;
/// - it holds the policy 3 with the four files as they stand in the folder that was kept, and nothing to run next.
#[tokio::test]
async fn the_files_that_are_answered_are_a_policy_that_holds() {
    let test = fresh().await;
    let policy = folder("policy shown", "OPS", "grace@example.com");
    fs::write(
        policy.join("settings.toml"),
        "# Ours, for now.\nname = \"Acme\"\n",
    )
    .unwrap();
    let server = served(&test, &policy, "policy shown", &[]);
    let boards = fs::read_to_string(policy.join("board.toml")).unwrap();
    fs::write(
        policy.join("board.toml"),
        format!("# Two boards, and no third before we need one.\n{boards}"),
    )
    .unwrap();
    assert_eq!(policy_kept(&test, &policy).await, 3);

    let (status, answer) = policy_of(LOCAL, server.listen, &server.token);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(status, 200, "{answer}");
    assert!(admitted(POLICY, &answer), "{answer}");
    let written = place("policy written again");
    for (name, text) in answer["result"]["files"].as_object().unwrap() {
        fs::write(written.join(name), text.as_str().unwrap()).unwrap();
    }
    let (exit, checked) = ended(program(&["policy", "check"]).arg(&written));
    assert_eq!(exit, Some(0), "{checked}");
    assert_eq!(
        checked["result"]["read"],
        json!(["board.toml", "people.toml", "tags.toml", "settings.toml"])
    );
    assert_eq!(
        answer,
        json!({
            "ok": true,
            "command": "policy",
            "result": {"number": 3, "files": files(&policy)},
            "next_actions": [],
        })
    );
}

/// The policy is answered to its own organisation's caller alone, and to none who lacks one of the four permissions, who is told the first that they lack and nothing of the policy.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy that lists `alan@example.com` as a reporter; the organisation `beta` is made there with a live token of its own; the policy of `local` is read by a laptop's live token of `alan@example.com`, and by `beta`'s token.
///
/// Expected behavior:
/// - the reporter's is 403 `not_permitted`, whose details name `policy.read`, and its fix is what this test writes out, which sends him to nobody who lacks another of the four;
/// - `beta`'s is 404 `no_organisation`;
/// - both are admitted by the contract, and hold no policy.
#[tokio::test]
async fn whoever_lacks_a_permission_of_the_four_is_told_nothing_of_the_policy() {
    let test = fresh().await;
    let policy = folder("policy refused", "OPS", "grace@example.com");
    let server = served(&test, &policy, "policy refused", &[]);
    let reporter = kept_token(&local(&test), LOCAL, "alan@example.com").await;
    let theirs = beta(&test, &policy).await;

    let answers = [&reporter, &theirs].map(|token| policy_of(LOCAL, server.listen, token));
    drop(server);
    test.remove().await.unwrap();

    for (_, answer) in &answers {
        assert!(admitted(POLICY, answer), "{answer}");
        assert_eq!(answer.get("result"), None, "{answer}");
    }
    assert_eq!(
        answers.each_ref().map(|(status, answer)| (
            *status,
            &answer["error"]["code"],
            &answer["error"]["details"]["permission"]
        )),
        [
            (403, &json!("not_permitted"), &json!("policy.read")),
            (404, &json!("no_organisation"), &Value::Null),
        ]
    );
    let [(_, refused), _] = &answers;
    assert_eq!(
        refused["fix"],
        "Leave it to a person whom the policy in force lists, in its people file, as an `owner`, or who holds `admin` at the organisation: this read asks four permissions and names the first that is missing, so that whoever holds that one alone is refused too. Once this caller is such an owner or admin, ask again."
    );
}

/// `policy show` prints the whole policy of its token's organisation as the server answers it, and nothing of it to whoever the endpoint refuses.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy whose `people.toml` ends in a comment, and which lists `alan@example.com` as a reporter; the built program runs `policy show` by the first token, and then by a laptop's live token of `alan@example.com`.
///
/// Expected behavior:
/// - the first exits 0 with one line, admitted by the contract, which holds the policy 2, kept after the default one, with the files of the folder, and offers nothing to run next;
/// - the second exits 4 with one line, admitted by the contract: the refusal `not_permitted`, whose details name `policy.read`, with no policy in it.
#[tokio::test]
async fn policy_show_prints_the_whole_policy_as_the_server_answers_it() {
    let test = fresh().await;
    let policy = folder("policy show", "OPS", "grace@example.com");
    let people = fs::read_to_string(policy.join("people.toml")).unwrap();
    let people = format!("{people}\n# Alan reports, and builds nothing yet.\n");
    fs::write(policy.join("people.toml"), people).unwrap();
    let mut server = served(&test, &policy, "policy show", &[]);
    let reporter = kept_token(&local(&test), LOCAL, "alan@example.com").await;

    let (exit, shown) = commanded(&server, &["policy", "show"]);
    server.token = reporter;
    let (status, refused) = commanded(&server, &["policy", "show"]);
    drop(server);
    test.remove().await.unwrap();

    assert!(admitted(POLICY, &shown), "{shown}");
    assert_eq!(
        (exit, &shown),
        (
            Some(0),
            &json!({
                "ok": true,
                "command": "firstorder policy show",
                "result": {"number": 2, "files": files(&policy)},
                "next_actions": [],
            })
        )
    );
    assert!(admitted(POLICY, &refused), "{refused}");
    assert_eq!(
        (
            status,
            &refused["error"]["code"],
            &refused["error"]["details"]["permission"],
            refused.get("result"),
        ),
        (
            Some(4),
            &json!("not_permitted"),
            &json!("policy.read"),
            None
        ),
        "{refused}"
    );
}
