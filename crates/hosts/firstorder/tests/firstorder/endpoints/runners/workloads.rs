// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a pool's runner (of a pool), as `serve` answers them where the pool has no token of ours and its cluster's issuer vouches for its runner: the program is told of a stand-in for that issuer, and each test keeps such a pool on the program's database.

use std::net::SocketAddr;

use access_application::TokenType;
use access_infrastructure::testing::issuer::{DESCRIPTION, Signer, StandIn, answer};
use cli::LOG_VARIABLE;
use flow_application::{Pool, Proof};
use pg::{Bound, TestDatabase};
use serde_json::{Value, json};

use super::{POOL_RUNNER, at_each, defined, refused};
use crate::by_hand;
use crate::calls::clock::now;
use crate::calls::{by, http, made_up_of, pairs, place};
use crate::logged::logged;
use crate::organisations::made_with_token;
use crate::policy::folder;
use crate::running::Running;
use crate::serve::{LOCAL, fresh, front_of, local, started, stopped_with_errors};

/// The subject that the pools of these tests are kept with, as a cluster writes that of a program's account.
const SUBJECT: &str = "system:serviceaccount:turns:runner";

/// The audience of a token for `local`'s pool `main`.
const AUDIENCE: &str = "firstorder:local/pool/main";

/// Makes `local` on `test`, which is empty, for the test `name`, and serves on it with each of `issuers` as one of pools, its log at `info`.
fn told_of(test: &TestDatabase, name: &str, issuers: &[&StandIn]) -> (Running, SocketAddr) {
    let policy = folder(name, "OPS", "grace@example.com");
    made_with_token(test, &policy, &place(name).join("credentials.toml"));
    let mut command = front_of(test);
    command.env(LOG_VARIABLE, "info");
    for issuer in issuers {
        command.args(["--pool-issuer", &issuer.address()]);
    }
    started(&mut command)
}

/// Makes the pool `id` of `local`, which `bound` is bound to, kept with the issuer `issuer` and with [`SUBJECT`].
async fn kept_with(bound: &Bound, id: &str, issuer: &str) {
    let proof = Proof::Issued {
        issuer: issuer.to_owned(),
        subject: SUBJECT.to_owned(),
    };
    let pool = Pool {
        proof,
        ..by_hand::pool(id, 1)
    };
    by_hand::made(bound, &pool).await.unwrap();
}

/// Returns each log line of a pool that was not proven among `errors`, by its level, its pool and its code.
fn unproven(errors: &[String]) -> Vec<[Value; 3]> {
    errors
        .iter()
        .map(|line| logged(line))
        .filter(|line| line["event"] == "flow.pool_proof")
        .map(|line| ["level", "pool", "code"].map(|name| line[name].clone()))
        .collect()
}

/// Returns the first line of `errors`, whatever its event, that holds [`SUBJECT`] or a part of one of `tokens`; none where no line does.
fn holds<'a>(errors: &'a [String], tokens: &[String]) -> Option<&'a String> {
    let parts = tokens.iter().flat_map(|token| token.split('.'));
    let hidden: Vec<&str> = parts.chain([SUBJECT]).collect();
    errors
        .iter()
        .find(|line| hidden.iter().any(|hidden| line.contains(hidden)))
}

/// A pool's runner calls by the token that the pool's own cluster signs for it, for that pool alone, with no secret of ours; and any other text of that form opens nothing, by the one refusal of a token that nobody made.
///
/// Scenario: the program serves the organisation `local` and is told of two issuers of pools, each a cluster that signs nobody in. The pool `main` is kept with the first and with one subject, and the pool `stray` with an issuer that the program is not told of. The four calls of `main` show a token that its issuer signs for its subject and its audience. Then they show each of these: a pool token that nobody made; a token of the second issuer; one of another subject; one for the audience of `local`'s pool `other`; one for that of the pool `main` of `beta`; one for its own audience and another beside; one that ended; one that lives for an hour and one second; one whose signature another key made under the first's id; and one of a key that the issuer does not publish. Last, a runner of `stray` registers by a token that names its issuer. Then the program is told to stop.
///
/// Expected behavior:
/// - the calls by the right token are answered 200, each as the contract defines its call's answer;
/// - each other is refused `not_signed_in`, 401, by the same answer as the one of a pool token that nobody made, which the contract admits;
/// - the second issuer was asked nothing;
/// - of all that, the program's log holds one line, at `info`, for each call that showed a text of that form and was refused, which says the case: of the call of `stray`, that its issuer is one that the program's line does not name;
/// - no line of that log, of whatever event, holds a part of any of these texts, the right token's among them, or the subject.
#[tokio::test]
async fn a_pool_calls_by_the_token_that_its_cluster_signs_for_it_and_by_no_other() {
    let test = fresh().await;
    let (signer, others) = (Signer::new("one"), Signer::new("one"));
    let own = StandIn::of_a_cluster(&signer).await;
    let second = StandIn::of_a_cluster(&others).await;
    let (running, listen) = told_of(&test, "endpoints workloads", &[&own, &second]);
    let bound = local(&test);
    kept_with(&bound, "main", &own.address()).await;
    kept_with(&bound, "stray", "https://unnamed.test").await;
    let now = now(&bound).await;
    let right = own.workload(SUBJECT, AUDIENCE, now);
    let with = |name: &str, value: Value| {
        let mut claims = right.clone();
        claims[name] = value;
        signer.token(&claims)
    };

    let proving = signer.token(&right);
    let answers = at_each(listen, Some(&proving));
    let shown = [
        made_up_of(TokenType::Pool, LOCAL),
        others.token(&second.workload(SUBJECT, AUDIENCE, now)),
        with("sub", json!("system:serviceaccount:turns:other")),
        with("aud", json!(["firstorder:local/pool/other"])),
        with("aud", json!(["firstorder:beta/pool/main"])),
        with("aud", json!([AUDIENCE, "https://kubernetes.default.svc"])),
        signer.token(&own.workload(SUBJECT, AUDIENCE, now - 3600)),
        with("exp", json!(now + 3601)),
        others.token(&right),
        Signer::new("two").token(&right),
    ];
    let turned_away = shown.each_ref().map(|shown| at_each(listen, Some(shown)));
    let of_stray = with("iss", json!("https://unnamed.test"));
    let [(_, body), ..] = super::calls();
    let stray = http(
        listen,
        "POST",
        &format!("/v1/orgs/{LOCAL}/pools/stray/runner/register"),
        &pairs(&by(&of_stray, None)),
        &body,
    );
    let (exit, _, errors) = stopped_with_errors(running, "TERM");
    let asked = second.times(DESCRIPTION).await;
    test.remove().await.unwrap();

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
    let [unmade, wrong @ ..] = &turned_away;
    assert_eq!(unmade.each_ref().map(refused), [(401, "not_signed_in"); 4]);
    for (nth, answers) in wrong.iter().enumerate() {
        assert_eq!(answers, unmade, "the token {nth}");
    }
    for (_, answer) in unmade {
        assert!(defined(POOL_RUNNER, "Refused", answer), "{answer}");
    }
    assert_eq!(refused(&stray), (401, "not_signed_in"));
    assert_eq!((exit, asked), (Some(0), 0));
    let codes = [
        "token_issuer",
        "token_subject",
        "token_audience",
        "token_audience",
        "token_audience",
        "token_ended",
        "token_lasting",
        "token_signature",
        "token_unknown_key",
    ];
    let of_main = codes.map(|code| [["INFO", "main", code]; 4]);
    let told = of_main.as_flattened().iter();
    let told: Vec<[Value; 3]> = told
        .chain([&["INFO", "stray", "issuer_not_named"]])
        .map(|line| line.map(Value::from))
        .collect();
    assert_eq!(unproven(&errors), told);
    let tokens = [vec![proving, of_stray], shown.to_vec()].concat();
    assert_eq!(holds(&errors, &tokens), None);
}

/// Where a pool's cluster does not answer, its runner is told to call again, and of no token, so that it ends nothing; and its calls are answered once the cluster is there again.
///
/// Scenario: the program serves the organisation `local` and is told of one issuer of pools, which cannot answer when it is asked what it is, and with which the pool `main` is kept. The four calls of `main` show a token that the issuer signs for it; then the issuer answers again, and they are made again. Then the program is told to stop.
///
/// Expected behavior:
/// - each of the first four is 503 `away`, which may be tried again, and which the contract admits;
/// - each of the others is 200;
/// - the program's log holds one line for each of the first four, at `warn`, that the issuer was not reached, and no line holds a part of the token or the subject.
#[tokio::test]
async fn a_pool_whose_clusters_issuer_is_away_is_told_to_call_again() {
    let test = fresh().await;
    let signer = Signer::new("one");
    let cluster = StandIn::of_a_cluster(&signer).await;
    let (running, listen) = told_of(&test, "endpoints cluster away", &[&cluster]);
    let bound = local(&test);
    kept_with(&bound, "main", &cluster.address()).await;
    let token = signer.token(&cluster.workload(SUBJECT, AUDIENCE, now(&bound).await));

    cluster.answers(DESCRIPTION, answer(503, &json!({})));
    let away = at_each(listen, Some(&token));
    cluster.vouches();
    let back = at_each(listen, Some(&token));
    let (exit, _, errors) = stopped_with_errors(running, "TERM");
    test.remove().await.unwrap();

    assert_eq!(away.each_ref().map(refused), [(503, "away"); 4]);
    for (_, answer) in &away {
        assert!(defined(POOL_RUNNER, "Refused", answer), "{answer}");
        assert_eq!(answer["error"]["retryable"], true, "{answer}");
    }
    assert_eq!(back.map(|(status, _)| status), [200; 4]);
    assert_eq!(exit, Some(0));
    let unreachable = ["WARN", "main", "issuer_unreachable"].map(Value::from);
    assert_eq!(unproven(&errors), vec![unreachable; 4]);
    assert_eq!(holds(&errors, &[token]), None);
}
