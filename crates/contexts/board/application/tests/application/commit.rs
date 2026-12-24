// SPDX-License-Identifier: Apache-2.0
//! A command committed under its key: once, and answered the same each time that the key is given again.

use board_infrastructure::PostgresStore;
use board_ports::KeptReceipt;
use firstorder_board_application::{Act, Judging, Read, Store, act, commit};
use serde_json::json;
use wire::board::Receipt;
use wire::{Code, Open};

use crate::act::folded;
use crate::given::{caller, card, comment, create, files, head, judging, kept, key, sent};
use crate::twisted::{Twist, Twisted};

/// A command commits once, and its key given again with it answers what it committed and writes nothing.
///
/// Scenario: on a store that keeps a policy of the board `main`, a person creates the card 1 under the key `create-1`, and sends the same create under the same key again.
///
/// Expected behavior:
/// - the first answers the card 1, at the revision that the store then holds, with a `seq` for each line that it wrote;
/// - the second answers the same, and the log's head does not move.
#[tokio::test]
async fn a_command_commits_once_and_its_key_answers_it_again_writing_nothing() {
    let empty = kept(&["main"]).await;
    let store = empty.store();

    let first = sent(&store, card(1), &create(1, None), "create-1").await;
    let after_first = head(&store).await;
    let again = sent(&store, card(1), &create(1, None), "create-1").await;
    let after_again = head(&store).await;
    let read = store.read_card(card(1)).await.unwrap();
    empty.remove().await.unwrap();

    let first = first.unwrap();
    assert_eq!(first.card, card(1));
    assert_eq!(first.seqs.last().copied(), after_first);
    assert_eq!(Some(first.revision.get()), revision(read.as_ref()));
    assert_eq!(again, Ok(first));
    assert_eq!(after_again, after_first);
}

/// A command is judged by the policy that its unit reads as the last kept: one judged by a policy that another followed writes nothing and is refused `busy`, and sent again, judged by the policy kept last, its lines carry that policy's number.
///
/// Scenario: on a store that keeps a policy of the board `main`, the first, another that states `main` and `side` is kept; a person sends the create of the card 1 on `main` under the key `create-1`, judged by the first policy, then the same create under the same key, judged by the second.
///
/// Expected behavior:
/// - the first is refused `busy`, and the log's head does not move;
/// - the second commits the card 1, and its line carries the second policy's number.
#[tokio::test]
async fn a_command_judged_by_a_policy_that_another_followed_writes_nothing_and_is_busy() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let unit = store.begin().await.unwrap();
    let (unit, later) = store
        .keep_policy(unit, &files(&["main", "side"]))
        .await
        .unwrap();
    store.finish(unit).await.unwrap();
    let before = head(&store).await;
    let (made, person, made_key) = (create(1, Some("main")), caller(), key("create-1"));
    let anew = Judging {
        policy: later,
        ..judging(&["main", "side"])
    };

    let earlier = commit(
        &store,
        &judging(&["main"]),
        card(1),
        &made,
        &person,
        &made_key,
        None,
    )
    .await;
    let after_earlier = head(&store).await;
    let again = commit(&store, &anew, card(1), &made, &person, &made_key, None).await;
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (_, entries) = store.lines(unit, card(1)).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(code(&earlier), Some(Code::Busy));
    assert_eq!(after_earlier, before);
    assert!(again.is_ok(), "{again:?}");
    let policies: Vec<_> = entries.iter().map(|entry| entry.policy).collect();
    assert_eq!(policies, [later]);
}

/// A command sent again under a key that holds its receipt is answered by that receipt, whatever policy was kept since: it is not judged again, and writes nothing.
///
/// Scenario: on a store that keeps a policy of the board `main`, the first, a person commits the create of the card 1 on `main` under the key `create-1`, judged by the first policy; another policy that states `main` and `side` is kept; the person sends the same create under the same key, judged by the first policy still.
///
/// Expected behavior:
/// - the second is answered as the first was, by its receipt, and is not refused `busy`;
/// - the log's head does not move.
#[tokio::test]
async fn a_command_sent_again_under_a_key_that_holds_its_receipt_is_answered_by_it_after_a_policy_is_kept()
 {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let (made, person, made_key) = (create(1, Some("main")), caller(), key("create-1"));
    let first = commit(
        &store,
        &judging(&["main"]),
        card(1),
        &made,
        &person,
        &made_key,
        None,
    )
    .await;
    let unit = store.begin().await.unwrap();
    let (unit, _) = store
        .keep_policy(unit, &files(&["main", "side"]))
        .await
        .unwrap();
    store.finish(unit).await.unwrap();
    let before = head(&store).await;

    let again = commit(
        &store,
        &judging(&["main"]),
        card(1),
        &made,
        &person,
        &made_key,
        None,
    )
    .await;
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert!(first.is_ok(), "{first:?}");
    assert_eq!(again, first);
    assert_eq!(after, before);
}

/// A key given again with another command, or with the same command to another card, is refused `key_reused`, writes nothing, and keeps the receipt that it held.
///
/// Scenario: the card 1 is created; a comment is committed on it under the key `words`; under `words` again, another comment is sent to the card 1, and the first comment to the card 2; last, the first comment is sent to the card 1 under `words` once more.
///
/// Expected behavior:
/// - each of the two others is refused `key_reused`, and the log's head does not move;
/// - the first comment sent again answers what it committed.
#[tokio::test]
async fn a_key_given_again_with_another_command_or_card_is_refused_key_reused() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let words = comment(1, "Go ahead.");
    let committed = sent(&store, card(1), &words, "words").await.unwrap();
    let before = head(&store).await;

    let other_command = sent(&store, card(1), &comment(2, "Wait."), "words").await;
    let other_card = sent(&store, card(2), &words, "words").await;
    let after = head(&store).await;
    let again = sent(&store, card(1), &words, "words").await;
    empty.remove().await.unwrap();

    assert_eq!(code(&other_command), Some(Code::KeyReused));
    assert_eq!(code(&other_card), Some(Code::KeyReused));
    assert_eq!(after, before);
    assert_eq!(again, Ok(committed));
}

/// A command is decided on the card as its lock reads it: one that came to wait for another unit's lock of its card, and expects the card's revision from before that unit, is refused `stale` once that unit finishes.
///
/// Scenario: the card 1 is created, at its revision r; a unit locks the card, comments on it and holds before it finishes; meanwhile a comment that expects r is sent under the key `late`, and its unit comes to wait for the card; the first unit finishes.
///
/// Expected behavior:
/// - the comment is refused `stale`, since its lock reads the card at r + 1.
#[tokio::test]
async fn a_command_is_decided_on_the_card_as_its_lock_reads_it() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let created = sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let judging = judging(&["main"]);
    let unit = store.begin().await.unwrap();
    let (unit, read) = store.lock(unit, card(1)).await.unwrap();
    let locked = folded(read);
    let first = comment(1, "First.");
    let on_locked = Act::Sent {
        card: Some(&locked),
        command: &first,
        caller: &caller(),
    };
    let (holding, wrote) = act(&store, unit, &judging, on_locked).await.unwrap();
    let (late, person, late_key) = (comment(2, "Second."), caller(), key("late"));
    let expecting = Some(created.revision);

    let (answer, finished) = tokio::join!(
        commit(
            &store,
            &judging,
            card(1),
            &late,
            &person,
            &late_key,
            expecting
        ),
        async {
            empty.waiter().await.unwrap();
            store.finish(holding).await
        }
    );
    empty.remove().await.unwrap();

    assert!(wrote.is_ok(), "{wrote:?}");
    finished.unwrap();
    assert_eq!(code(&answer), Some(Code::Stale));
}

/// A create sent to another card than the one that it creates is refused `bad_ref` before its key is read, so that the key keeps nothing of it.
///
/// Scenario: a create of the card 1 is sent to the card 2 under the key `astray`; then a create of the card 2, to the card 2, under `astray`.
///
/// Expected behavior:
/// - the first is refused `bad_ref`, and the log holds nothing after it;
/// - the second commits.
#[tokio::test]
async fn a_create_sent_to_another_card_is_refused_before_its_key() {
    let empty = kept(&["main"]).await;
    let store = empty.store();

    let astray = sent(&store, card(2), &create(1, None), "astray").await;
    let after = head(&store).await;
    let created = sent(&store, card(2), &create(2, None), "astray").await;
    empty.remove().await.unwrap();

    assert_eq!(code(&astray), Some(Code::BadRef));
    assert_eq!(after, None);
    assert!(created.is_ok(), "{created:?}");
}

/// A create that names no board, where the policy states more than one, is refused `bad_ref`, which its key keeps, and writes nothing.
///
/// Scenario: under the policy of the boards `main` and `side`, a create of the card 3 that names no board is sent under the key `unnamed`, twice.
///
/// Expected behavior:
/// - it is refused `bad_ref` both times, with one refusal;
/// - the log holds nothing.
#[tokio::test]
async fn a_create_that_names_no_board_of_several_is_refused_bad_ref() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let (both, unnamed, person, unnamed_key) = (
        judging(&["main", "side"]),
        create(3, None),
        caller(),
        key("unnamed"),
    );
    let sending = || {
        commit(
            &store,
            &both,
            card(3),
            &unnamed,
            &person,
            &unnamed_key,
            None,
        )
    };

    let refused = sending().await;
    let again = sending().await;
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::BadRef));
    assert_eq!(again, refused);
    assert_eq!(after, None);
}

/// A card on a board that the policy that judges a command does not state is the program's bug, which the command's key never keeps: judged by a policy that states the board, the same command under the same key commits.
///
/// Scenario: on a store whose policy states the boards `main` and `side`, a person creates the card 4 on `side`; a comment is sent to the card 4 under the key `words`, judged by a policy that states `main` alone; then under `words` again, judged by the policy of both.
///
/// Expected behavior:
/// - the first is refused `bug`, and the log's head does not move;
/// - the second commits.
#[tokio::test]
async fn a_card_on_a_board_that_the_judging_policy_does_not_state_is_a_bug_that_its_key_never_keeps()
 {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let (words, person, words_key) = (comment(1, "Go ahead."), caller(), key("words"));
    let judged = |boards: &'static [&'static str]| {
        let (store, words, person, words_key) = (&store, &words, &person, &words_key);
        async move {
            commit(
                store,
                &judging(boards),
                card(4),
                words,
                person,
                words_key,
                None,
            )
            .await
        }
    };
    judged_create(&store, 4, "side").await;
    let before = head(&store).await;

    let bug = judged(&["main"]).await;
    let after = head(&store).await;
    let committed = judged(&["main", "side"]).await;
    empty.remove().await.unwrap();

    assert_eq!(code(&bug), Some(Code::Bug));
    assert_eq!(after, before);
    assert!(committed.is_ok(), "{committed:?}");
}

/// A key that holds a command that a newer program wrote, of a name that this program does not know, is refused `key_reused`, since the command sent is never that one, and writes nothing.
///
/// Scenario: the card 1 is created; a comment is sent to it under the key `newer` through a store whose lock of the key reads under it a command of the name `newer-command`, sent to the card 1, and committed.
///
/// Expected behavior:
/// - the comment is refused `key_reused`, and the log's head does not move.
#[tokio::test]
async fn a_key_that_holds_a_command_of_a_newer_program_is_refused_key_reused() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let created = sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let kept_newer = KeptReceipt {
        card: card(1),
        command: serde_json::from_value(json!({"command": "newer-command", "args": {}})).unwrap(),
        receipt: Receipt::committed(created),
        at: serde_json::from_value(json!("2026-12-21T00:00:00Z")).unwrap(),
    };
    let newer = Twisted::new(empty.store(), Twist::Kept(Box::new(kept_newer)));

    let answer = commit(
        &newer,
        &judging(&["main"]),
        card(1),
        &comment(1, "Go ahead."),
        &caller(),
        &key("newer"),
        None,
    )
    .await;
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(code(&answer), Some(Code::KeyReused));
    assert_eq!(after, before);
}

/// A command that the board refuses writes no line, and its refusal is its key's receipt: the key answers it again where the command would now pass.
///
/// Scenario: a comment is sent to the card 5, which the store does not hold, under the key `early`; the card 5 is created; the comment is sent to it under `early` again, then under `later`.
///
/// Expected behavior:
/// - the comment is refused `no_card` under `early`, both times, with one refusal, and the second writes no line;
/// - under `later`, it commits.
#[tokio::test]
async fn a_refused_command_writes_no_line_and_its_refusal_is_its_receipt() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let words = comment(1, "Go ahead.");

    let refused = sent(&store, card(5), &words, "early").await;
    sent(&store, card(5), &create(5, None), "create-5")
        .await
        .unwrap();
    let before = head(&store).await;
    let again = sent(&store, card(5), &words, "early").await;
    let after = head(&store).await;
    let later = sent(&store, card(5), &words, "later").await;
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::NoCard));
    assert_eq!(again, refused);
    assert_eq!(after, before);
    assert!(later.is_ok(), "{later:?}");
}

/// A create that names a board that the policy does not state is refused `bad_ref`, and its key keeps the refusal, as it keeps any that the board decides.
///
/// Scenario: under the policy of the board `main`, a person creates the card 3 on the board `side`, under the key `side`; under a policy that states `side` too, the same create is sent under `side` again.
///
/// Expected behavior:
/// - the create is refused `bad_ref`, and the second answers the same refusal;
/// - the log holds nothing.
#[tokio::test]
async fn a_create_on_a_board_that_the_policy_does_not_state_is_refused_and_its_key_keeps_it() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let on_side = create(3, Some("side"));
    let sending = |boards: &'static [&'static str]| {
        let (store, on_side) = (&store, &on_side);
        async move {
            commit(
                store,
                &judging(boards),
                card(3),
                on_side,
                &caller(),
                &key("side"),
                None,
            )
            .await
        }
    };

    let refused = sending(&["main"]).await;
    let again = sending(&["main", "side"]).await;
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::BadRef));
    assert_eq!(again, refused);
    assert_eq!(after, None);
}

/// A command whose caller expects another revision of the card is refused `stale`, which its key keeps, and one that expects the card's revision commits.
///
/// Scenario: the card 1 is created, at its revision r; a first comment, expecting r, is committed under `first`; a second, expecting r too, is sent under `second`, twice; then under `third`, expecting the card's revision after the first comment.
///
/// Expected behavior:
/// - the first comment commits, at r + 1;
/// - the second is refused `stale` both times, with one refusal, and the log's head does not move;
/// - under `third`, it commits, at r + 2.
#[tokio::test]
async fn a_command_that_expects_another_revision_is_refused_stale_and_one_that_expects_the_cards_commits()
 {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let created = sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let expecting = |text: &'static str, words: u8, expect| {
        let store = &store;
        async move {
            commit(
                store,
                &judging(&["main"]),
                card(1),
                &comment(words, "Go ahead."),
                &caller(),
                &key(text),
                Some(expect),
            )
            .await
        }
    };

    let first = expecting("first", 1, created.revision).await.unwrap();
    let before = head(&store).await;
    let stale = expecting("second", 2, created.revision).await;
    let again = expecting("second", 2, created.revision).await;
    let after = head(&store).await;
    let third = expecting("third", 2, first.revision).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(first.revision.get(), created.revision.get() + 1);
    assert_eq!(code(&stale), Some(Code::Stale));
    assert_eq!(again, stale);
    assert_eq!(after, before);
    assert_eq!(third.revision.get(), created.revision.get() + 2);
}

/// A command that waits for a lock past the store's time is refused `busy`, which its key does not keep, and the same command sent again under its key commits.
///
/// Scenario: the card 1 is created; a unit of the store locks the card and holds it; a comment is sent to the card under the key `busy`; the unit is let go, and the comment is sent again under `busy`.
///
/// Expected behavior:
/// - the first is refused `busy`, and the log's head does not move;
/// - the second commits.
#[tokio::test]
async fn a_command_that_waits_past_the_stores_time_is_busy_and_its_key_commits_it_after() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let unit = store.begin().await.unwrap();
    let (holding, _) = store.lock(unit, card(1)).await.unwrap();

    let busy = sent(&store, card(1), &comment(1, "Go ahead."), "busy").await;
    let after = head(&store).await;
    drop(holding);
    let again = sent(&store, card(1), &comment(1, "Go ahead."), "busy").await;
    empty.remove().await.unwrap();

    assert_eq!(code(&busy), Some(Code::Busy));
    assert_eq!(after, before);
    assert!(again.is_ok(), "{again:?}");
}

/// Returns the code of the refusal that `answer` holds, where it holds one, as this program knows it.
pub(crate) fn code<T>(answer: &Result<T, Box<wire::Refusal>>) -> Option<Code> {
    answer
        .as_ref()
        .err()
        .and_then(|refusal| match refusal.code() {
            Open::Known(code) => Some(code),
            Open::Unknown(_) => None,
        })
}

/// Creates the card numbered `n` on the board `on`, under the policy of the boards `main` and `side`.
async fn judged_create(store: &PostgresStore, n: u8, on: &str) {
    commit(
        store,
        &judging(&["main", "side"]),
        card(n),
        &create(n, Some(on)),
        &caller(),
        &key(&format!("create-{n}")),
        None,
    )
    .await
    .unwrap();
}

/// Returns the revision of the card that `read` folded, none where it is no card.
fn revision(read: Option<&Read>) -> Option<u32> {
    match read {
        Some(Read::Card(card)) => Some(card.revision.get()),
        Some(Read::Newer { kind: _, v: _ }) | None => None,
    }
}
