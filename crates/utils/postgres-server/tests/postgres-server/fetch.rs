// SPDX-License-Identifier: Apache-2.0
//! An archive that the cache does not hold: fetched, and taken only where it is what is pinned.

use firstorder_postgres_server::{Answer, NotUnpacked, TestCache, TestHost};

use crate::given::{KEPT, NAME, NOTHING, PROGRAM, TEXT, archive, one_byte_changed};

/// An archive that no cache holds is fetched, kept as it was fetched, and unpacked into a folder of its own name.
///
/// Scenario: an empty cache; a host that serves the archive whole.
///
/// Expected behavior:
/// - the answer is the folder of the archive's name under the cache;
/// - the program stands in it, with its text, as a file that can be run;
/// - the cache holds that folder and the archive's own bytes, and nothing else.
#[test]
fn an_archive_is_fetched_kept_and_unpacked() {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::Whole]).unwrap();

    let folder = host.archive().unpacked(cache.path()).unwrap();

    assert_eq!(folder, cache.path().join(NAME));
    assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes());
    assert_eq!(cache.mode(PROGRAM).unwrap(), 0o755);
    assert_eq!(cache.names().unwrap(), [NAME, KEPT]);
    assert_eq!(cache.read(KEPT).unwrap(), archive());
}

/// The host may lead to another address, as the maker's does.
///
/// Scenario: an empty cache; a host that answers first with another address of its own, and there with the archive.
///
/// Expected behavior:
/// - the archive is unpacked, after two requests.
#[test]
fn an_answer_that_leads_elsewhere_is_followed() {
    let cache = TestCache::new().unwrap();
    let answers = vec![Answer::Elsewhere, Answer::Whole];
    let host = TestHost::new(NAME, archive(), answers).unwrap();

    host.archive().unpacked(cache.path()).unwrap();

    assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes());
    assert_eq!(host.asked(), 2);
}

/// An archive that differs from the pinned one by a byte is refused, though it would unpack, and is not kept.
///
/// Scenario: an empty cache; a host that serves the archive with one byte changed that its unpacking does not read.
///
/// Expected behavior:
/// - the refusal says that the digest is another, and names the address, the pinned digest and the one found;
/// - the cache is left empty.
#[test]
fn an_archive_with_one_byte_changed_is_refused_and_not_kept() {
    let cache = TestCache::new().unwrap();
    let changed = one_byte_changed(archive());
    let other = TestHost::new(NAME, changed.clone(), Vec::new()).unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::Instead(changed)]).unwrap();
    let pinned = host.archive();

    assert_eq!(
        pinned.unpacked(cache.path()),
        Err(NotUnpacked::AnotherDigest {
            address: pinned.address().to_owned(),
            pinned: pinned.digest().to_owned(),
            found: other.archive().digest().to_owned(),
        })
    );
    assert_eq!(cache.names().unwrap(), NOTHING);
}

/// The digest that an archive is checked by is its SHA-256, in lower-case hexadecimal digits.
///
/// Scenario: an empty cache; a host whose archive is the three bytes `abd`, and that serves `abc`, the first example of the standard that defines SHA-256, FIPS 180.
///
/// Expected behavior:
/// - the refusal says that the digest found is the one that the standard gives for `abc`.
#[test]
fn the_digest_of_an_archive_is_its_sha_256() {
    let cache = TestCache::new().unwrap();
    let answers = vec![Answer::Instead(b"abc".to_vec())];
    let host = TestHost::new(NAME, b"abd".to_vec(), answers).unwrap();
    let pinned = host.archive();

    assert_eq!(
        pinned.unpacked(cache.path()),
        Err(NotUnpacked::AnotherDigest {
            address: pinned.address().to_owned(),
            pinned: pinned.digest().to_owned(),
            found: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned(),
        })
    );
}

/// An answer longer than the pinned archive is refused by its size, and is not kept.
///
/// Scenario: an empty cache; a host that serves the archive and one byte more.
///
/// Expected behavior:
/// - the refusal says that the size is another, and names the address and the pinned size;
/// - the cache is left empty.
#[test]
fn an_answer_longer_than_the_archive_is_refused_by_its_size() {
    let cache = TestCache::new().unwrap();
    let longer = [archive(), b"+".to_vec()].concat();
    let host = TestHost::new(NAME, archive(), vec![Answer::Instead(longer)]).unwrap();
    let pinned = host.archive();

    assert_eq!(
        pinned.unpacked(cache.path()),
        Err(NotUnpacked::AnotherSize {
            address: pinned.address().to_owned(),
            pinned: pinned.size(),
        })
    );
    assert_eq!(cache.names().unwrap(), NOTHING);
}

/// Of an answer that goes on past the archive, the pinned size and one byte are read, and no more.
///
/// Scenario: an empty cache; a host whose answer is cut off after the archive and one byte more, so that a client which reads on past that byte meets a failure.
///
/// Expected behavior:
/// - the refusal says that the size is another, and not that the answer was cut off;
/// - the cache is left empty.
#[test]
fn no_more_of_an_answer_is_read_than_the_size_and_one_byte() {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::GoesOn]).unwrap();
    let pinned = host.archive();

    assert_eq!(
        pinned.unpacked(cache.path()),
        Err(NotUnpacked::AnotherSize {
            address: pinned.address().to_owned(),
            pinned: pinned.size(),
        })
    );
    assert_eq!(cache.names().unwrap(), NOTHING);
}

/// A fetch that is cut off is never taken for the archive, whether or not the host said how long it would be.
///
/// Scenario: an empty cache; a host that ends its first answer halfway through the size that it gave, its second halfway with no size given, and serves its third whole; the archive is asked for three times.
///
/// Expected behavior:
/// - the first call says that the archive was not fetched, and the second that the size is another;
/// - after each of the two the cache is empty;
/// - the third call fetches again, and unpacks the archive.
#[test]
fn a_fetch_that_was_cut_off_is_never_taken_for_the_archive() {
    let cache = TestCache::new().unwrap();
    let answers = vec![Answer::CutOff, Answer::CutOffUnsaid, Answer::Whole];
    let host = TestHost::new(NAME, archive(), answers).unwrap();
    let pinned = host.archive();

    let first = pinned.unpacked(cache.path()).unwrap_err();
    assert!(matches!(first, NotUnpacked::NotFetched { .. }), "{first}");
    assert_eq!(cache.names().unwrap(), NOTHING);

    let second = pinned.unpacked(cache.path()).unwrap_err();
    assert!(
        matches!(second, NotUnpacked::AnotherSize { .. }),
        "{second}"
    );
    assert_eq!(cache.names().unwrap(), NOTHING);

    pinned.unpacked(cache.path()).unwrap();
    assert_eq!(cache.read(PROGRAM).unwrap(), TEXT.as_bytes());
    assert_eq!(host.asked(), 3);
}

/// A host that has no such archive, or that does not answer, is said to a person with the address that was asked.
///
/// Scenario: an empty cache; a host that answers its first request with the status 404, and ends the connection of the second with no answer.
///
/// Expected behavior:
/// - each call says that the archive was not fetched, at the archive's address;
/// - the first names the status.
#[test]
fn an_archive_that_no_host_gives_is_said_with_its_address() {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::Missing]).unwrap();
    let pinned = host.archive();
    let said = format!(
        "The archive of Postgres at `{}` was not fetched: ",
        pinned.address()
    );

    let missing = pinned.unpacked(cache.path()).unwrap_err().to_string();
    assert!(missing.starts_with(&said), "{missing}");
    assert!(missing.contains("404"), "{missing}");
    let unanswered = pinned.unpacked(cache.path()).unwrap_err().to_string();
    assert!(unanswered.starts_with(&said), "{unanswered}");
}

/// An archive that is fetched over HTTPS alone, as each of the maker's is, is asked for over nothing else.
///
/// Scenario: an empty cache; a host that would serve the archive over plain HTTP; the archive at that address, pinned as one of the maker's.
///
/// Expected behavior:
/// - the call says that the archive was not fetched;
/// - the host is never asked.
#[test]
fn an_archive_of_https_alone_is_never_asked_for_in_the_clear() {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, archive(), vec![Answer::Whole]).unwrap();

    let refused = host
        .archive_over_https_alone()
        .unpacked(cache.path())
        .unwrap_err();

    assert!(
        matches!(refused, NotUnpacked::NotFetched { .. }),
        "{refused}"
    );
    assert_eq!(host.asked(), 0);
}
