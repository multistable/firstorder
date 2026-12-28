// SPDX-License-Identifier: Apache-2.0
//! A command whose process is killed while its unit waits at one of the store's locks: the unit keeps nothing, the log still rebuilds every card, and the same command sent again under its key commits once.
//!
//! Each test runs twice: as the test runner starts it, the parent, and as the parent starts it again, the child, which commits the test's command until the parent kills it, as the store's `testing` says.

use board_infrastructure::testing::{Lock, Run, run};
use firstorder_board_application::replay;
use wire::board::{CardId, Command};

use crate::given::{
    board, caller, card, comment, commit, create, head, judging, kept, key, person, sent,
};

/// The key under which the killed command is sent, by the child and then by the parent.
const KEY: &str = "killed";

/// A create killed while it waits for its key keeps nothing, and its key commits it after.
///
/// Scenario: the parent holds the key's lock; the child sends a create of the card 2 under the key, and comes to wait; the parent kills it, lets the lock go and waits until the server ended the child's session; it sends the create under the key, twice.
///
/// Expected behavior:
/// - the log's head is where it was before the child;
/// - the first create commits, after that head, and the second answers the same;
/// - a replay finds no card apart from its lines.
#[tokio::test]
async fn a_create_killed_while_it_waits_for_its_key_keeps_nothing() {
    check_killed(
        "kills::a_create_killed_while_it_waits_for_its_key_keeps_nothing",
        Lock::Key(person(), key(KEY)),
        card(2),
        create(2, None),
    )
    .await;
}

/// A create killed while it waits for its board keeps nothing, and its key commits it after.
///
/// Scenario: as for the key, the parent holding the board's row of `main`.
///
/// Expected behavior:
/// - the log's head is where it was before the child;
/// - the first create commits, after that head, and the second answers the same;
/// - a replay finds no card apart from its lines.
#[tokio::test]
async fn a_create_killed_while_it_waits_for_its_board_keeps_nothing() {
    check_killed(
        "kills::a_create_killed_while_it_waits_for_its_board_keeps_nothing",
        Lock::Board(board("main")),
        card(2),
        create(2, None),
    )
    .await;
}

/// A comment killed while it waits for its card keeps nothing, and its key commits it after.
///
/// Scenario: as for the key, the parent holding the row of the card 1, and the child sending a comment to the card 1.
///
/// Expected behavior:
/// - the log's head is where it was before the child;
/// - the first comment commits, after that head, and the second answers the same;
/// - a replay finds no card apart from its lines.
#[tokio::test]
async fn a_comment_killed_while_it_waits_for_its_card_keeps_nothing() {
    check_killed(
        "kills::a_comment_killed_while_it_waits_for_its_card_keeps_nothing",
        Lock::Card(card(1)),
        card(1),
        comment(1, "Go ahead."),
    )
    .await;
}

/// A create killed while it waits for the log's head keeps nothing, and its key commits it after.
///
/// Scenario: as for the key, the parent holding the head's row.
///
/// Expected behavior:
/// - the log's head is where it was before the child;
/// - the first create commits, after that head, and the second answers the same;
/// - a replay finds no card apart from its lines.
#[tokio::test]
async fn a_create_killed_while_it_waits_for_the_head_keeps_nothing() {
    check_killed(
        "kills::a_create_killed_while_it_waits_for_the_head_keeps_nothing",
        Lock::Head,
        card(2),
        create(2, None),
    )
    .await;
}

/// A create killed once it moved the head and kept its card's row, while it waits to write its line, keeps nothing, and its key commits it after.
///
/// Scenario: as for the key, the parent holding the log's lines.
///
/// Expected behavior:
/// - the log's head is where it was before the child;
/// - the first create commits, after that head, and the second answers the same;
/// - a replay finds no card apart from its lines.
#[tokio::test]
async fn a_create_killed_while_it_waits_to_write_its_lines_keeps_nothing() {
    check_killed(
        "kills::a_create_killed_while_it_waits_to_write_its_lines_keeps_nothing",
        Lock::Lines,
        card(2),
        create(2, None),
    )
    .await;
}

/// A create killed once it wrote its lines, while it waits to keep its receipt, keeps nothing, and its key commits it after.
///
/// Scenario: as for the key, the parent holding the receipts.
///
/// Expected behavior:
/// - the log's head is where it was before the child;
/// - the first create commits, after that head, and the second answers the same;
/// - a replay finds no card apart from its lines.
#[tokio::test]
async fn a_create_killed_while_it_waits_to_keep_its_receipt_keeps_nothing() {
    check_killed(
        "kills::a_create_killed_while_it_waits_to_keep_its_receipt_keeps_nothing",
        Lock::Receipts,
        card(2),
        create(2, None),
    )
    .await;
}

/// Runs a test of a kill: in the child, sends `command` to `card` under [`KEY`] until it is killed; in the parent, on a store that keeps the board `main` and the card 1, holds `lock`, starts the child as `test`, kills it once it waits, and asserts what the test's doc says.
async fn check_killed(test: &str, lock: Lock, card: CardId, command: Command) {
    match run().await {
        Run::Child(store) => {
            // The parent kills the child before this answers: what it answers is no one's.
            let _ = commit(
                &store,
                &judging(&["main"]),
                card,
                &command,
                &caller(),
                &key(KEY),
                None,
            )
            .await;
            return;
        }
        Run::Unopened(unopened) => panic!("the child opens its parent's database: {unopened}"),
        Run::Parent => {}
    }
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, self::card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;

    let held = empty.hold(&lock).await.unwrap();
    let child = empty.spawn(test).unwrap();
    let waiting = empty.waiter().await.unwrap();
    child.kill().unwrap();
    held.release().await.unwrap();
    let ended = match waiting {
        Some(pid) => empty.ended(pid).await.unwrap(),
        None => false,
    };
    let after_kill = head(&store).await;
    let first = sent(&store, card, &command, KEY).await.unwrap();
    let again = sent(&store, card, &command, KEY).await;
    let replayed = replay(&store).await.unwrap();
    empty.remove().await.unwrap();

    assert!(waiting.is_some(), "the child came to wait at {lock:?}");
    assert!(ended, "the server ended the child's session");
    assert_eq!(after_kill, before);
    assert!(
        first.seqs.first() > before.as_ref(),
        "{first:?} after {before:?}"
    );
    assert_eq!(again, Ok(first));
    assert_eq!(replayed.drifted, Vec::new());
}
