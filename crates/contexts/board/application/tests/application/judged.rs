// SPDX-License-Identifier: Apache-2.0
//! A command judged by a policy that another followed: it writes nothing and is refused `busy`, unless its key holds its receipt already, which answers it.

use firstorder_board_application::{Judging, Store};
use wire::Code;

use crate::commit::code;
use crate::given::{caller, card, commit, create, files, head, judging, kept, key};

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
    let unit = store.lock_policy(unit).await.unwrap();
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
    let unit = store.lock_policy(unit).await.unwrap();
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
