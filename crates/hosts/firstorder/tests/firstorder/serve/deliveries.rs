// SPDX-License-Identifier: Apache-2.0
//! What the built program's front makes of a delivery of the forge's app: it serves as its own database role, which has to have the rights that keeping one takes, with the secret from the file that `--delivery-secret` names. What may become of a delivery, and in which order a request is judged, is held in the engine's tests, over the same stores.

use board_application::Inbox as _;
use board_infrastructure::PostgresStore;
use board_ports::ArrivalKind;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::Open;

use super::keys::with_no_secret;
use super::{LOOPBACK, VARIABLE, fresh, local, started, stopped, stopped_with_errors};
use crate::calls::{http, pairs, served};
use crate::handed::address_as;
use crate::logged::logged;
use crate::organisations::migrated;
use crate::policy::folder;
use crate::signed::{Header, heading, signature};

/// The path at which the app at GitHub sends its deliveries.
const GITHUB: &str = "/v1/deliveries/github";

/// Keeps the route of the installation 1 of the app at GitHub, which is `local`'s, by hand as nothing binds one yet.
const ROUTED: &str =
    "INSERT INTO routes (app, installation, organisation) VALUES ('github', '1', 'local')";

/// Returns the body that says that a pull was commented on, for the installation (of the forge's app) that the forge numbers `installation`, with the fields that the program reads.
fn comment(installation: u64) -> String {
    json!({
        "action": "created",
        "issue": {"number": 1, "pull_request": {"url": "https://example.com/1"}},
        "repository": {"full_name": "ada/engine"},
        "sender": {"login": "ada", "type": "User"},
        "installation": {"id": installation},
    })
    .to_string()
}

/// Returns the kind and the body of each arrival that `local`'s inbox on `test` holds, in order.
async fn inbox(test: &TestDatabase) -> Vec<(Open<ArrivalKind>, String)> {
    let bound = local(test);
    let board = PostgresStore::new(bound.clone());
    let (mut unit, mut past, mut held) = (bound.begin().await.unwrap(), None, Vec::new());
    loop {
        let (after, arrival) = board.next_arrival(unit, past).await.unwrap();
        let Some(arrival) = arrival else {
            return held;
        };
        (unit, past) = (after, Some(arrival.number));
        held.push((arrival.kind, arrival.body));
    }
}

/// The front keeps the forge's delivery in the inbox of the organisation whose installation (of the forge's app) it names, by the rights of its own database role; and says on its log, at the level that is the default, only that a delivery that the forge signed did not read.
///
/// Scenario: a front whose secret's file ends with one line feed after the secret serves `local`, which has the installation 1. It is sent a comment on a pull for that installation, and the same again; one for the installation 2, which no organisation has; the first with no signature; one whose signature is by the secret with that line feed; and one of no JSON, which is signed.
///
/// Expected behavior:
/// - the first two are 200 `kept`; the third is 503 `no_route`; the fourth and the fifth are 401 `not_signed_in`; and the last is 200 `unreadable`;
/// - the inbox of `local` holds the comment once, as it was sent;
/// - standard error holds one line, at `warn`: that a delivery was unreadable, with no organisation and nothing of what it holds.
#[tokio::test]
async fn the_front_keeps_the_forges_delivery_for_the_organisation_of_its_installation() {
    let test = fresh().await;
    let policy = folder("serve deliveries", "OPS", "grace@example.com");
    let server = served(&test, &policy, "deliveries", &[]);
    test.kept(ROUTED).await.unwrap();
    let (body, elsewhere) = (comment(1), comment(2));
    let signed = heading("a", "issue_comment", &body);
    let unsigned = signed[..2].to_vec();
    let mut ended = unsigned.clone();
    ended.push(signature(&format!("{}\n", crate::signed::SHARED), &body));
    let sent: [(Vec<Header>, &str); 6] = [
        (signed.clone(), &body),
        (signed, &body),
        (heading("b", "issue_comment", &elsewhere), &elsewhere),
        (unsigned, &body),
        (ended, &body),
        (heading("c", "issue_comment", "no JSON"), "no JSON"),
    ];

    let answers = sent.map(|(headers, body)| {
        let (status, answer) = http(server.listen, "POST", GITHUB, &pairs(&headers), body);
        let word = answer.pointer("/result/outcome");
        let word = word.or_else(|| answer.pointer("/error/code"));
        (status, word.and_then(Value::as_str).unwrap().to_owned())
    });
    let held = inbox(&test).await;
    let (exit, answer, errors) = stopped_with_errors(server.running, "TERM");
    test.remove().await.unwrap();

    let expected = [
        (200, "kept"),
        (200, "kept"),
        (503, "no_route"),
        (401, "not_signed_in"),
        (401, "not_signed_in"),
        (200, "unreadable"),
    ];
    assert_eq!(
        answers,
        expected.map(|(status, word)| (status, word.to_owned()))
    );
    assert_eq!(held.len(), 1, "{held:?}");
    let (kind, kept) = &held[0];
    assert_eq!(*kind, Open::Known(ArrivalKind::Delivery));
    let kept: Value = serde_json::from_str(kept).unwrap();
    assert_eq!(kept, json!({"event": "issue_comment", "body": body}));
    assert_eq!(exit, Some(0), "{answer}");
    let errors: Vec<Value> = errors.iter().map(|line| logged(line)).collect();
    let told = json!({
        "level": "WARN",
        "event": "landing.delivery",
        "outcome": "unreadable",
        "target": "firstorder_landing_api::answer",
    });
    assert_eq!(errors, [told]);
}

/// A front that is given no secret of the forge's app takes no app's deliveries: it answers one as it answers for an app that it does not know, before it reads the body, and serves what it serves besides.
///
/// Scenario: a front is started with no `--delivery-secret`, and is sent a delivery that the forge signed.
///
/// Expected behavior:
/// - it is ready, and answers the delivery 404 `no_object`;
/// - nothing is on its standard error, and it exits 0.
#[tokio::test]
async fn a_front_with_no_secret_takes_no_delivery() {
    let test = fresh().await;
    migrated(&test);
    let mut command = with_no_secret();
    command
        .args(["--listen", LOOPBACK])
        .env(VARIABLE, address_as(&test, TestDatabase::ROLES.callers));
    let (running, listen) = started(&mut command);
    let body = comment(1);

    let ready = super::asked(listen, "/readyz");
    let headers = heading("a", "issue_comment", &body);
    let (status, answer) = http(listen, "POST", GITHUB, &pairs(&headers), &body);
    let (exit, stop) = stopped(running, "TERM");
    test.remove().await.unwrap();

    assert_eq!((ready, status), (200, 404), "{answer}");
    assert_eq!(answer["error"]["code"], "no_object");
    assert_eq!(exit, Some(0), "{stop}");
}
