// SPDX-License-Identifier: Apache-2.0
//! The clauses of a put: a create where the key holds an object, two creates at once, and an overwrite.

use firstorder_objects::{Mode, Objects, Put};

use super::given::key;

/// A create of a key that holds an object changes nothing, and answers that the key held one.
///
/// Scenario: an empty store creates `log/a` with `first`, then creates it again with `second`.
///
/// Expected behavior:
/// - the first create is written, and the second is present;
/// - a get of `log/a` reads `first`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_create_of_a_key_that_holds_an_object_changes_nothing_and_says_so<
    O: Objects,
>(
    objects: &O,
) {
    let at = key("log/a");

    let first = objects
        .put(&at, b"first".to_vec(), Mode::Create)
        .await
        .unwrap();
    let second = objects
        .put(&at, b"second".to_vec(), Mode::Create)
        .await
        .unwrap();

    assert_eq!([first, second], [Put::Written, Put::Present]);
    assert_eq!(objects.get(&at).await.unwrap(), Some(b"first".to_vec()));
}

/// Of two creates of one key at once, exactly one writes, and a get reads its bytes.
///
/// Scenario: an empty store is asked to create `manifests/1` with `one` and with `two`, both at once, sixteen times over, each time under a key of its own.
///
/// Expected behavior:
/// - each time, one create is written and the other is present;
/// - a get reads the bytes of the one that was written.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn of_two_creates_of_one_key_at_once_one_writes<O: Objects>(objects: &O) {
    for round in 0..16 {
        let at = key(&format!("manifests/{round}"));

        let (one, two) = tokio::join!(
            objects.put(&at, b"one".to_vec(), Mode::Create),
            objects.put(&at, b"two".to_vec(), Mode::Create),
        );
        let (one, two) = (one.unwrap(), two.unwrap());

        let winner = match (one, two) {
            (Put::Written, Put::Present) => b"one".to_vec(),
            (Put::Present, Put::Written) => b"two".to_vec(),
            (Put::Written, Put::Written) | (Put::Present, Put::Present) => {
                panic!(
                    "round {round}: one create writes, and the other finds it, but they answered {one:?} and {two:?}"
                )
            }
        };
        assert_eq!(
            objects.get(&at).await.unwrap(),
            Some(winner),
            "round {round}"
        );
    }
}

/// An overwrite replaces the object that the key holds, and writes one where it holds none.
///
/// Scenario: an empty store overwrites `tables/t` with `old`, then with `new`.
///
/// Expected behavior:
/// - both overwrites are written;
/// - a get reads `new`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn an_overwrite_replaces_the_object<O: Objects>(objects: &O) {
    let at = key("tables/t");

    let first = objects
        .put(&at, b"old".to_vec(), Mode::Overwrite)
        .await
        .unwrap();
    let second = objects
        .put(&at, b"new".to_vec(), Mode::Overwrite)
        .await
        .unwrap();

    assert_eq!([first, second], [Put::Written, Put::Written]);
    assert_eq!(objects.get(&at).await.unwrap(), Some(b"new".to_vec()));
}
