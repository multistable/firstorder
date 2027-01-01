// SPDX-License-Identifier: Apache-2.0
//! How long a `claim` that is answered whole waits, by a clock of the test's own, and what it is handed then.

use access_domain::{Bearer, Token, TokenEnding, TokenType};
use access_ports::Store as _;
use board_infrastructure::PostgresStore as BoardStore;
use board_ports::Store as _;
use flow_application::{NoBearer, Pausing, PoolCalls as _, pause};
use wire::board::ActorId;
use wire::flow::{AttemptRef, ClaimAnswer, Claims, NotActive};

use super::super::{LAPSE, stopped};
use super::{
    Given, Meanwhile, POOL, answered, begun, calls, claimed, claiming, handing, hands, inbox,
    offered, order,
};

/// Returns the answer that hands nothing, and says that `stopped` and `lapsed` are to be removed.
fn removes(stopped: &[AttemptRef], lapsed: &[AttemptRef]) -> ClaimAnswer {
    ClaimAnswer::Claims(Claims {
        claims: Vec::new(),
        stopped: stopped.to_vec(),
        lapsed: lapsed.to_vec(),
    })
}

/// Has a pool of 1 slot claim an attempt, and then makes one call twice, which names the attempt and waits 4 seconds, as the second of which `comes` comes. Returns the attempt, and what each of the two was answered, with how many seconds had passed by then.
async fn told_next(comes: Meanwhile) -> (AttemptRef, [(ClaimAnswer, u32); 2]) {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given {
        meanwhile: Some((2, comes)),
        ..Given::new(&both, lease)
    };
    let taken = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    assert_eq!(taken, Ok(Some(hands(vec![handing(&first, 1)]))));
    let call = claiming("one", Some(&[first.attempt_ref()]), 4);
    let told = answered(&both, &given, &call).await.unwrap().unwrap();
    let told = (told, given.waited());
    let next = answered(&both, &given, &call).await.unwrap().unwrap();
    let next = (next, given.waited());
    both.remove().await;
    (first.attempt_ref(), [told, next])
}

/// A `claim` that is handed nothing waits, and is handed an offer (of an attempt) that comes meanwhile, at the second at which it comes.
///
/// Scenario: a call that waits 30 seconds finds no offer, and one is made as its third second passes.
///
/// Expected behavior:
/// - the call hands the attempt, once 3 seconds passed;
/// - the inbox holds that it was claimed.
#[tokio::test]
async fn a_claim_that_waits_is_handed_an_offer_that_comes_meanwhile() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    let given = Given {
        meanwhile: Some((3, Meanwhile::Offered(1))),
        ..Given::new(&both, lease)
    };

    let answer = answered(&both, &given, &claiming("one", Some(&[]), 30)).await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    both.remove().await;

    assert_eq!(answer, Ok(Some(hands(vec![handing(&first, 1)]))));
    assert_eq!(waited, 3);
    assert_eq!(held, [claimed(&first)]);
}

/// A `claim` that waits is judged again with the attempts that it named, so that none of them is taken for gone.
///
/// Scenario: a pool of 2 slots claims an attempt. A call that names it waits 30 seconds, and another attempt is offered as its third second passes.
///
/// Expected behavior:
/// - the call hands the second attempt alone, once 3 seconds passed;
/// - the inbox holds that each was claimed, and that none is gone.
#[tokio::test]
async fn a_claim_that_waits_is_judged_again_with_what_it_named() {
    let (both, lease) = begun(2).await;
    let [first, second] = [1, 2].map(|n| order(&both, n, 1));
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given {
        meanwhile: Some((3, Meanwhile::Offered(2))),
        ..Given::new(&both, lease)
    };

    let taken = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let names = [first.attempt_ref()];
    let answer = answered(&both, &given, &claiming("one", Some(&names), 30)).await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    both.remove().await;

    assert_eq!(taken, Ok(Some(hands(vec![handing(&first, 1)]))));
    assert_eq!(answer, Ok(Some(hands(vec![handing(&second, 2)]))));
    assert_eq!(waited, 3);
    assert_eq!(held, [claimed(&first), claimed(&second)]);
}

/// A `claim` that waits reads its pool's token again before it is judged again: where that was ended meanwhile, it is handed nothing, and is answered as a call that shows an ended token is.
///
/// Scenario: the pool `main` has a token, by the database's clock. A call that showed it waits 30 seconds, and finds no offer; as its third second passes the token is ended, and an attempt is offered.
///
/// Expected behavior:
/// - the call is answered that the token was ended before its time, once 3 seconds passed;
/// - the inbox holds nothing, so that the pool has claimed nothing.
#[tokio::test]
async fn a_claim_that_waits_claims_nothing_once_its_pools_token_was_ended() {
    let (both, lease) = begun(1).await;
    let main = POOL.parse().unwrap();
    let token = Token::made(TokenType::Pool, &both.organisation, &[7; 32]);
    let (board, access) = (BoardStore::new(both.bound()), both.access());
    let unit = board.begin().await.unwrap();
    let unit = access.lock_tokens(unit).await.unwrap();
    let whose = Bearer::Pool(POOL.parse().unwrap());
    let (unit, id) = access
        .keep_token(unit, &token.hash(), &whose)
        .await
        .unwrap();
    board.finish(unit).await.unwrap();
    let given = Given {
        meanwhile: Some((3, Meanwhile::TokenEnded(id))),
        ..Given::new(&both, lease)
    };

    let call = claiming("one", Some(&[]), 30);
    let answer = calls(&both, 6, &given)
        .claim(&main, Some(&token), &call)
        .await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    both.remove().await;

    assert!(
        matches!(
            answer,
            Ok(Err(NoBearer::Ended(TokenEnding::EndedSooner(_))))
        ),
        "{answer:?}"
    );
    assert_eq!(waited, 3);
    assert_eq!(held, []);
}

/// A stop that comes while a `claim` waits has it judged no sooner, and is told at its pool's next call.
///
/// Scenario: a call that names the pool's one claimed attempt waits 4 seconds, and the attempt is stopped as the second of them passes. The call is then made again.
///
/// Expected behavior:
/// - the first is answered nothing, once 4 seconds passed;
/// - the second is told at once that the attempt was stopped.
#[tokio::test]
async fn a_stop_that_comes_while_a_claim_waits_is_told_at_the_pools_next() {
    let (first, told) = told_next(Meanwhile::Stopped).await;

    assert_eq!(told, [(removes(&[], &[]), 4), (removes(&[first], &[]), 4)]);
}

/// A lapse that comes while a `claim` waits has it judged no sooner, and is told at its pool's next call.
///
/// Scenario: a call that names the pool's one claimed attempt waits 4 seconds, and the claim lapses as the second of them passes. The call is then made again.
///
/// Expected behavior:
/// - the first is answered nothing, once 4 seconds passed;
/// - the second is told at once that the attempt's claim lapsed.
#[tokio::test]
async fn a_lapse_that_comes_while_a_claim_waits_is_told_at_the_pools_next() {
    let (first, told) = told_next(Meanwhile::Lapsed).await;

    assert_eq!(told, [(removes(&[], &[]), 4), (removes(&[], &[first]), 4)]);
}

/// Another runner (of a pool) that registers while a `claim` waits has it judged no sooner, and the runner that made it is told to retire at its next call.
///
/// Scenario: a call of the runner `one` that names the pool's one claimed attempt waits 4 seconds, and the runner `two` registers as the second of them passes. `one` then makes the call again.
///
/// Expected behavior:
/// - the first is answered nothing, once 4 seconds passed;
/// - the second is told at once that its runner is not active.
#[tokio::test]
async fn a_register_that_comes_while_a_claim_waits_is_told_at_the_pools_next() {
    let (_, told) = told_next(Meanwhile::Registered).await;

    let retire = ClaimAnswer::NotActive(NotActive::default());
    assert_eq!(told, [(removes(&[], &[]), 4), (retire, 4)]);
}

/// A `claim` that waits is answered nothing as its program means to stop, whatever is left of its wait, and nothing more is judged of it, so that its runner (of a pool) makes it again of the program that comes after.
///
/// Scenario: a call that waits 30 seconds finds no offer, and the program means to stop as its third second passes.
///
/// Expected behavior:
/// - the call is answered nothing, once 3 seconds passed;
/// - the inbox holds nothing.
#[tokio::test]
async fn a_claim_that_waits_is_answered_nothing_as_its_program_stops() {
    let (both, lease) = begun(1).await;
    let given = Given {
        meanwhile: Some((3, Meanwhile::Stopping)),
        ..Given::new(&both, lease)
    };

    let answer = answered(&both, &given, &claiming("one", Some(&[]), 30)).await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    both.remove().await;

    assert_eq!(answer, Ok(Some(hands(vec![]))));
    assert_eq!(waited, 3);
    assert_eq!(held, []);
}

/// A `claim` waits as long as it asks to and thirty seconds at most, and not at all where its answer says something, or where it names nothing, since nothing is ever handed to it.
///
/// Scenario: calls of a pool of 1 slot, each of which says that the pool holds none but where it is told: one that waits 2 seconds; one that waits an hour; and one that names nothing, since the pool could not be read. Then an attempt is offered and claimed, and a call names it once its claim lapsed, and another once it was stopped too.
///
/// Expected behavior:
/// - they are answered once 2, 30, 0, 0 and 0 seconds passed;
/// - each of the first three hands nothing, the fourth says that the attempt's claim lapsed, and the last that it was stopped.
#[tokio::test]
async fn a_claim_waits_thirty_seconds_at_most_and_only_where_it_may_be_handed_one() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    let mut seen = Vec::new();
    for (names, wait) in [(Some([].as_slice()), 2), (Some(&[]), 3600), (None, 30)] {
        let given = Given::new(&both, lease);
        let answer = answered(&both, &given, &claiming("one", names, wait)).await;
        seen.push((answer.unwrap(), given.waited()));
    }
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given::new(&both, lease);
    let taken = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let names = [first.attempt_ref()];
    let call = claiming("one", Some(&names), 30);
    both.empty.kept(LAPSE).await.unwrap();
    let told = answered(&both, &given, &call).await;
    seen.push((told.unwrap(), given.waited()));
    stopped(&both, 7, lease, 1).await;
    let told = answered(&both, &given, &call).await;
    seen.push((told.unwrap(), given.waited()));
    both.remove().await;

    assert_eq!(taken, Ok(Some(hands(vec![handing(&first, 1)]))));
    assert_eq!(
        seen,
        [
            (Some(hands(vec![])), 2),
            (Some(hands(vec![])), 30),
            (Some(hands(vec![])), 0),
            (Some(removes(&[], &names)), 0),
            (Some(removes(&names, &[])), 0),
        ]
    );
}

/// While the organisation is paused a `claim` waits its time out and is handed nothing, though an offer (of an attempt) waits, and the inbox is told nothing.
///
/// Scenario: an attempt is offered to a pool of 1 slot, the organisation is paused, and a call waits 4 seconds.
///
/// Expected behavior:
/// - the call hands nothing, once 4 seconds passed;
/// - the inbox holds nothing.
#[tokio::test]
async fn a_claim_while_the_organisation_is_paused_hands_nothing() {
    let (both, lease) = begun(1).await;
    assert!(offered(&both, &both.attempts(), 2, lease, &order(&both, 1, 1)).await);
    let (board, pools) = (both.board(3), both.pools());
    let unit = board.begin().await.unwrap();
    let pausing = pause(&board, &pools, unit, ActorId::numbered(1), "A bill.");
    let unit = match pausing.await.unwrap() {
        Pausing::Paused(unit, _) => unit,
        Pausing::Already(_) => panic!("the organisation was paused already"),
    };
    board.finish(unit).await.unwrap();
    let given = Given::new(&both, lease);

    let answer = answered(&both, &given, &claiming("one", Some(&[]), 4)).await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    both.remove().await;

    assert_eq!(answer, Ok(Some(hands(vec![]))));
    assert_eq!(waited, 4);
    assert_eq!(held, []);
}
