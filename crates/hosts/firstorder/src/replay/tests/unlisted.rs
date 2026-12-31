// SPDX-License-Identifier: Apache-2.0
//! The replay of an organisation whose log holds lines and that access's table does not list, as a database restored in part holds one: nothing binds the log to that table.

use board_ports::suite::{ByHand, card};

use super::{cards_of, found, no_organisation, organisation, replayed};
use crate::database::local_id;
use crate::handed::address;

/// An organisation that access does not list, and whose log holds a line, is replayed as the others are, and counted among them; the one of whose log the database keeps an empty head alone is not.
///
/// Scenario: access lists `acme` alone, which holds the card 1, of one line; `beta`, which it does not list, holds a card 1 too, of two lines, and the revision that the store keeps of it is set by hand to 5; `local`, which it does not list either, has the head that the migrations make, and no line. The database is replayed.
///
/// Expected behavior:
/// - it answers 2 organisations, 2 cards and 3 lines, none newer;
/// - it names the card 1 of `beta`, and no other, as drifted.
#[tokio::test]
async fn an_organisation_that_access_does_not_list_is_replayed_where_its_log_holds_a_line() {
    let empty = no_organisation().await;
    empty
        .kept("INSERT INTO organisations (id, made) VALUES ('acme', now())")
        .await
        .unwrap();
    cards_of(&empty, &organisation("acme"), &[(1, 0)]).await;
    cards_of(&empty, &organisation("beta"), &[(1, 1)]).await;
    let moved = ByHand::Revision(card(1), 5);
    empty.write_in(&organisation("beta"), moved).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(answer.ok(), Some(found([2, 2, 3, 0], &[("beta", card(1))])));
}

/// A database whose access lists no organisation is replayed where a log of it holds a line, and is not refused as one that keeps nothing to replay.
///
/// Scenario: access lists no organisation; `local` holds the cards 1 and 2, one line each, and the revision that the store keeps of the card 2 is set by hand to 5; the database is replayed.
///
/// Expected behavior:
/// - it answers 1 organisation, 2 cards and 2 lines, none newer, and names the card 2 of `local` alone as drifted.
#[tokio::test]
async fn a_database_whose_access_lists_no_organisation_is_replayed_where_a_log_holds_a_line() {
    let empty = no_organisation().await;
    let local = local_id().unwrap();
    cards_of(&empty, &local, &[(1, 0), (2, 0)]).await;
    let moved = ByHand::Revision(card(2), 5);
    empty.write_in(&local, moved).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    assert_eq!(
        answer.ok(),
        Some(found([1, 2, 2, 0], &[("local", card(2))]))
    );
}
