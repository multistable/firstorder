// SPDX-License-Identifier: Apache-2.0
//! What a call keeps of its pool's attempts and what it tells the inbox: both are kept, or neither, while a unit of the test's own holds the inbox so that no other can keep an arrival.

use std::time::Duration;

use board_ports::{Arrival, ArrivalKind, Busy, Failure as Unkept, Inbox as _, Store as _};
use flow_application::Failure;
use flow_domain::Listing;
use pg::{Timeouts, Transaction};
use wire::Open;
use wire::flow::{Acknowledged, ReturnAnswer};

use super::super::held;
use super::{
    Both, Given, answered, begun_with, claimed, claiming, handing, hands, inbox, named, offered,
    order, tried,
};

/// Keeps an arrival of the attempt of the card 9 in a unit, and returns the unit, which holds the inbox until it is dropped, and then keeps nothing.
async fn holding(both: &Both) -> Transaction {
    let (board, other) = (both.board(5), named(&order(both, 9, 1)));
    let arrival = Arrival::of_attempt(ArrivalKind::Claimed, other, "{}".to_owned(), None);
    let unit = board.begin().await.unwrap();
    board.keep_arrivals(unit, &[arrival]).await.unwrap()
}

/// A call whose arrival cannot be kept fails, and keeps nothing else: a `claim` claims no attempt, and a `return` lists none; and the same call made again keeps both.
///
/// Scenario: an attempt is offered to a pool of 1 slot. A `claim` is made while another unit holds the inbox, and again once that unit is dropped; and so is a `return` of the attempt.
///
/// Expected behavior:
/// - each call that meets the unit fails, since the board's store is busy;
/// - after the `claim` that failed the pool claimed nothing, and after the `return` that failed the attempt is claimed and not listed;
/// - the second `claim` is handed the attempt, and the inbox then holds one arrival, that it was claimed;
/// - the second `return` is taken, and the inbox then holds one arrival more, that it was returned.
#[tokio::test]
async fn a_claim_or_a_return_whose_arrival_cannot_be_kept_keeps_nothing() {
    let short = Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    };
    let (both, lease) = begun_with(short, 1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, 2, lease, &first).await);
    let (given, call) = (Given::new(&both, lease), claiming("one", Some(&[]), 1));

    let other = holding(&both).await;
    let unclaimed = answered(&both, &given, &call).await;
    let none = held(&both).await;
    drop(other);
    let answer = answered(&both, &given, &call).await;
    let after_claim = inbox(&both).await;
    let other = holding(&both).await;
    let unreturned = tried(&given, "one", named(&first)).await;
    let unlisted = held(&both).await;
    drop(other);
    let taken = tried(&given, "one", named(&first)).await;
    let after_return = inbox(&both).await;
    both.remove().await;

    let busy = Failure::Board(Unkept::Busy(Busy::NotGiven));
    assert_eq!((unclaimed, none), (Err(busy.clone()), vec![]));
    assert_eq!(answer, Ok(Some(hands(vec![handing(&first, 2)]))));
    assert_eq!(after_claim, [claimed(&first)]);
    assert_eq!(unreturned, Err(busy));
    let listings: Vec<_> = unlisted.iter().map(|one| one.listing).collect();
    assert_eq!(listings, [Listing::Unlisted]);
    let acknowledged = ReturnAnswer::Acknowledged(Acknowledged::default());
    assert_eq!(taken, Ok(Some(acknowledged)));
    let kinds: Vec<_> = after_return.into_iter().map(|(kind, _)| kind).collect();
    assert_eq!(
        kinds,
        [ArrivalKind::Claimed, ArrivalKind::Return].map(Open::Known)
    );
}
