// SPDX-License-Identifier: Apache-2.0
//! A work order that the built program's own engine offers and signs, as a runner that was given a key judges it. Everywhere else, a test offers the attempt by hand, and signs its order by a key of its own.

use std::sync::Arc;

use runner::testing::{LauncherInMemory, ProgramOfAPool};
use runner::{Launcher as _, Orders, Runner, Unstarted};
use wire::Open;
use wire::access::Kind;
use wire::flow::{HandedClaim, WhyNeverStarted};

use super::called::{POOL, runner_of};
use super::signing::EnginesKey;
use crate::calls::attempts::claimed;
use crate::calls::{CARD, create, served};
use crate::endpoints::runners::{pool, token};
use crate::policy::folder;
use crate::serve::{LOCAL, beating, engine_of, fresh, local, order_signing_key, signing_key};

/// What the engine of `serve` offers is signed by the key of the file that its own line names, so that a runner which holds the public half of that key starts it, and one that holds another key's starts nothing.
///
/// Scenario: `serve` runs the front and the engine on a test database, each a program of its own with the key of its own file. There are the organisation `local`, its pool `main` and a live token of that pool, kept by hand; and a person creates a card. The engine offers the card's first turn by itself, and a runner registers and claims it over HTTP. Two runners are each handed that claim: one that was given the key of the engine's file, and one that was given the front's.
///
/// Expected behavior:
/// - the claim is of an investigation of the card that was created;
/// - the first runner starts it, and the second starts nothing, for a wrong signature.
#[tokio::test]
async fn a_runner_starts_what_the_engine_signed_by_the_key_of_its_own_file() {
    let test = fresh().await;
    let policy = folder("own key", "OPS", "grace@example.com");
    let server = served(&test, &policy, "own key", &[]);
    let bound = local(&test);
    pool(&bound, POOL).await;
    let own = token(&bound, LOCAL, POOL, 1).await;
    let created = create(
        server.listen,
        &server.token,
        "create-1",
        CARD,
        "fo",
        "Export the log",
    );
    assert_eq!(created.0, 200, "{created:?}");
    let engine = beating(&mut engine_of(&test));

    let claim = claimed(server.listen, LOCAL, &own);
    drop((server, engine));
    test.remove().await.unwrap();

    let claim: HandedClaim = serde_json::from_value(claim).unwrap();
    let order = claim.work_order.read().unwrap();
    assert_eq!(order.card, CARD.parse().unwrap());
    assert_eq!(order.kind, Open::Known(Kind::Investigate));
    let judged = [order_signing_key(), signing_key()].map(|key| {
        let runner = Runner {
            orders: Orders::SignedBy(Arc::new(EnginesKey::of(key))),
            ..runner_of("runner-1", "1a2b3c4", POOL)
        };
        let program = ProgramOfAPool::new(runner.id.clone());
        program.offer(claim.clone());
        let launcher = LauncherInMemory::default();
        let outcome = runner.round(&program, &launcher, || order.not_after);
        (launcher.held().unwrap().len(), outcome.unstarted)
    });
    let refused = Unstarted {
        attempt: claim.attempt_ref(),
        why: WhyNeverStarted::WrongSignature,
    };
    assert_eq!(judged, [(1, vec![]), (0, vec![refused])]);
}
