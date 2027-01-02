// SPDX-License-Identifier: Apache-2.0
//! A failure of the store, and what a command that met it is answered: `busy` where the same command sent again may pass, and `bug` where the program cannot decide on what the store gave it.

use access_application::Failure as Access;
use board_infrastructure::testing::Empty;
use firstorder_board_application::{Busy, Failure, Unread, access_failed};
use wire::Code;
use wire::board::Seq;

use crate::commit::code;
use crate::given::{caller, card, comment, commit, create, head, judging, kept, key, sent};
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

/// A failure of the store is told by its code, one word of the program's own for each case, and by nothing of the sentence that the case holds, which the store or its database gave.
///
/// Scenario: each failure of the store is asked for its code, each that holds a sentence with a sentence of a marked word.
///
/// Expected behavior:
/// - the codes are those that this test writes out, one for the three ways to be busy and one for whatever does not read, and none holds the marked word.
#[test]
fn a_failure_is_told_by_a_word_of_the_programs_own() {
    let said = || "Zebuwords.".to_owned();
    let failures = [
        Failure::Busy(Busy::NotGiven),
        Failure::Busy(Busy::NumberTaken),
        Failure::Busy(Busy::Overtaken),
        Failure::Lost,
        Failure::Raced,
        Failure::Misused("Zebuwords."),
        Failure::Unread(Unread {
            board: None,
            sentence: said(),
        }),
        Failure::Corrupt(said()),
        Failure::AnotherStore {
            code: "access_corrupt",
            sentence: said(),
        },
    ];

    let codes = failures.map(|failure| failure.code());

    assert_eq!(
        codes,
        [
            "board_busy",
            "board_busy",
            "board_busy",
            "board_lost",
            "board_raced",
            "board_misused",
            "board_corrupt",
            "board_corrupt",
            "access_corrupt"
        ]
    );
}

/// What access's store fails with in a unit of the board's is told as access's, by access's own code, so that whoever runs the program looks at access's rows; but busy and lost are the one database's, and are the board's own.
///
/// Scenario: each failure of access's store is read as one of the board's, each that holds a sentence with a sentence of a marked word, one of them a failure of the board's that access handed on.
///
/// Expected behavior:
/// - a store that was busy or lost is `board_busy` and `board_lost`, and may pass;
/// - each other keeps its own code, `access_misused`, `access_corrupt` and `board_corrupt`, and its sentence, and may not pass.
#[test]
fn what_accesss_store_fails_with_keeps_its_own_code() {
    let said = || "Zebuwords.".to_owned();
    let another = |code| Failure::AnotherStore {
        code,
        sentence: said(),
    };
    let handed_on = Access::AnotherStore {
        code: "board_corrupt",
        sentence: said(),
    };
    let failures = [
        (Access::Busy, Failure::Busy(Busy::NotGiven), "board_busy"),
        (Access::Lost, Failure::Lost, "board_lost"),
        (
            Access::Misused("Zebuwords."),
            another("access_misused"),
            "access_misused",
        ),
        (
            Access::Corrupt(said()),
            another("access_corrupt"),
            "access_corrupt",
        ),
        (handed_on, another("board_corrupt"), "board_corrupt"),
    ];

    for (failure, owed, code) in failures {
        let passes = failure.may_pass();
        let read = access_failed(failure);
        assert_eq!(read, owed);
        assert_eq!((read.code(), read.may_pass()), (code, passes));
    }
}

/// What the program cannot decide on is answered `bug` or `newer_card`, never `busy`, and the key keeps none of it: a call out of the unit's order and what the store holds and cannot read are bugs, and a card that holds a line that a newer program wrote is `newer_card`. The same command sent again under its key commits.
///
/// Scenario: the card 1 is created; a comment is sent to it under the key `bug`, through a store whose read of the time is a misuse, then through one whose read of the time is corrupt, then through one where access's store fails so at that point, then through one whose lock of the card reads a line of a newer program; last, through the store itself.
///
/// Expected behavior:
/// - the first three are refused `bug`, the fourth `newer_card`, and the log's head does not move;
/// - the first gives `board_misused` as its reason, the second `board_corrupt` and the third `access_corrupt`, in a sentence that names access's store where each of the two before it names the board's; and none holds a word of what the store said;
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
        Twist::FailedAtNow(Failure::Misused("Zebuwords in the store's order.")),
        Twist::FailedAtNow(Failure::Corrupt("Zebuwords in the head.".to_owned())),
        Twist::FailedAtNow(Failure::AnotherStore {
            code: "access_corrupt",
            sentence: "Zebuwords in a grant.".to_owned(),
        }),
        Twist::Newer,
    ];

    let mut bugs = Vec::new();
    for twist in twists {
        bugs.push(through(&empty, twist, 1, "bug").await);
    }
    let after = head(&store).await;
    let again = sent(&store, card(1), &comment(1, "Words."), "bug").await;
    empty.remove().await.unwrap();

    let codes: Vec<_> = bugs.iter().map(code).collect();
    let bug = Some(Code::Bug);
    assert_eq!(codes, [bug, bug, bug, Some(Code::NewerCard)]);
    let refusals = bugs.iter().map(|bug| bug.as_ref().unwrap_err());
    let expected = [
        Some("board_misused"),
        Some("board_corrupt"),
        Some("access_corrupt"),
        None,
    ];
    let reasons: Vec<_> = refusals.clone().map(|refusal| refusal.reason()).collect();
    assert_eq!(reasons, expected);
    let whose = [
        "The board's store ",
        "The board's store ",
        "Access's store ",
    ];
    for (refusal, whose) in refusals.zip(whose) {
        assert!(refusal.to_string().contains(whose), "{refusal:?}");
    }
    assert!(!format!("{bugs:?}").contains("Zebuwords"), "{bugs:?}");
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
