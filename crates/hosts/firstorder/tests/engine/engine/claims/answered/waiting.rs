// SPDX-License-Identifier: Apache-2.0
//! How long a `claim` that is answered whole waits, by a clock of the test's own, and what it is handed then.

use board_ports::Store as _;
use flow_application::{Pausing, pause};
use wire::board::ActorId;
use wire::flow::{ClaimAnswer, Claims};

use super::super::stopped;
use super::{
    Given, answered, begun, claimed, claiming, handing, hands, inbox, named, offered, order,
};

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
        offer: Some((3, first.clone())),
        ..Given::new(&both, lease)
    };

    let answer = answered(&both, &given, &claiming("one", Some(&[]), 30)).await;
    let (waited, held) = (given.waited(), inbox(&both).await);
    both.remove().await;

    assert_eq!(answer, Ok(Some(hands(vec![handing(&first, 1)]))));
    assert_eq!(waited, 3);
    assert_eq!(held, [claimed(&first)]);
}

/// A `claim` waits as long as it asks to and thirty seconds at most, and not at all where its answer says something, or where it names nothing, since nothing is ever handed to it.
///
/// Scenario: calls of a pool of 1 slot, each of which says that the pool holds none but where it is told: one that waits 2 seconds; one that waits an hour; and one that names nothing, since the pool could not be read. Then an attempt is offered, claimed and stopped, and a call names it.
///
/// Expected behavior:
/// - they are answered once 2, 30, 0 and 0 seconds passed;
/// - each of the first three hands nothing, and the last says that the attempt was stopped.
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
    assert!(offered(&both, 2, lease, &first).await);
    let given = Given::new(&both, lease);
    let taken = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    stopped(&both, 7, lease, 1).await;
    let names = [named(&first)];
    let told = answered(&both, &given, &claiming("one", Some(&names), 30)).await;
    seen.push((told.unwrap(), given.waited()));
    both.remove().await;

    assert_eq!(taken, Ok(Some(hands(vec![handing(&first, 1)]))));
    let stop = Some(ClaimAnswer::Claims(Claims {
        claims: Vec::new(),
        stopped: names.to_vec(),
        lapsed: Vec::new(),
    }));
    assert_eq!(
        seen,
        [
            (Some(hands(vec![])), 2),
            (Some(hands(vec![])), 30),
            (Some(hands(vec![])), 0),
            (stop, 0),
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
    assert!(offered(&both, 2, lease, &order(&both, 1, 1)).await);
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
