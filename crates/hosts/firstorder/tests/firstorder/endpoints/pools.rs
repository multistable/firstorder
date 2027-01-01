// SPDX-License-Identifier: Apache-2.0
//! The endpoint that makes a pool, as `serve` answers it: whose token opens it, what a body may say, and what its answer's token then opens. A person signed in from a browser, who alone makes a second pool, makes it in `serve/sign_in/acts.rs`; what each sort of caller may make is in the test target `engine`, in `engine/pools/making.rs`.

use std::net::SocketAddr;

use serde_json::{Value, json};

use super::runners::{at_each, defined, refused, token};
use crate::calls::{
    automations_token, beta, by, ended_token, http, kept_token, made_up, pairs, served, settings_of,
};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// The contract of the making of a pool, as the repository holds it.
const POOLS: &str = include_str!("../../../../../../contracts/pools.json");

/// Asks at `listen` for the pool `pool` of `local`, as its address writes it with its query, showing `shown`, with `body`, and saying that it makes one, and returns the status and the JSON that it answers.
fn made(listen: SocketAddr, shown: Option<&str>, pool: &str, body: &str) -> (u16, Value) {
    let mut headers = shown.map_or_else(Vec::new, |shown| by(shown, None));
    headers.push(("If-None-Match", "*".to_owned()));
    let path = format!("/v1/orgs/{LOCAL}/pools/{pool}");
    http(listen, "PUT", &path, &pairs(&headers), body)
}

/// An administrator's laptop makes the organisation's first pool, and is shown its token, which opens that pool's endpoints; and no other caller makes one, nor that laptop a second.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, an owner's laptop's; the organisation `beta` is made, with a laptop's token of it. The pool `main` of `local` is asked for with no token, by a laptop's that is not kept, by one that has ended, by `beta`'s, by a pool's, and by a reporter's laptop. Then the owner's laptop makes it, with `{}`; the four calls of its runner (of a pool) are made by the token that the answer shows; and the laptop asks for the pool `spare`, for `main` again, and for the settings, and the reporter's for `main` again.
///
/// Expected behavior:
/// - the first six are refused: 401 `not_signed_in`, `not_signed_in` and `token_ended`, 404 `no_organisation`, 401 `not_signed_in` and 403 `not_permitted`;
/// - the owner's is 200, as the contract says, with the pool at its first generation, one slot of each kind in force, and the token beside it;
/// - each of the runner's calls is 200;
/// - the laptop is 403 `not_permitted` at the second pool, and at `main`, of which it is told nothing;
/// - the reporter's is answered as it was before there was a pool, in every word;
/// - no answer but the one that made the pool holds its token.
#[tokio::test]
async fn an_administrators_laptop_makes_the_first_pool_alone_and_is_shown_its_token_once() {
    let test = fresh().await;
    let policy = folder("endpoints pools", "OPS", "grace@example.com");
    let server = served(&test, &policy, "pools", &[]);
    let (listen, owner) = (server.listen, server.token.as_str());
    let bound = local(&test);
    let theirs = beta(&test, &policy).await;
    let ended = ended_token(&test).await;
    let pools = token(&bound, LOCAL, "main", 1).await;
    let reporter = kept_token(&bound, LOCAL, "alan@example.com").await;
    let unkept = made_up(LOCAL);

    let shown = [
        None,
        Some(unkept.as_str()),
        Some(ended.as_str()),
        Some(theirs.as_str()),
        Some(pools.as_str()),
        Some(reporter.as_str()),
    ];
    let turned_away = shown.map(|shown| made(listen, shown, "main", "{}"));
    let (status, answer) = made(listen, Some(owner), "main", "{}");
    let own = answer["result"]["token"].as_str().unwrap_or_default();
    let calls = at_each(listen, Some(own));
    let after = [
        made(listen, Some(owner), "spare", "{}"),
        made(listen, Some(owner), "main", "{}"),
        settings_of(LOCAL, listen, owner),
    ];
    let told = made(listen, Some(&reporter), "main", "{}");
    drop(server);
    test.remove().await.unwrap();

    let expected = [
        (401, "not_signed_in"),
        (401, "not_signed_in"),
        (401, "token_ended"),
        (404, "no_organisation"),
        (401, "not_signed_in"),
        (403, "not_permitted"),
    ];
    assert_eq!(turned_away.each_ref().map(refused), expected);
    assert_eq!(told, turned_away[5]);
    for (_, answer) in turned_away.iter().chain(&after[..2]) {
        assert!(defined(POOLS, "Refused", answer), "{answer}");
    }
    assert_eq!(status, 200, "{answer}");
    assert!(defined(POOLS, "WriteAnswered", &answer), "{answer}");
    let pool = &answer["result"]["object"];
    let one = json!({ "build": 1, "investigate": 1 });
    assert_eq!(
        (&pool["id"], &pool["generation"], &pool["spec"]),
        (&json!("main"), &json!(1), &json!({})),
        "{pool}"
    );
    assert_eq!(pool["defaults"]["slots"]["value"], one, "{pool}");
    assert!(own.starts_with("fo_pool_local_"), "a token of another kind");
    assert!(!pool.to_string().contains(own), "{pool}");
    assert_eq!(calls.each_ref().map(|(status, _)| *status), [200; 4]);
    assert_eq!(
        after.each_ref().map(refused),
        [(403, "not_permitted"), (403, "not_permitted"), (200, "")]
    );
    for (_, answer) in calls.iter().chain(&after) {
        assert!(!answer.to_string().contains(own), "{answer}");
    }
}

/// An automation makes no pool, though it holds `pool.manage` by being one: its token is refused as one that the endpoint does not take, before there is a pool and after it, so that the first pool stays an administrator's laptop's to make.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, an owner's laptop's; an automation is kept there by hand, with a live token. By that token the settings are read, and the pool `main` is asked for; the owner's laptop makes `main`; and the automation asks for `main` again, and for the pool `spare`.
///
/// Expected behavior:
/// - the settings are read, 200, so the automation's token is live;
/// - the pool that it asks for is 401 `not_signed_in`, as the contract says, with the fix that this test writes out;
/// - the laptop makes `main`, 200, so the automation had made none;
/// - the automation is answered twice more in the same words, which say nothing of the pool that is there.
#[tokio::test]
async fn an_automation_makes_no_pool_though_it_holds_the_permission() {
    let test = fresh().await;
    let policy = folder("endpoints pools automations", "OPS", "grace@example.com");
    let server = served(&test, &policy, "pools-automations", &[]);
    let automation = automations_token(&test, LOCAL, 11).await;
    let ask = |pool| made(server.listen, Some(&automation), pool, "{}");

    let (settings, _) = settings_of(LOCAL, server.listen, &automation);
    let before = ask("main");
    let (first, _) = made(server.listen, Some(&server.token), "main", "{}");
    let after = ["main", "spare"].map(ask);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(settings, 200);
    assert_eq!(refused(&before), (401, "not_signed_in"));
    assert!(defined(POOLS, "Refused", &before.1), "{before:?}");
    assert_eq!(
        before.1["fix"],
        "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's."
    );
    assert_eq!(first, 200);
    assert_eq!(after, [before.clone(), before]);
}

/// What is no making of a pool is refused before any pool is made: an id that is none, a body that is no JSON, that holds a NUL character or that names a manager, and a spec with a field that is not a pool's, as how the pool proves itself is not.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; with it, a pool is asked for under the id `No_Id`; then the pool `main`, with the words `no JSON`, with a NUL character, with a manager, with one kind of slot alone, and with an identity in its spec. Last, `main` is made with no slot of either kind.
///
/// Expected behavior:
/// - the first is 422 `bad_ref`, the second `bad_request`, the third `holds_nul`, and each after it `invalid`, with a fix;
/// - the last is 200, with the slots that were written, none, and no default: none before it made the pool.
#[tokio::test]
async fn what_is_no_making_of_a_pool_is_refused_and_makes_none() {
    let test = fresh().await;
    let policy = folder("endpoints pools bodies", "OPS", "grace@example.com");
    let server = served(&test, &policy, "pools-bodies", &[]);
    let slots = json!({ "build": 0, "investigate": 0 });
    let bodies = [
        json!({ "newer": "a\0b" }),
        json!({ "managed_by": { "manager": "terraform", "id": "ops" } }),
        json!({ "spec": { "slots": { "build": 3 } } }),
        json!({ "spec": { "proof": { "issuer": "https://issuer.example.com" } } }),
        json!({ "spec": { "slots": slots } }),
    ]
    .map(|body| body.to_string());

    let ask = |pool, body| made(server.listen, Some(&server.token), pool, body);
    let mut answers = vec![ask("No_Id", "{}"), ask("main", "no JSON")];
    answers.extend(bodies.iter().map(|body| ask("main", body)));
    drop(server);
    test.remove().await.unwrap();

    let (_, last) = &answers[6];
    let expected = [
        (422, "bad_ref"),
        (422, "bad_request"),
        (422, "holds_nul"),
        (422, "invalid"),
        (422, "invalid"),
        (422, "invalid"),
        (200, ""),
    ];
    assert_eq!(answers.iter().map(refused).collect::<Vec<_>>(), expected);
    for (_, answer) in &answers[..6] {
        assert!(defined(POOLS, "Refused", answer), "{answer}");
        assert!(answer["fix"].is_string(), "{answer}");
    }
    let pool = &last["result"]["object"];
    assert_eq!(pool["spec"], json!({ "slots": slots }), "{pool}");
    assert_eq!(pool["defaults"], json!({}), "{pool}");
}

/// A making whose query holds a name is refused for that name, and makes no pool: whoever asks what a making would do is not given a pool, with its one token spent.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; with it the pool `main` is asked for with the query `validate_only=true`, with that name and no value, and with another name; and then with no query.
///
/// Expected behavior:
/// - the first three are 422 `bad_request`, as the contract says, with the sentence and the fix that this test writes out;
/// - the last is 200, with the pool's token: none before it made the pool, which would have been the organisation's first, and a laptop makes no second.
#[tokio::test]
async fn a_making_with_a_query_is_refused_and_spends_no_token() {
    let test = fresh().await;
    let policy = folder("endpoints pools query", "OPS", "grace@example.com");
    let server = served(&test, &policy, "pools-query", &[]);
    let ask = |pool| made(server.listen, Some(&server.token), pool, "{}");

    let refusals = [
        "main?validate_only=true",
        "main?validate_only",
        "main?newer=1",
    ]
    .map(ask);
    let (status, answer) = ask("main");
    drop(server);
    test.remove().await.unwrap();

    for refusal in &refusals {
        assert_eq!(refused(refusal), (422, "bad_request"));
        assert!(defined(POOLS, "Refused", &refusal.1), "{refusal:?}");
        assert_eq!(
            [&refusal.1["error"]["message"], &refusal.1["fix"]],
            [
                "The query holds a name that the endpoint does not read: it reads none, so no pool was made.",
                "Send the request with no query, and it makes the pool: nothing tells yet what a making would do, and makes none.",
            ]
        );
    }
    assert_eq!(status, 200, "{answer}");
    assert!(answer["result"]["token"].is_string(), "{answer}");
}
