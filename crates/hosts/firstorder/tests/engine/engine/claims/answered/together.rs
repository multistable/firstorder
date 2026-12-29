// SPDX-License-Identifier: Apache-2.0
//! What a call keeps of its pool's attempts and what it tells the inbox: both are kept, or neither. One test has a unit of its own hold the inbox, so that no other can keep an arrival; the other reads which transaction wrote each.

use std::time::Duration;

use board_ports::{Arrival, ArrivalKind, Busy, Failure as Unkept, Inbox as _, Store as _};
use flow_application::Failure;
use flow_domain::Listing;
use pg::{Timeouts, Transaction};
use serde_json::json;
use wire::Open;
use wire::flow::{Acknowledged, ReturnAnswer};

use super::super::held;
use super::{
    Both, Given, answered, begun, begun_with, claimed, claiming, handing, hands, inbox, offered,
    order, tried,
};

/// Fails unless one transaction wrote the last row of the inbox and the row of the one attempt.
const ONE_UNIT: &str = "DO $$ BEGIN
    ASSERT (SELECT inbox.xmin = attempts.xmin FROM inbox, attempts ORDER BY inbox.number DESC LIMIT 1);
END $$";

/// Keeps an arrival of the attempt of the card 9 in a unit, unless the inbox holds it already, and returns the unit, which holds the inbox until it is finished: a unit that is dropped lets go a moment later, which the next call's short wait may not outlast.
async fn holding(both: &Both) -> Transaction {
    let (board, other) = (both.board(5), order(both, 9, 1).attempt_ref());
    let arrival = Arrival::of_attempt(ArrivalKind::Claimed, other, "{}".to_owned(), None);
    let unit = board.begin().await.unwrap();
    board.keep_arrivals(unit, &[arrival]).await.unwrap()
}

/// A call whose arrival cannot be kept fails, and keeps nothing else: a `claim` claims no attempt, and a `return` lists none; and the same call made again keeps both.
///
/// Scenario: an attempt is offered to a pool of 1 slot. A `claim` is made while another unit, which keeps an arrival of another attempt, holds the inbox, and again once that unit is finished; and so is a `return` of the attempt, while a unit that keeps the same arrival again holds it.
///
/// Expected behavior:
/// - each call that meets the unit fails, since the board's store is busy;
/// - after the `claim` that failed the pool claimed nothing, and after the `return` that failed the attempt is claimed and not listed;
/// - the second `claim` is handed the attempt, and the inbox then holds one arrival beside the other unit's, that it was claimed;
/// - the second `return` is taken, and the inbox then holds one arrival more, that it was returned.
#[tokio::test]
async fn a_claim_or_a_return_whose_arrival_cannot_be_kept_keeps_nothing() {
    let short = Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    };
    let (both, lease) = begun_with(short, 1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let (given, call) = (Given::new(&both, lease), claiming("one", Some(&[]), 1));

    let other = holding(&both).await;
    let unclaimed = answered(&both, &given, &call).await;
    let none = held(&both).await;
    both.board(5).finish(other).await.unwrap();
    let answer = answered(&both, &given, &call).await;
    let after_claim = inbox(&both).await;
    let other = holding(&both).await;
    let unreturned = tried(&given, "one", first.attempt_ref()).await;
    let unlisted = held(&both).await;
    both.board(5).finish(other).await.unwrap();
    let taken = tried(&given, "one", first.attempt_ref()).await;
    let after_return = inbox(&both).await;
    both.remove().await;

    let busy = Failure::Board(Unkept::Busy(Busy::NotGiven));
    assert_eq!((unclaimed, none), (Err(busy.clone()), vec![]));
    assert_eq!(answer, Ok(Some(hands(vec![handing(&first, 2)]))));
    let others = (Open::Known(ArrivalKind::Claimed), json!({}));
    assert_eq!(after_claim, [others, claimed(&first)]);
    assert_eq!(unreturned, Err(busy));
    let listings: Vec<_> = unlisted.iter().map(|one| one.listing).collect();
    assert_eq!(listings, [Listing::Unlisted]);
    let acknowledged = ReturnAnswer::Acknowledged(Acknowledged::default());
    assert_eq!(taken, Ok(Some(acknowledged)));
    let kinds: Vec<_> = after_return.into_iter().map(|(kind, _)| kind).collect();
    let [claimed, returned] = [ArrivalKind::Claimed, ArrivalKind::Return];
    assert_eq!(kinds, [claimed, claimed, returned].map(Open::Known));
}

/// A call and the arrival that tells of it are written by one unit, so that an arrival is never kept without its call.
///
/// Scenario: an attempt is offered to a pool of 1 slot, claimed, and returned. After each of the two calls, the transaction that wrote the inbox's last arrival is compared with the one that wrote the attempt.
///
/// Expected behavior:
/// - each time, one transaction wrote both;
/// - the inbox holds that the attempt was claimed, and that it was returned.
#[tokio::test]
async fn a_call_and_its_arrival_are_written_by_one_unit() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given::new(&both, lease);

    let claim = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let mut wrote = vec![both.empty.kept(ONE_UNIT).await];
    let back = tried(&given, "one", first.attempt_ref()).await;
    wrote.push(both.empty.kept(ONE_UNIT).await);
    let held = inbox(&both).await;
    both.remove().await;

    assert_eq!(claim, Ok(Some(hands(vec![handing(&first, 1)]))));
    let acknowledged = ReturnAnswer::Acknowledged(Acknowledged::default());
    assert_eq!(back, Ok(Some(acknowledged)));
    assert_eq!(wrote, [Ok(()), Ok(())]);
    let kinds: Vec<_> = held.into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        kinds,
        [ArrivalKind::Claimed, ArrivalKind::Return].map(Open::Known)
    );
}
