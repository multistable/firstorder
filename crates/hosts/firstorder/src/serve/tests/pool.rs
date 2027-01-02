// SPDX-License-Identifier: Apache-2.0
//! `pool run` against the program's own front: the one test that joins the two, which the tests of each, in its own place, know by a stand-in for the other.

use std::path::Path;
use std::sync::mpsc;
use std::thread;

use access_application::{Token, TokenType};
use access_ports::suite::keep_pools_token;
use board_ports::ArrivalKind;
use client::Server;
use flow_application::hold_lease;
use flow_infrastructure::{PostgresAttempts, PostgresCell};
use pg::TestDatabase;
use runner::testing::ClusterInMemory;
use runner::{ProgramCalls as _, ProgramOverHttp, Unanswered};
use serde_json::{Value, json};
use tokio::sync::oneshot;
use wire::access::OrganisationId;
use wire::flow::{ClaimAnswer, ClaimCall, NotActive, SignedOrder, WorkOrder};
use wire::{Open, RunnerEnd, Sample as _, Saying};

use super::by_hand::{made, offered, pool, told};
use super::{Folder, QUICK, WAIT, front, heard, nowhere, served};
use crate::database::tests::opener;
use crate::pool::run::tests::{Line, after, ran};
use crate::refused::parts;
use crate::serve::signed;

/// Makes on `test` the organisation `organisation`, its pool `main` and a live token of that pool, and returns the token's text.
async fn a_pools_token(test: &TestDatabase, organisation: &OrganisationId) -> String {
    test.kept("INSERT INTO organisations (id, made) VALUES ('local', now())")
        .await
        .unwrap();
    let bound = access_infrastructure::bound(test.database().clone(), organisation);
    assert!(made(&bound, &pool("main", 1)).await.is_some());
    let token = Token::made(TokenType::Pool, organisation, &[7; 32]);
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let unit = bound.begin().await.unwrap();
    let kept = keep_pools_token(&access, unit, &"main".parse().unwrap(), &token).await;
    kept.unwrap().finish().await.unwrap();
    token.written().to_owned()
}

/// Offers `order`'s attempt on `test`, as an engine does whose key is in the file `key`, and returns the order as it was signed.
async fn offer(test: &TestDatabase, order: &WorkOrder, key: &Path) -> SignedOrder {
    let bound = access_infrastructure::bound(test.database().clone(), &order.org);
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap().unwrap().number;
    let attempts = PostgresAttempts::new(bound.clone());
    let signs = async |text| {
        // It makes a runtime of its own, which no thread of this one's may.
        let key = key.to_owned();
        thread::spawn(move || signed(&key, text)).join().unwrap()
    };
    let signed = offered(&bound, &attempts, lease, order, signs).await;
    signed.unwrap()
}

/// Makes a `claim` of the program at `address` for the pool `main`, by `token`, as the runner `runner`, whose pool holds nothing.
fn claimed(address: &str, token: String, runner: &Value) -> Result<ClaimAnswer, Unanswered> {
    let file = "the pool's file";
    let server = Server::given((address, file), (token, file)).unwrap();
    let claim = json!({
        "runner": runner,
        "version": "1.2.3",
        "build": "1a2b3c4",
        "attempts": [],
        "wait_s": 1,
    });
    let claim: ClaimCall = serde_json::from_value(claim).unwrap();
    ProgramOverHttp::new(server, "main".parse().unwrap()).claim(&claim)
}

/// The program's own front takes a runner from its `register` to its `retire`, hands it the attempt that the engine offered its pool, and knows it as its pool's active one no more once a signal ended it.
///
/// Scenario: a front serves a test database that holds the organisation `local`, its pool `main` with a live token, and an attempt of a build that is offered to it, its order signed by the key of an engine's file. What a line of `pool run` says, with that token and the public half of that key, is run against that front, over a cluster that plays itself, until a signal comes after its first round. Then the same runner makes one `claim` more, by the same token.
///
/// Expected behavior:
/// - it says that it registered for the pool `main` of `local`, and ends well, `retired`;
/// - the attempt's session began once, from the order in the text that the engine signed, and the organisation's inbox was told of one claim;
/// - the last `claim` is answered to retire, as one of a runner that is not active.
#[tokio::test]
async fn the_programs_front_takes_a_runner_from_its_register_to_its_retire() {
    let (test, folder) = (super::fresh().await, Folder::new("pool-front"));
    let organisation = crate::database::local_id().ok().unwrap();
    let token = a_pools_token(&test, &organisation).await;
    let line = Line::new("pool-served", &token);
    let mut order = WorkOrder::samples().remove(0);
    (order.org, order.pool) = (organisation, "main".parse().unwrap());
    let signed = offer(&test, &order, &line.engine).await;

    let cluster = ClusterInMemory::controlled();
    let ((listens, address), (stops, stop)) = (mpsc::channel(), oneshot::channel::<()>());
    // A runner blocks its thread as it calls, so it runs on one of its own, beside the front's.
    let runs = thread::spawn({
        let cluster = cluster.clone();
        move || {
            let address = format!("http://{}", address.recv().unwrap());
            let mut said = Vec::new();
            let ended = ran(
                (&address, line.running("local")),
                &cluster,
                &mut after(1),
                &mut |saying| {
                    said.push(json!(saying));
                    true
                },
            );
            let last = claimed(&address, token, &said[0]["runner"]);
            drop(stops);
            (ended.map_err(|why| parts(&why)), said, last)
        }
    });
    let stopped = tokio::time::timeout(
        WAIT,
        served(
            front(&test, &folder),
            &opener(),
            QUICK,
            |_| Ok((nowhere(), None)),
            || {
                Ok(async {
                    // The runner's thread ended, or nothing will tell of its end any more.
                    let _ = stop.await;
                })
            },
            &mut |line: &Saying| listens.send(heard(line)).is_ok(),
        ),
    )
    .await;
    let (ended, said, last) = runs.join().unwrap();
    let bound = access_infrastructure::bound(test.database().clone(), &order.org);
    let told = told(&bound).await;
    test.remove().await.unwrap();

    assert!(stopped.expect("the front ends").is_ok());
    assert_eq!(ended.unwrap().ended, RunnerEnd::Retired);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        (&said[0]["organisation"], &said[0]["pool"]),
        (&json!("local"), &json!("main"))
    );
    let begun = cluster.begun(order.attempt_ref());
    assert_eq!(begun.len(), 1);
    assert_eq!(begun[0]["order"], signed.text.as_bytes());
    let kinds: Vec<_> = told.into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(kinds, [Open::Known(ArrivalKind::Claimed)]);
    assert_eq!(last, Ok(ClaimAnswer::NotActive(NotActive::default())));
}
