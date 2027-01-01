// SPDX-License-Identifier: Apache-2.0
//! The policy in force, as the store keeps a program's policy files at its start, as it is told whole, and as it names whoever asks access who they are.

mod names;
mod shown;

use std::num::NonZeroU32;

use board_infrastructure::testing::Empty;
use firstorder_board_application::{Store, keep_policy_files};
use wire::board::PolicyNumber;

use crate::given::files;

/// Files that differ from the last policy kept are kept as the next, and the same files again keep nothing.
///
/// Scenario: on a store that keeps no policy, a program keeps the files of the board `main`, then the same files again, then the files of the boards `main` and `side`, then those again.
///
/// Expected behavior:
/// - the first two answer the policy 1, and the last two the policy 2;
/// - the store's last policy is the second, with its files.
#[tokio::test]
async fn files_that_differ_are_kept_as_the_next_policy_and_the_same_files_keep_nothing() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let (one, two) = (files(&["main"]), files(&["main", "side"]));

    let answered = [
        keep_policy_files(&store, &one).await,
        keep_policy_files(&store, &one).await,
        keep_policy_files(&store, &two).await,
        keep_policy_files(&store, &two).await,
    ];
    let unit = store.begin().await.unwrap();
    let (_, last) = store.policy(unit).await.unwrap();
    empty.remove().await.unwrap();

    let [first, second] = [1, 2].map(|n| Ok(PolicyNumber::new(NonZeroU32::new(n).unwrap())));
    assert_eq!(answered, [first.clone(), first, second.clone(), second]);
    let last = last.unwrap();
    assert_eq!((last.number.get().get(), last.files), (2, two));
}

/// A program that finds another keeping other files waits for it: it compares its files with the policy that the other kept, keeps its own after it, and answers its own policy's number.
///
/// Scenario: on a store that keeps no policy, a unit keeps the policy of the board `main` and holds before it finishes; meanwhile a program keeps the files of the boards `main` and `side`, and its unit comes to wait for the first's; the first finishes.
///
/// Expected behavior:
/// - the program answers the policy 2;
/// - the store's last policy is the 2, with the program's files.
#[tokio::test]
async fn a_program_that_waits_for_another_keeping_other_files_keeps_its_own_after_the_others() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let (main, both) = (files(&["main"]), files(&["main", "side"]));
    let unit = store.begin().await.unwrap();
    let unit = store.lock_policy(unit).await.unwrap();
    let (holding, _) = store.keep_policy(unit, &main).await.unwrap();

    let (answered, finished) = tokio::join!(keep_policy_files(&store, &both), async {
        empty.waiter().await.unwrap();
        store.finish(holding).await
    });
    let unit = store.begin().await.unwrap();
    let (_, last) = store.policy(unit).await.unwrap();
    empty.remove().await.unwrap();

    finished.unwrap();
    assert_eq!(answered, Ok(PolicyNumber::new(NonZeroU32::new(2).unwrap())));
    let last = last.unwrap();
    assert_eq!((last.number.get().get(), last.files), (2, both));
}

/// A program that finds another keeping the same files waits for it, and answers the policy that the other kept.
///
/// Scenario: on a store that keeps no policy, a unit keeps the policy of the board `main` and holds before it finishes; meanwhile a program keeps the same files, and its unit comes to wait for the first's; the first finishes.
///
/// Expected behavior:
/// - the program answers the policy 1, which the first unit kept, and the store keeps no second.
#[tokio::test]
async fn a_program_that_waits_for_another_keeping_the_same_files_answers_the_others_policy() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let main = files(&["main"]);
    let unit = store.begin().await.unwrap();
    let unit = store.lock_policy(unit).await.unwrap();
    let (holding, _) = store.keep_policy(unit, &main).await.unwrap();

    let (answered, finished) = tokio::join!(keep_policy_files(&store, &main), async {
        empty.waiter().await.unwrap();
        store.finish(holding).await
    });
    let unit = store.begin().await.unwrap();
    let (_, last) = store.policy(unit).await.unwrap();
    empty.remove().await.unwrap();

    finished.unwrap();
    assert_eq!(answered, Ok(PolicyNumber::new(NonZeroU32::MIN)));
    assert_eq!(last.map(|last| last.number.get().get()), Some(1));
}
