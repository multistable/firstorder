// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a pool's runner (of a pool), as `serve` answers them: whose token opens them and what that token opens besides; a `claim` that waits as the program stops; and the one answer to a path near them that no endpoint holds. A pool and its token are made over HTTP in `pools`; here each test keeps its own on the program's database, as a laptop makes the first pool alone. What each endpoint reads and refuses, step by step, is in the test target `engine`, in `endpoints.rs`.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};

use access_application::{Bearer, Store as _, Token, TokenType};
use flow_application::{Making, Pool, Proof, Slots, make_pool};
use pg::Bound;
use serde_json::{Value, json};
use wire::Sample as _;
use wire::flow::{ClaimCall, RegisterCall, RetireCall, ReturnCall};

use crate::calls::{
    BETA, CARD, ENDPOINTS, LONG_AGO, beta, by, cards_of, create, http, pairs, parsed, read, served,
    settings_of,
};
use crate::policy::folder;
use crate::running::WAIT;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local, signalled, stopped};

/// The contract of what the four calls take and answer, as the repository holds it.
const POOL_RUNNER: &str = include_str!("../../../../../../contracts/pool-runner.json");

/// The runner (of a pool) that makes every call here.
const RUNNER: &str = "runner-1";

/// Returns whether the definition `name` of the contract that `text` is admits `answer`.
pub(super) fn defined(text: &str, name: &str, answer: &Value) -> bool {
    let mut contract: Value = serde_json::from_str(text).unwrap();
    contract["$ref"] = json!(format!("#/$defs/{name}"));
    admitted(&contract.to_string(), answer)
}

/// Makes the pool `id` of the organisation that `bound` is bound to, with one slot of a build.
pub(super) async fn pool(bound: &Bound, id: &str) {
    let pool = Pool {
        id: id.parse().unwrap(),
        slots: Slots {
            build: 1,
            investigate: 1,
        },
        proof: Proof::PoolToken,
    };
    let pools = flow_infrastructure::PostgresPools::new(bound.clone());
    let unit = bound.begin().await.unwrap();
    match make_pool(&pools, unit, &pool).await.unwrap() {
        Making::Made(unit, _) => unit.finish().await.unwrap(),
        Making::Kept => panic!("the pool `{id}` was there already"),
    }
}

/// Keeps for the pool `pool` of the organisation `org`, to which `bound` is bound, a token whose random bytes are each `byte`, made at the time of the unit that `bound` begins; returns its text, as a request shows it.
pub(super) async fn token(bound: &Bound, org: &str, pool: &str, byte: u8) -> String {
    let token = Token::made(TokenType::Pool, &org.parse().unwrap(), &[byte; 32]);
    let store = access_infrastructure::PostgresStore::new(bound.clone());
    let whose = Bearer::Pool(pool.parse().unwrap());
    let unit = bound.begin().await.unwrap();
    let (unit, _) = store.live(unit, &[]).await.unwrap();
    let unit = store.keep_token(unit, &token.hash(), &whose).await.unwrap();
    unit.finish().await.unwrap();
    token.written().to_owned()
}

/// Returns the path of the call `name` of `local`'s pool `main`.
fn path(name: &str) -> String {
    format!("/v1/orgs/{LOCAL}/pools/main/runner/{name}")
}

/// Returns each of the four calls by its name, in the order in which a runner (of a pool) makes them, with a body of [`RUNNER`]'s that it takes: the `claim` could not read its pool, so that it does not wait.
pub(super) fn calls() -> [(&'static str, String); 4] {
    let mut claim = json!(ClaimCall::samples()[0]);
    claim.as_object_mut().unwrap().remove("attempts");
    [
        ("register", json!(RegisterCall::samples()[0])),
        ("claim", claim),
        ("return", json!(ReturnCall::samples()[0])),
        ("retire", json!(RetireCall::samples()[0])),
    ]
    .map(|(name, mut body)| {
        body["runner"] = json!(RUNNER);
        (name, body.to_string())
    })
}

/// Makes each of the four calls of `local`'s pool `main` at `listen`, showing `shown`, and returns the status and the JSON that each answers.
pub(super) fn at_each(listen: SocketAddr, shown: Option<&str>) -> [(u16, Value); 4] {
    let headers = shown.map_or_else(Vec::new, |shown| by(shown, None));
    calls().map(|(name, body)| http(listen, "POST", &path(name), &pairs(&headers), &body))
}

/// Returns the status of an answer, and its code where it is a refusal.
pub(super) fn refused((status, answer): &(u16, Value)) -> (u16, &str) {
    let code = answer["error"]["code"].as_str().unwrap_or_default();
    (*status, code)
}

/// The endpoints of a pool's runner are opened by a live token of that pool alone, and such a token opens no other endpoint.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, and the card 1 is created; the pools `main` and `other` are made there, each with a live token, and `main` with one that has ended; the organisation `beta` is made, with a pool `main` and a live token of it. The four calls of `local`'s pool `main` are made with no token, by the first token of `local`, which is a laptop's, by `main`'s that has ended, by `other`'s, by that of `beta`'s `main`, and by `main`'s own. Then `main`'s own token creates a card, comments on the card 1, reads it, and reads the settings. Last, `local` is marked removed by hand, and the four calls are made by `main`'s own token again.
///
/// Expected behavior:
/// - the calls of the first two are 401 `not_signed_in`, of the third 401 `token_ended`, of the fourth 404 `no_pool`, and of the fifth 404 `no_organisation`, each a refusal that the calls' contract admits;
/// - `main`'s own are answered 200, each as the contract defines its call's answer;
/// - `main`'s token is 401 `not_signed_in` at each of the four other endpoints, and at its own once `local` is removed.
#[tokio::test]
async fn a_pools_own_token_alone_opens_its_endpoints_and_opens_no_other() {
    let test = fresh().await;
    let policy = folder("endpoints runners", "OPS", "grace@example.com");
    let server = served(&test, &policy, "runners", &[]);
    let (listen, laptop) = (server.listen, server.token.clone());
    create(listen, &laptop, "create-1", CARD, "fo", "Export the log");
    let bound = local(&test);
    pool(&bound, "main").await;
    pool(&bound, "other").await;
    let own = token(&bound, LOCAL, "main", 1).await;
    let others = token(&bound, LOCAL, "other", 2).await;
    let ended = token(&local(&test).fixed(LONG_AGO), LOCAL, "main", 3).await;
    beta(&test, &policy).await;
    let bound = access_infrastructure::bound(test.database().clone(), &BETA.parse().unwrap());
    pool(&bound, "main").await;
    let theirs = token(&bound, BETA, "main", 4).await;

    let shown = [
        None,
        Some(&laptop),
        Some(&ended),
        Some(&others),
        Some(&theirs),
    ];
    let turned_away = shown.map(|shown| at_each(listen, shown.map(String::as_str)));
    let answers = at_each(listen, Some(&own));
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    let elsewhere = [
        create(listen, &own, "create-2", CARD, "fo", "By a pool"),
        http(
            listen,
            "POST",
            &format!("{}/{CARD}/comment", cards_of(LOCAL)),
            &pairs(&by(&own, Some("comment-1"))),
            &comment.to_string(),
        ),
        read(listen, &own, CARD),
        settings_of(LOCAL, listen, &own),
    ];
    test.kept("UPDATE organisations SET removed = made WHERE id = 'local'")
        .await
        .unwrap();
    let removed = at_each(listen, Some(&own));
    drop(server);
    test.remove().await.unwrap();

    let expected = [
        (401, "not_signed_in"),
        (401, "not_signed_in"),
        (401, "token_ended"),
        (404, "no_pool"),
        (404, "no_organisation"),
    ];
    for (answers, expected) in turned_away.iter().zip(expected) {
        assert_eq!(answers.each_ref().map(refused), [expected; 4]);
        for (_, answer) in answers {
            assert!(defined(POOL_RUNNER, "Refused", answer), "{answer}");
        }
    }
    let names = [
        "RegisterAnswered",
        "ClaimAnswered",
        "ReturnAnswered",
        "RetireAnswered",
    ];
    for ((status, answer), name) in answers.iter().zip(names) {
        assert_eq!(*status, 200, "{answer}");
        assert!(defined(POOL_RUNNER, name, answer), "{name}: {answer}");
    }
    let signed_out = [(401, "not_signed_in"); 4];
    assert_eq!(elsewhere.each_ref().map(refused), signed_out);
    assert_eq!(removed.each_ref().map(refused), signed_out);
}

/// A `claim` that waits is answered as the program is told to stop, so that a stop waits for no pool's runner (of a pool), and the runner makes the call again of the program that comes after.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, with a pool `main` and its live token, and a runner registers. It then claims, saying that the pool holds nothing and that it waits 30 seconds, and sends the call's body once the program asks for it, so that the call is being answered; then the program is told to stop.
///
/// Expected behavior:
/// - the call is answered 200, that there is nothing to start and nothing to remove, before its 30 seconds passed, and before the 10 for which a stop waits, which a call cut off then would get no answer in;
/// - the program exits 0.
#[tokio::test]
async fn a_claim_that_waits_is_answered_as_the_program_stops() {
    let test = fresh().await;
    let policy = folder("endpoints stopping", "OPS", "grace@example.com");
    let server = served(&test, &policy, "stopping", &[]);
    let bound = local(&test);
    pool(&bound, "main").await;
    let own = token(&bound, LOCAL, "main", 1).await;
    let signed = by(&own, None);
    let [(register, body), ..] = calls();
    let (registered, _) = http(
        server.listen,
        "POST",
        &path(register),
        &pairs(&signed),
        &body,
    );
    let mut claim = json!(ClaimCall::samples()[0]);
    claim["runner"] = json!(RUNNER);
    claim["attempts"] = json!([]);
    claim["wait_s"] = json!(30);
    let claim = claim.to_string();

    let mut stream = TcpStream::connect(server.listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    write!(
        stream,
        "POST {} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nAuthorization: Bearer {own}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nExpect: 100-continue\r\n\r\n",
        path("claim"),
        claim.len()
    )
    .unwrap();
    let mut answers = BufReader::new(stream.try_clone().unwrap());
    let mut asked_for = String::new();
    answers.read_line(&mut asked_for).unwrap();
    answers.read_line(&mut String::new()).unwrap();
    stream.write_all(claim.as_bytes()).unwrap();
    signalled(&server.running, "TERM");
    let mut answer = String::new();
    answers.read_to_string(&mut answer).unwrap();
    let (exit, _) = stopped(server.running, "TERM");
    test.remove().await.unwrap();

    assert_eq!(registered, 200);
    assert_eq!(asked_for, "HTTP/1.1 100 Continue\r\n");
    let (status, answer) = parsed(&answer);
    assert_eq!(
        (status, &answer["result"]),
        (200, &json!({ "claims": [], "stopped": [], "lapsed": [] })),
        "{answer}"
    );
    assert_eq!(exit, Some(0));
}

/// A path near a pool's endpoints that none of them holds, and a method that one does not take, are answered as every path that no endpoint holds is, with the endpoints to use instead, whatever token is shown.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; then are sent, with no token: a `GET` of the address of `claim`; a call `frobnicate` of the pool `main`; and a `POST` to the path of the program's health.
///
/// Expected behavior:
/// - each is 422 `bad_request`, that no endpoint answers it, by its method and its path, with one fix, which names each address of the table.
#[tokio::test]
async fn a_path_near_a_pools_endpoints_that_none_holds_is_answered_as_any_other() {
    let test = fresh().await;
    let policy = folder("endpoints nowhere", "OPS", "grace@example.com");
    let server = served(&test, &policy, "nowhere", &[]);
    let asks = [
        ("GET", path("claim")),
        ("POST", path("frobnicate")),
        ("POST", "/healthz".to_owned()),
    ];

    let answers = asks
        .each_ref()
        .map(|(method, path)| http(server.listen, method, path, &[], ""));
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), (method, path)) in answers.iter().zip(&asks) {
        assert_eq!(*status, 422, "{answer}");
        assert_eq!(
            *answer,
            json!({
                "ok": false,
                "command": format!("{method} {path}"),
                "error": {
                    "code": "bad_request",
                    "class": "invalid",
                    "message": format!("No endpoint answers `{method} {path}`."),
                    "retryable": false,
                },
                "fix": ENDPOINTS,
                "next_actions": [],
            })
        );
    }
}
