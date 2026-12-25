// SPDX-License-Identifier: Apache-2.0
//! The store in memory, held to each clause of the suite, each on an empty store of its own.

use firstorder_objects::Memory;

use crate::suite;

/// A create of a key that holds an object changes nothing, and answers that the key held one.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so() {
    suite::a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so(&Memory::new()).await;
}

/// Of two creates of one key at once, exactly one writes, and a get reads its bytes.
///
/// Scenario: the suite's clause of that name, on an empty store in memory, in the suite's rounds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_creates_of_one_key_at_once_one_writes() {
    suite::of_two_creates_of_one_key_at_once_one_writes(&Memory::new(), suite::ROUNDS).await;
}

/// An overwrite replaces the object that the key holds, and writes one where it holds none.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_overwrite_replaces_the_object() {
    suite::an_overwrite_replaces_the_object(&Memory::new()).await;
}

/// A listing answers in the order of the keys' bytes, whatever the order in which they were written.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_listing_is_in_the_order_of_the_keys_whatever_the_order_of_their_writes() {
    suite::a_listing_is_in_the_order_of_the_keys_whatever_the_order_of_their_writes(&Memory::new())
        .await;
}

/// A listing's prefix is text: it may end inside a segment, and it finds only the keys whose text begins with all of it.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_listing_takes_a_prefix_of_text_that_may_end_inside_a_segment() {
    suite::a_listing_takes_a_prefix_of_text_that_may_end_inside_a_segment(&Memory::new()).await;
}

/// A get reads the bytes that a put wrote, and a head their size.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_get_and_a_head_read_what_a_put_wrote() {
    suite::a_get_and_a_head_read_what_a_put_wrote(&Memory::new()).await;
}

/// A get and a head of a key that holds no object answer `None`, as a value.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_get_and_a_head_of_a_key_that_holds_no_object_answer_none() {
    suite::a_get_and_a_head_of_a_key_that_holds_no_object_answer_none(&Memory::new()).await;
}

/// A delete leaves the key holding no object, and a delete of a key that holds none is no failure.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_delete_leaves_no_object_and_a_second_is_no_failure() {
    suite::a_delete_leaves_no_object_and_a_second_is_no_failure(&Memory::new()).await;
}

/// A key whose last segment is of the longest length is put, read, listed and deleted, as any other.
///
/// Scenario: the suite's clause of that name, on an empty store in memory.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_key_whose_last_segment_is_the_longest_is_put_read_listed_and_deleted() {
    suite::a_key_whose_last_segment_is_the_longest_is_put_read_listed_and_deleted(&Memory::new())
        .await;
}
