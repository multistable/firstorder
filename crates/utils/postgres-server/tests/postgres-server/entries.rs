// SPDX-License-Identifier: Apache-2.0
//! What an archive holds: the entries that are unpacked, and those for which the whole archive is refused.

use firstorder_postgres_server::{Answer, NotUnpacked, TestCache, TestEntry, TestHost, packed};

use crate::given::{KEPT, NAME, PROGRAM, TEXT, archive_with, one_byte_changed};

/// An archive that holds an entry which could leave the archive's own folder is refused whole, and none of it is unpacked.
///
/// Scenario: for each entry of the list below, an empty cache, and a host that serves the archive of the build's entries and then that one, pinned as it is: a file above the folder, one at an absolute path, one in another folder; a symbolic link that leads up, one that leads up past a name, one to an absolute path; a hard link to a file above the folder, and to one in another folder; and a named pipe.
///
/// Expected behavior:
/// - the refusal names that entry's path as the archive gives it;
/// - the cache holds the archive alone, and no folder of the build.
#[test]
fn an_archive_with_an_entry_that_could_leave_its_folder_is_refused_whole() {
    let link = "postgresql-1.0.0-test/bin/link";
    let (text, mode) = (TEXT, 0o644);
    for (entry, path) in [
        (
            file("postgresql-1.0.0-test/../out", text, mode),
            "postgresql-1.0.0-test/../out",
        ),
        (
            file("/postgresql-1.0.0-test/out", text, mode),
            "/postgresql-1.0.0-test/out",
        ),
        (file("another/out", text, mode), "another/out"),
        (
            TestEntry::Link {
                path: link,
                to: "../../out",
            },
            link,
        ),
        (
            TestEntry::Link {
                path: link,
                to: "postgres/../../out",
            },
            link,
        ),
        (
            TestEntry::Link {
                path: link,
                to: "/etc",
            },
            link,
        ),
        (
            TestEntry::HardLink {
                path: link,
                to: "postgresql-1.0.0-test/../out",
            },
            link,
        ),
        (
            TestEntry::HardLink {
                path: link,
                to: "another/out",
            },
            link,
        ),
        (TestEntry::Pipe { path: link }, link),
    ] {
        assert_refused_by_its_entry(archive_with(&[entry]), path);
    }
}

/// An archive whose one folder is no folder is refused, since a link of that name would lead out of its own place in the cache.
///
/// Scenario: for a symbolic link and for a file, each of the archive's own name, an empty cache, and a host that serves the archive of that entry alone, pinned as it is.
///
/// Expected behavior:
/// - the refusal names the entry;
/// - the cache holds the archive alone.
#[test]
fn an_archive_whose_own_folder_is_a_link_or_a_file_is_refused() {
    for entry in [
        TestEntry::Link {
            path: NAME,
            to: "another",
        },
        file(NAME, TEXT, 0o644),
    ] {
        assert_refused_by_its_entry(packed(&[entry]).unwrap(), NAME);
    }
}

/// A link that stays in the archive's folder is unpacked, and leads to its file.
///
/// Scenario: an empty cache; an archive with a symbolic link to the program beside it, and a hard link to the program from another folder.
///
/// Expected behavior:
/// - each link reads as the program's text.
#[test]
fn a_link_that_stays_in_the_folder_is_unpacked() {
    let cache = TestCache::new().unwrap();
    let bytes = archive_with(&[
        TestEntry::Link {
            path: "postgresql-1.0.0-test/bin/postmaster",
            to: "postgres",
        },
        TestEntry::HardLink {
            path: "postgresql-1.0.0-test/share/second",
            to: PROGRAM,
        },
    ]);
    let host = TestHost::new(NAME, bytes, vec![Answer::Whole]).unwrap();

    host.archive().unpacked(cache.path()).unwrap();

    for link in ["bin/postmaster", "share/second"] {
        let read = cache.read(&format!("{NAME}/{link}")).unwrap();
        assert_eq!(read, TEXT.as_bytes(), "{link}");
    }
}

/// No unpacked file runs as another user than the one that starts it.
///
/// Scenario: an empty cache; an archive with a file of the mode 4755, which asks to run as its owner.
///
/// Expected behavior:
/// - the file's mode is 755.
#[test]
fn an_unpacked_file_never_runs_as_its_owner() {
    let cache = TestCache::new().unwrap();
    let path = "postgresql-1.0.0-test/bin/owned";
    let bytes = archive_with(&[file(path, TEXT, 0o4755)]);
    let host = TestHost::new(NAME, bytes, vec![Answer::Whole]).unwrap();

    host.archive().unpacked(cache.path()).unwrap();

    assert_eq!(cache.mode(path).unwrap(), 0o755);
}

/// An archive is checked before anything in it is read.
///
/// Scenario: an empty cache; an archive with an entry that would be refused; a host that serves it with one byte changed.
///
/// Expected behavior:
/// - the refusal is of the digest, and not of the entry.
#[test]
fn an_archive_is_checked_before_its_entries_are_read() {
    let cache = TestCache::new().unwrap();
    let bytes = archive_with(&[file("another/out", TEXT, 0o644)]);
    let changed = one_byte_changed(bytes.clone());
    let host = TestHost::new(NAME, bytes, vec![Answer::Instead(changed)]).unwrap();

    let refused = host.archive().unpacked(cache.path()).unwrap_err();

    assert!(
        matches!(refused, NotUnpacked::AnotherDigest { .. }),
        "{refused}"
    );
}

/// An archive that is what is pinned, and that does not read as an archive, is refused as such, and none of it is unpacked.
///
/// Scenario: an empty cache; a host that serves a text of its own under the archive's name, pinned as it is.
///
/// Expected behavior:
/// - the refusal says that the archive does not read;
/// - the cache holds what was fetched alone.
#[test]
fn an_archive_that_does_not_read_is_refused() {
    let cache = TestCache::new().unwrap();
    let bytes = b"no archive".to_vec();
    let host = TestHost::new(NAME, bytes, vec![Answer::Whole]).unwrap();

    let refused = host.archive().unpacked(cache.path()).unwrap_err();

    assert!(matches!(refused, NotUnpacked::Unread { .. }), "{refused}");
    assert_eq!(cache.names().unwrap(), [KEPT]);
}

/// Returns the file `path` of the mode `mode`, which holds `text`.
fn file<'a>(path: &'a str, text: &'a str, mode: u32) -> TestEntry<'a> {
    TestEntry::File { path, text, mode }
}

/// Asserts that the archive `bytes`, served whole and pinned as it is, is refused by its entry at `path`, and that the cache then holds the archive alone.
fn assert_refused_by_its_entry(bytes: Vec<u8>, path: &str) {
    let cache = TestCache::new().unwrap();
    let host = TestHost::new(NAME, bytes, vec![Answer::Whole]).unwrap();
    let pinned = host.archive();

    assert_eq!(
        pinned.unpacked(cache.path()),
        Err(NotUnpacked::Stray {
            address: pinned.address().to_owned(),
            entry: path.to_owned(),
        })
    );
    assert_eq!(cache.names().unwrap(), [KEPT]);
}
