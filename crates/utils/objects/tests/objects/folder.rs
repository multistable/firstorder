// SPDX-License-Identifier: Apache-2.0
//! The store in a folder, held to each clause of the suite, each in an empty test folder of its own; and what a folder keeps past its store.

use firstorder_objects::{Folder, Key, Mode, Objects, Put, TestFolder};

use crate::suite;

/// A create of a key that holds an object changes nothing, and answers that the key held one.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so() {
    let made = TestFolder::new().unwrap();
    suite::a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so(
        &made.store().unwrap(),
    )
    .await;
}

/// Of two creates of one key at once, exactly one writes, and a get reads its bytes.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_creates_of_one_key_at_once_one_writes() {
    let made = TestFolder::new().unwrap();
    suite::of_two_creates_of_one_key_at_once_one_writes(&made.store().unwrap()).await;
}

/// An overwrite replaces the object that the key holds, and writes one where it holds none.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_overwrite_replaces_the_object() {
    let made = TestFolder::new().unwrap();
    suite::an_overwrite_replaces_the_object(&made.store().unwrap()).await;
}

/// A listing answers in the order of the keys' bytes, whatever the order in which they were written.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_listing_is_in_the_order_of_the_keys_whatever_the_order_of_their_writes() {
    let made = TestFolder::new().unwrap();
    suite::a_listing_is_in_the_order_of_the_keys_whatever_the_order_of_their_writes(
        &made.store().unwrap(),
    )
    .await;
}

/// A listing's prefix is text: it may end inside a segment, and it finds only the keys whose text begins with all of it.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_listing_takes_a_prefix_of_text_that_may_end_inside_a_segment() {
    let made = TestFolder::new().unwrap();
    suite::a_listing_takes_a_prefix_of_text_that_may_end_inside_a_segment(&made.store().unwrap())
        .await;
}

/// A get reads the bytes that a put wrote, and a head their size.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_get_and_a_head_read_what_a_put_wrote() {
    let made = TestFolder::new().unwrap();
    suite::a_get_and_a_head_read_what_a_put_wrote(&made.store().unwrap()).await;
}

/// A get and a head of a key that holds no object answer `None`, as a value.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_get_and_a_head_of_a_key_that_holds_no_object_answer_none() {
    let made = TestFolder::new().unwrap();
    suite::a_get_and_a_head_of_a_key_that_holds_no_object_answer_none(&made.store().unwrap()).await;
}

/// A delete leaves the key holding no object, and a delete of a key that holds none is no failure.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_delete_leaves_no_object_and_a_second_is_no_failure() {
    let made = TestFolder::new().unwrap();
    suite::a_delete_leaves_no_object_and_a_second_is_no_failure(&made.store().unwrap()).await;
}

/// A key whose last segment is of the longest length is put, read, listed and deleted, as any other.
///
/// Scenario: the suite's clause of that name, on a store in an empty test folder.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_key_whose_last_segment_is_the_longest_is_put_read_listed_and_deleted() {
    let made = TestFolder::new().unwrap();
    suite::a_key_whose_last_segment_is_the_longest_is_put_read_listed_and_deleted(
        &made.store().unwrap(),
    )
    .await;
}

/// A folder keeps its objects past the store that wrote them.
///
/// Scenario: a store in an empty test folder creates `seals/a/index.json`, and is dropped; a second store is made on the same folder.
///
/// Expected behavior:
/// - the second store reads the object's bytes, and lists its key.
#[tokio::test]
async fn a_second_store_on_the_folder_reads_what_the_first_wrote() {
    let made = TestFolder::new().unwrap();
    let key = Key::read("seals/a/index.json").unwrap();
    let first = made.store().unwrap();
    let written = first.put(&key, b"{}".to_vec(), Mode::Create).await.unwrap();
    assert_eq!(written, Put::Written);
    drop(first);

    let second = Folder::at(made.path()).unwrap();
    assert_eq!(second.get(&key).await.unwrap(), Some(b"{}".to_vec()));
    assert_eq!(second.list("seals/").await.unwrap(), vec![key]);
}

/// A delete removes the folders that it leaves empty, so that a key that was a segment of the deleted one can hold an object.
///
/// Scenario: a store in an empty test folder creates `runs/a/b/c`, deletes it, then creates `runs/a`.
///
/// Expected behavior:
/// - the create of `runs/a` is written, and a get reads its bytes;
/// - a listing of `runs/` answers `runs/a` alone.
#[tokio::test]
async fn a_delete_leaves_no_empty_folder_in_the_way_of_a_key() {
    let made = TestFolder::new().unwrap();
    let store = made.store().unwrap();
    let (deep, short) = (
        Key::read("runs/a/b/c").unwrap(),
        Key::read("runs/a").unwrap(),
    );
    let first = store.put(&deep, b"x".to_vec(), Mode::Create).await.unwrap();
    assert_eq!(first, Put::Written);
    store.delete(&deep).await.unwrap();

    let second = store
        .put(&short, b"y".to_vec(), Mode::Create)
        .await
        .unwrap();
    assert_eq!(second, Put::Written);
    assert_eq!(store.get(&short).await.unwrap(), Some(b"y".to_vec()));
    assert_eq!(store.list("runs/").await.unwrap(), vec![short]);
}

/// A store is made only on a folder that exists.
///
/// Scenario: a store is asked for at a path inside an empty test folder, where nothing is.
///
/// Expected behavior:
/// - it is a failure, and no store.
#[test]
fn a_store_on_a_folder_that_does_not_exist_is_a_failure() {
    let made = TestFolder::new().unwrap();
    assert!(Folder::at(&made.path().join("absent")).is_err());
}
