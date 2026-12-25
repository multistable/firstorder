// SPDX-License-Identifier: Apache-2.0
//! The clauses of a get, a head and a delete: what a put wrote, and a key that holds no object.

use firstorder_objects::{Key, Mode, Objects, Put, Size};

use super::given::key;

/// A get reads the bytes that a put wrote, and a head their size.
///
/// Scenario: an empty store creates `seals/a/index.json` with seven bytes, and `seals/a/empty` with none.
///
/// Expected behavior:
/// - a get of each reads its bytes, the empty object as empty and not as absent;
/// - a head of each says 7 and 0.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_get_and_a_head_read_what_a_put_wrote<O: Objects>(objects: &O) {
    let (full, empty) = (key("seals/a/index.json"), key("seals/a/empty"));
    let first = objects
        .put(&full, b"{\"a\":1}".to_vec(), Mode::Create)
        .await
        .unwrap();
    let second = objects.put(&empty, Vec::new(), Mode::Create).await.unwrap();
    assert_eq!([first, second], [Put::Written; 2]);

    assert_eq!(
        objects.get(&full).await.unwrap(),
        Some(b"{\"a\":1}".to_vec())
    );
    assert_eq!(objects.get(&empty).await.unwrap(), Some(Vec::new()));
    assert_eq!(objects.head(&full).await.unwrap(), Some(Size::of(7)));
    assert_eq!(objects.head(&empty).await.unwrap(), Some(Size::of(0)));
}

/// A get and a head of a key that holds no object answer `None`, as a value: under a segment that holds other objects, and where nothing was written.
///
/// Scenario: an empty store creates `log/a`, then gets and heads `log/b`, `log/a/b` and `other`.
///
/// Expected behavior:
/// - each get and each head answers `None`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_get_and_a_head_of_a_key_that_holds_no_object_answer_none<O: Objects>(
    objects: &O,
) {
    let put = objects
        .put(&key("log/a"), b"x".to_vec(), Mode::Create)
        .await
        .unwrap();
    assert_eq!(put, Put::Written);

    for text in ["log/b", "log/a/b", "other"] {
        assert_eq!(objects.get(&key(text)).await.unwrap(), None, "get {text}");
        assert_eq!(objects.head(&key(text)).await.unwrap(), None, "head {text}");
    }
}

/// A delete leaves the key holding no object, and a delete of a key that holds none is no failure.
///
/// Scenario: an empty store creates `tables/t/parts/1`, deletes it twice, then deletes `nothing`, which it never held; then it creates `tables/t/parts/1` again.
///
/// Expected behavior:
/// - each delete answers alike, with no failure;
/// - after the first, a get answers `None` and a listing of `tables/` is empty;
/// - the create after them is written.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_delete_leaves_no_object_and_a_second_is_no_failure<O: Objects>(objects: &O) {
    let at = key("tables/t/parts/1");
    let put = objects.put(&at, b"x".to_vec(), Mode::Create).await.unwrap();
    assert_eq!(put, Put::Written);

    objects.delete(&at).await.unwrap();
    assert_eq!(objects.get(&at).await.unwrap(), None);
    assert_eq!(objects.list("tables/").await.unwrap(), Vec::new());
    objects.delete(&at).await.unwrap();
    objects.delete(&key("nothing")).await.unwrap();

    let again = objects.put(&at, b"y".to_vec(), Mode::Create).await.unwrap();
    assert_eq!(again, Put::Written);
}

/// A key whose last segment is of the longest length is put, read, listed and deleted, as any other.
///
/// Scenario: an empty store creates `seals/` and a segment of `Key::LONGEST_SEGMENT` bytes, overwrites it, reads it, lists `seals/` and deletes it.
///
/// Expected behavior:
/// - the create and the overwrite are written;
/// - a get reads the overwrite's bytes, and a head their size;
/// - a listing of `seals/` answers the key alone;
/// - after the delete, a get answers `None`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_key_whose_last_segment_is_the_longest_is_put_read_listed_and_deleted<
    O: Objects,
>(
    objects: &O,
) {
    let at = key(&format!("seals/{}", "s".repeat(Key::LONGEST_SEGMENT)));
    let created = objects.put(&at, b"x".to_vec(), Mode::Create).await.unwrap();
    let overwritten = objects
        .put(&at, b"yz".to_vec(), Mode::Overwrite)
        .await
        .unwrap();
    assert_eq!([created, overwritten], [Put::Written; 2]);

    assert_eq!(objects.get(&at).await.unwrap(), Some(b"yz".to_vec()));
    assert_eq!(objects.head(&at).await.unwrap(), Some(Size::of(2)));
    assert_eq!(objects.list("seals/").await.unwrap(), vec![at.clone()]);

    objects.delete(&at).await.unwrap();
    assert_eq!(objects.get(&at).await.unwrap(), None);
}
