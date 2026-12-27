// SPDX-License-Identifier: Apache-2.0
//! What a cache holds already, and what a call takes from it.

use firstorder_postgres_server::{Answer, NotUnpacked, TestCache, TestEntry, TestHost};

use crate::given::{KEPT, NAME, NOTHING, PROGRAM, TEXT, archive, archive_with};

/// A build that stands unpacked is answered with nothing asked of any host.
///
/// Scenario: an empty cache; a host with one answer, the archive whole; the archive is asked for twice, and the cache's own copy of the archive is spoilt between the two.
///
/// Expected behavior:
/// - both calls answer the same folder;
/// - the host is asked once, and the spoilt copy stays as it is.
#[test]
fn a_second_call_asks_nobody() {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::Whole]).unwrap();
    let first = host.archive().unpacked(cache.path()).unwrap();
    cache.write(KEPT, b"spoilt").unwrap();

    let second = host.archive().unpacked(cache.path()).unwrap();

    assert_eq!(second, first);
    assert_eq!(host.asked(), 1);
    assert_eq!(cache.read(KEPT).unwrap(), b"spoilt");
}

/// An archive that the cache keeps is unpacked with nothing asked of any host, as on a machine with no network.
///
/// Scenario: a cache that holds the archive alone; a host with no answer.
///
/// Expected behavior:
/// - the program stands unpacked;
/// - the host is never asked.
#[test]
fn a_kept_archive_is_unpacked_with_no_network() {
    let cache = TestCache::new().unwrap();
    cache.write(KEPT, &archive()).unwrap();
    let host = TestHost::new(NAME, archive(), Vec::new()).unwrap();

    host.archive().unpacked(cache.path()).unwrap();

    assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes());
    assert_eq!(host.asked(), 0);
}

/// A kept archive that is not the pinned one is removed, and the archive is fetched again.
///
/// Scenario: a cache whose copy of the archive has its first half alone; a host that ends its first answer halfway, and serves the archive whole in its second; the archive is asked for twice.
///
/// Expected behavior:
/// - the first call says that the archive was not fetched, and leaves the cache empty;
/// - the second unpacks it, and the cache keeps the pinned bytes.
#[test]
fn a_kept_archive_that_does_not_fit_is_removed_and_fetched_again() {
    let cache = TestCache::new().unwrap();
    let whole = archive();
    cache.write(KEPT, &whole[..whole.len() / 2]).unwrap();
    let answers = vec![Answer::CutOff, Answer::Whole];
    let host = TestHost::new(NAME, archive(), answers).unwrap();

    let first = host.archive().unpacked(cache.path()).unwrap_err();
    assert!(matches!(first, NotUnpacked::NotFetched { .. }), "{first}");
    assert_eq!(cache.names().unwrap(), NOTHING);

    host.archive().unpacked(cache.path()).unwrap();
    assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes());
    assert_eq!(cache.read(KEPT).unwrap(), whole);
}

/// Of two calls at once on one cache, the slower takes the folder that the quicker made.
///
/// Scenario: an empty cache; a call's host does not answer until a second call, of a host of its own, has unpacked the same archive into the same cache.
///
/// Expected behavior:
/// - the first call answers the folder too;
/// - the cache holds the folder and the archive, and nothing of either call's own.
#[test]
fn of_two_calls_at_once_both_answer_the_folder() {
    let cache = TestCache::new().unwrap();
    let quick = TestHost::new(NAME, archive(), vec![Answer::Whole]).unwrap();
    let (quicker, shared) = (quick.archive(), cache.path().to_owned());
    let between = Answer::After(Box::new(move || {
        quicker.unpacked(&shared).unwrap();
    }));
    let slow = TestHost::new(NAME, archive(), vec![between]).unwrap();

    let folder = slow.archive().unpacked(cache.path()).unwrap();

    assert_eq!(folder, cache.path().join(NAME));
    assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes());
    assert_eq!((quick.asked(), slow.asked()), (1, 1));
    assert_eq!(cache.names().unwrap(), [NAME, KEPT]);
}

/// An unpacking that ends halfway leaves no folder that a later call would take for the build.
///
/// Scenario: an empty cache; an archive that fits, whose last entry stands under a file, so that it cannot be written once the entries before it are.
///
/// Expected behavior:
/// - the call says that the cache folder could not be used;
/// - the cache holds the archive alone.
#[test]
fn an_unpacking_that_ends_halfway_leaves_no_folder() {
    let cache = TestCache::new().unwrap();
    let under_a_file = TestEntry::File {
        path: "postgresql-1.0.0-test/bin/postgres/under",
        text: TEXT,
        mode: 0o644,
    };
    let bytes = archive_with(&[under_a_file]);
    let host = TestHost::new(NAME, bytes, vec![Answer::Whole]).unwrap();

    let refused = host.archive().unpacked(cache.path()).unwrap_err();

    assert!(matches!(refused, NotUnpacked::Cache { .. }), "{refused}");
    assert_eq!(cache.names().unwrap(), [KEPT]);
}

/// A cache folder that is absent is made, and one that cannot be made is said to a person by its path, before any host is asked.
///
/// Scenario: two caches under a test's folder that holds a file `plain`: `new/cache`, which is absent, and `plain/cache`, which stands under the file; a host with one answer, the archive whole.
///
/// Expected behavior:
/// - the archive is unpacked under the first;
/// - the second is refused by its path, and the host is not asked again.
#[test]
fn a_cache_folder_is_made_or_named_in_the_refusal() {
    let cache = TestCache::new().unwrap();
    cache.write("plain", b"").unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::Whole]).unwrap();

    let (absent, under_a_file) = (
        cache.path().join("new/cache"),
        cache.path().join("plain/cache"),
    );
    let folder = host.archive().unpacked(&absent).unwrap();
    assert_eq!(folder, absent.join(NAME));

    let refused = host.archive().unpacked(&under_a_file).unwrap_err();
    let said = format!(
        "The cache folder `{}` could not be used: ",
        under_a_file.display()
    );
    assert!(refused.to_string().starts_with(&said), "{refused}");
    assert_eq!(host.asked(), 1);
}
