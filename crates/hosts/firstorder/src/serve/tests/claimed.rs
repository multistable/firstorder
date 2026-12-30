// SPDX-License-Identifier: Apache-2.0
//! A claim answered by the program's own calls and signed by its own keys, whose token flow's check then knows, and whose work order the public half of the engine's key is enough to check: the one test that joins them, which each write a token's text and an order's for itself everywhere else.

use board_ports::Store as _;
use flow_application::{
    Attempts as _, Making, NoAttempt, Offering, Pool, PoolCalls as _, Proof, Slots, Store as _,
    attempt_of, hold_lease, make_pool, offer,
};
use flow_infrastructure::{PostgresAttempts, PostgresCell, PostgresPools};
use pg::{Bound, TestDatabase};
use serde_json::json;
use tokio::sync::watch;
use wire::access::{Signature, Signatures as _};
use wire::flow::{ClaimAnswer, ClaimCall, RegisterCall, SignedOrder, WorkOrder};
use wire::{Sample as _, Time};

use super::super::pools::calls;
use super::super::signing::Keys;
use super::super::signing::tests::Folder;
use super::fresh;

/// 1 January 2027, 00:00:00 UTC, in microseconds since the Unix epoch: the time of each unit of the test's.
const NOW: i64 = 1_798_761_600_000_000;

/// Returns the instant that `text` writes.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Makes the pool that `order` is for on `bound`, with one slot of each kind of session, and offers it `order`'s attempt, in a unit fenced for a lease that it claims on `test`, with the signature by `engine` of the text that the store keeps of the order, which it returns.
async fn offered(
    test: &TestDatabase,
    bound: &Bound,
    order: &WorkOrder,
    engine: &Keys,
) -> SignedOrder {
    let pool = Pool {
        id: order.pool.clone(),
        slots: Slots {
            build: 1,
            investigate: 1,
        },
        proof: Proof::PoolToken,
    };
    let board = board_infrastructure::PostgresStore::new(bound.clone());
    let unit = board.begin().await.unwrap();
    match make_pool(&PostgresPools::new(bound.clone()), unit, &pool)
        .await
        .unwrap()
    {
        Making::Made(unit, _) => board.finish(unit).await.unwrap(),
        Making::Kept => panic!("the pool was there already"),
    }
    let cell = PostgresCell::new(test.database().clone());
    let lease = hold_lease(&cell, None).await.unwrap().unwrap();
    let attempts = PostgresAttempts::new(bound.clone());
    let flow = flow_infrastructure::PostgresStore::new(bound.clone());
    let unit = board.begin().await.unwrap();
    let (unit, _) = board.lock(unit, order.card).await.unwrap();
    let (unit, _) = attempts.lock_attempts(unit, order.card).await.unwrap();
    let unit = flow.fence(unit, lease.number).await.unwrap();
    let unit = match offer(&board, &attempts, unit, order).await.unwrap() {
        Offering::Offered(unit) => unit,
        Offering::Stands => panic!("an attempt of the turn stood already"),
    };
    let (unit, kept) = attempts.offer_of(unit, order.card).await.unwrap();
    let written = kept.unwrap().text;
    let signature = engine.sign(written.as_bytes()).await.unwrap();
    let signed = SignedOrder::new(written, engine.signing_key(), &signature);
    let unit = attempts.keep_signature(unit, order.attempt_ref(), &signed);
    board.finish(unit.await.unwrap()).await.unwrap();
    signed
}

/// The token of a claim that the program's own calls answered, signed by the key of the file that a front reads, is known by that key and by no other; and the claim hands the work order as the engine signed it, by the key of a file that the engine reads, which the front's does not know.
///
/// Scenario: a pool of `local` is made on an empty test database, and an attempt of a build's session is offered to it, its order signed by the key of an engine's file; its runner registers and claims, each by the calls that the program mounts, whose keys a file holds and whose store's time is midnight. The claim's token is checked at the address of `local`: by the keys of a program that read the same file again, a second before thirty minutes from the claim, and at them; and by those of a program that read another file. The order's signature is checked by the engine's keys, by keys that hold nothing of the engine's but its public half, and by the front's.
///
/// Expected behavior:
/// - the claim hands the one attempt that was offered, with the text and the signature that the engine kept beside it;
/// - that signature holds of that text by the engine's key and by its public half, and not by the front's;
/// - the first check answers that attempt, by its card, its turn and its number, with the kind of its session and the token's end, half past midnight; the second that it has ended;
/// - the third answers that it is not signed.
#[tokio::test]
async fn a_claims_token_is_known_by_the_key_that_the_program_signed_it_by() {
    let test = fresh().await;
    let organisation = crate::database::local_id().ok().unwrap();
    let bound = access_infrastructure::bound(test.database().clone(), &organisation).fixed(NOW);
    let mut order = WorkOrder::samples().remove(0);
    order.org = organisation.clone();
    order.pool = "main".parse().unwrap();
    let folder = Folder::new("claimed");
    let [engines, engines_public] = folder.key("engine");
    let engine = Keys::read_engines(&engines).unwrap();
    let signed = offered(&test, &bound, &order, &engine).await;
    let [key, another] = ["own", "other"].map(|name| folder.key(name)[0].clone());
    let (_running, stop) = watch::channel(());
    let keys = Keys::read(&key, None).unwrap();
    let program = calls(&organisation, bound, keys, stop);

    let (runner, version, build) = ("runner-1", "1.2.3", "1a2b3c4");
    let register = RegisterCall {
        runner: runner.parse().unwrap(),
        version: version.parse().unwrap(),
        build: build.parse().unwrap(),
    };
    let claim = json!({
        "runner": runner, "version": version, "build": build, "attempts": [], "wait_s": 1,
    });
    let claim: ClaimCall = serde_json::from_value(claim).unwrap();
    let registered = program.register(&order.pool, register).await.unwrap();
    let answer = program.claim(&order.pool, &claim).await.unwrap();
    test.remove().await.unwrap();

    assert!(registered.is_some());
    let handed = match answer {
        Some(ClaimAnswer::Claims(handed)) => handed,
        answer @ (Some(ClaimAnswer::NotActive(_)) | None) => panic!("no claims: {answer:?}"),
    };
    assert_eq!(handed.claims.len(), 1);
    assert_eq!(handed.claims[0].signed_order, Some(signed.clone()));
    let checking = Keys::read(&another, Some(&engines_public)).unwrap();
    let front = Keys::read(&key, None).unwrap();
    let signature = Signature::read(&signed.signature).unwrap();
    let held = [&engine, &checking, &front]
        .map(|keys| keys.holds(engine.signing_key(), signed.text.as_bytes(), &signature));
    assert_eq!(held, [true, true, false]);
    let token = json!(handed.claims[0].attempt_token);
    let checked = [
        (&key, "2027-01-01T00:29:59Z"),
        (&key, "2027-01-01T00:30:00Z"),
        (&another, "2027-01-01T00:29:59Z"),
    ]
    .map(|(key, at)| {
        let keys = Keys::read(key, None).unwrap();
        attempt_of("local", token.as_str(), time(at), &keys).map(|bearer| json!(bearer))
    });
    let says = json!({
        "card": order.card,
        "turn": order.turn,
        "attempt": order.attempt,
        "kind": "build",
        "ends": "2027-01-01T00:30:00Z",
    });
    assert_eq!(
        checked,
        [Ok(says), Err(NoAttempt::Ended), Err(NoAttempt::NotSigned)]
    );
}
