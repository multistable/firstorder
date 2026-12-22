// SPDX-License-Identifier: Apache-2.0
//! A failure of the store, and what a command that met it is answered: `busy` where the same command sent again may pass, and `bug` where the program cannot decide on what the store gave it.

use board_infrastructure::testing::Empty;
use firstorder_board_application::{Failure, commit};
use wire::Code;
use wire::board::Seq;

use crate::commit::code;
use crate::given::{caller, card, comment, create, head, judging, kept, key, sent};
use crate::twisted::{Twist, Twisted};

/// A connection lost as the unit finishes is answered `busy`, whether the unit was kept or not, and the same command sent again under its key is answered as it was kept, or kept then, once.
///
/// Scenario: the card 1 is created; a comment is sent to it under the key `kept`, through a store whose `finish` keeps the unit and answers that the connection went; another, under `dropped`, through one whose `finish` drops the unit and answers the same; each is sent again under its key through the store itself.
///
/// Expected behavior:
/// - both are refused `busy`;
/// - under `kept`, the comment sent again answers what the first kept, and writes nothing;
/// - under `dropped`, it commits then;
/// - the log holds one line more for each comment.
#[tokio::test]
async fn a_connection_lost_as_the_unit_finishes_is_busy_and_the_key_keeps_the_command_once() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = lines(head(&store).await);

    let first_kept = through(&empty, Twist::KeptThenLost, 1, "kept").await;
    let after_kept = lines(head(&store).await);
    let again_kept = sent(&store, card(1), &comment(1, "Words."), "kept").await;
    let first_dropped = through(&empty, Twist::DroppedThenLost, 2, "dropped").await;
    let after_dropped = lines(head(&store).await);
    let again_dropped = sent(&store, card(1), &comment(2, "Words."), "dropped").await;
    let after = lines(head(&store).await);
    empty.remove().await.unwrap();

    assert_eq!(code(&first_kept), Some(Code::Busy));
    assert_eq!(code(&first_dropped), Some(Code::Busy));
    assert!(again_kept.is_ok(), "{again_kept:?}");
    assert!(again_dropped.is_ok(), "{again_dropped:?}");
    assert_eq!(
        [after_kept, after_dropped, after],
        [before + 1, before + 1, before + 2]
    );
}

/// What the program cannot decide on is answered `bug` or `newer_card`, never `busy`, and the key keeps none of it: a call out of the unit's order and what the store holds and cannot read are bugs, and a card that holds a line that a newer program wrote is `newer_card`. The same command sent again under its key commits.
///
/// Scenario: the card 1 is created; a comment is sent to it under the key `bug`, through a store whose read of the time is a misuse, then through one whose read of the time is corrupt, then through one whose lock of the card reads a line of a newer program; last, through the store itself.
///
/// Expected behavior:
/// - the first two are refused `bug`, the third `newer_card`, and the log's head does not move;
/// - the last commits.
#[tokio::test]
async fn a_misuse_a_corrupt_store_and_a_newer_line_are_refusals_that_the_key_never_keeps() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let twists = [
        Twist::FailedAtNow(Failure::Misused(
            "The time was read out of the unit's order.",
        )),
        Twist::FailedAtNow(Failure::Corrupt("The head does not read.".to_owned())),
        Twist::Newer,
    ];

    let mut bugs = Vec::new();
    for twist in twists {
        bugs.push(code(&through(&empty, twist, 1, "bug").await));
    }
    let after = head(&store).await;
    let again = sent(&store, card(1), &comment(1, "Words."), "bug").await;
    empty.remove().await.unwrap();

    assert_eq!(
        bugs,
        [Some(Code::Bug), Some(Code::Bug), Some(Code::NewerCard)]
    );
    assert_eq!(after, before);
    assert!(again.is_ok(), "{again:?}");
}

/// Sends the comment numbered `n` to the card 1 under the key `text`, through the store of `empty` with `twist`.
async fn through(
    empty: &Empty,
    twist: Twist,
    n: u8,
    text: &str,
) -> Result<wire::board::Committed, Box<wire::Refusal>> {
    let twisted = Twisted::new(empty.store(), twist);
    commit(
        &twisted,
        &judging(&["main"]),
        card(1),
        &comment(n, "Words."),
        &caller(),
        &key(text),
        None,
    )
    .await
}

/// Returns how many lines the log holds whose head is `head`.
fn lines(head: Option<Seq>) -> u64 {
    head.map_or(0, |seq| seq.get().get())
}
