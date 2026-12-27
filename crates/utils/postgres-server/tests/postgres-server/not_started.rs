// SPDX-License-Identifier: Apache-2.0
//! Why a server is not started: each reason where it is met, and as a person reads it.

use std::path::PathBuf;

use firstorder_postgres_server::{Folders, NoBuild, NotStarted, NotUnpacked, TestFolders};

/// A data folder that another major version wrote is refused and left as it was.
///
/// Scenario: a data folder whose cluster says that version 16 wrote it, with a file of data; a start.
///
/// Expected behavior:
/// - the refusal names the folder and both versions;
/// - each file and each folder of it is as before, with the time of its last change, and nothing is added;
/// - no program is started.
#[test]
fn a_data_folder_of_another_major_version_is_left_as_it_was() {
    let test = TestFolders::new().unwrap();
    test.make("data/pgdata/base").unwrap();
    test.root()
        .write("data/pgdata/PG_VERSION", b"16\n")
        .unwrap();
    test.root().write("data/pgdata/base/1", b"rows").unwrap();
    let before = test.data().unwrap();

    let refused = test.start().unwrap_err();

    assert_eq!(
        refused,
        NotStarted::AnotherMajor {
            folder: test.folders().data.clone(),
            written: "16".to_owned(),
            pinned: "17".to_owned(),
        }
    );
    assert_eq!(test.data().unwrap(), before);
    assert_eq!(test.lines("ran").unwrap(), [""; 0]);
}

/// A cluster whose version cannot be read is taken neither for the pinned version's nor for none, and is left as it was.
///
/// Scenario: a cluster in which a folder stands in the place of the file that says the version; a start.
///
/// Expected behavior:
/// - the refusal names the data folder, and what the machine said;
/// - nothing in the folder is changed or added, and no program is started.
#[test]
fn a_cluster_whose_version_cannot_be_read_is_left_as_it_was() {
    let test = TestFolders::new().unwrap();
    test.make("data/pgdata/PG_VERSION").unwrap();
    let before = test.data().unwrap();

    let refused = test.start().unwrap_err();

    let folder = test.folders().data.clone();
    let why = "Is a directory (os error 21)".to_owned();
    assert_eq!(refused, NotStarted::Folder { folder, why });
    assert_eq!(test.data().unwrap(), before);
    assert_eq!(test.lines("ran").unwrap(), [""; 0]);
}

/// Root is refused before anything is written or fetched.
///
/// Scenario: a start by the user root, where the cache folder holds no build.
///
/// Expected behavior:
/// - the refusal is root's, and not the missing build's;
/// - there is no data folder and no socket folder.
#[test]
fn root_is_refused_before_anything_is_done() {
    let test = TestFolders::new().unwrap();
    test.take_the_build_out().unwrap();

    assert_eq!(test.start_as_root().unwrap_err(), NotStarted::Root);

    assert!(!test.holds("data"));
    assert!(!test.holds("socket"));
}

/// The path of a socket folder has a bound, and characters of its own, since the system bounds a socket's path and the address holds it.
///
/// Scenario: a socket folder whose path has the most bytes that the system leaves it, and one with a byte more; then one with a space, one with a comma and one that does not start at the root. The system keeps 104 bytes for a socket's path on macOS and 108 on Linux, of which `/.s.PGSQL.5432` and the zero after it take 15.
///
/// Expected behavior:
/// - a server starts in the first, and its address names it;
/// - each other is refused by its path and the bound, with nothing written.
#[test]
fn a_socket_folder_is_short_and_of_plain_characters() {
    let longest = if cfg!(target_os = "macos") { 89 } else { 93 };
    let test = TestFolders::new().unwrap();
    let within = |name: &str| Folders {
        socket: test.root().path().join(name),
        ..test.folders().clone()
    };
    let room = longest - test.root().path().as_os_str().len() - 1;
    let too_long = within(&"s".repeat(room + 1));
    let relative = Folders {
        socket: PathBuf::from("socket"),
        ..test.folders().clone()
    };

    for folders in [too_long, within("a b"), within("a,b"), relative] {
        let refused = test.start_in(&folders).unwrap_err();
        let folder = folders.socket;
        assert_eq!(refused, NotStarted::SocketFolder { folder, longest });
    }
    assert!(!test.holds("data"));

    let fits = within(&"s".repeat(room));
    let server = test.start_in(&fits).unwrap();
    let named = format!("host={}&", fits.socket.display());
    assert!(server.address().contains(&named), "{}", server.address());
}

/// A build that does not run on this machine, or is not the pinned one, is told apart from data that does not start, by the build's folder.
///
/// Scenario: a build whose server fails when it is asked for its version, one whose server is of version 17.1, and one that holds no program; a start for each.
///
/// Expected behavior:
/// - each refusal names the build's folder and what was seen;
/// - no cluster is made.
#[test]
fn a_build_that_does_not_run_is_named_by_its_folder() {
    let test = TestFolders::new().unwrap();
    let not_run = |why: &str| NotStarted::NotRun {
        folder: test.build(),
        why: why.to_owned(),
    };

    test.root().write("told", b"a library is missing").unwrap();
    assert_eq!(
        test.start().unwrap_err(),
        not_run(
            "asked for its version, it ended with exit status: 3, and said \"a library is missing\""
        )
    );
    test.root().write("told", b"another version").unwrap();
    assert_eq!(
        test.start().unwrap_err(),
        not_run("asked for its version, it said \"postgres (PostgreSQL) 17.1\", and not 17.11")
    );
    test.take_the_build_out().unwrap();
    test.make("cache/postgresql-stand-in").unwrap();
    assert_eq!(
        test.start().unwrap_err(),
        not_run("No such file or directory (os error 2)")
    );
    assert!(!test.holds("data/pgdata"));
    assert!(!test.holds("data/pgdata.new"));
}

/// A server that ends before it is ready is answered with its last twenty lines.
///
/// Scenario: a server that says `LOG:  starting PostgreSQL 17.11`, which is not yet that it is ready, then 25 lines, `line 1` to `line 25`, and ends with the status 1.
///
/// Expected behavior:
/// - the start is refused, and not made at the first line;
/// - the refusal names the program and its status, and holds `line 6` to `line 25`;
/// - the data folder is let go: a start whose server lives is made next.
#[test]
fn a_server_that_ends_first_is_answered_with_its_last_words() {
    let test = TestFolders::new().unwrap();
    test.root().write("told", b"the server ends").unwrap();

    let refused = test.start().unwrap_err();

    let words: Vec<_> = (6..=25).map(|line| format!("line {line}")).collect();
    assert_eq!(
        refused,
        NotStarted::Ended {
            program: "postgres",
            status: "exit status: 1".to_owned(),
            words: words.join("\n"),
        }
    );
    test.root().write("told", b"").unwrap();
    drop(test.start().unwrap());
}

/// A machine with no build, and a build that is not unpacked, are each answered with the reason of that step.
///
/// Scenario: a start on a machine that has no build; and one where the cache folder holds none, and nothing answers at the archive's address.
///
/// Expected behavior:
/// - the first holds why there is no build;
/// - the second holds that the archive was not fetched, and from where.
#[test]
fn a_build_that_is_not_had_is_answered_with_its_own_reason() {
    let test = TestFolders::new().unwrap();
    let none = NoBuild::Machine {
        system: "windows".to_owned(),
        processor: "x86_64".to_owned(),
    };
    let refused = test.start_with_no_build(none.clone()).unwrap_err();
    assert_eq!(refused, NotStarted::NoBuild(none));

    test.take_the_build_out().unwrap();
    assert_eq!(
        test.start().unwrap_err(),
        NotStarted::NotUnpacked(NotUnpacked::NotFetched {
            address: "http://127.0.0.1:1/postgresql-stand-in.tar.gz".to_owned(),
            why: "the connection failed (connection refused)".to_owned(),
        })
    );
}

/// A data folder that cannot be made is named, with what the machine said.
///
/// Scenario: a data folder under a file.
///
/// Expected behavior:
/// - the refusal names the folder, and says that what is above it is no folder.
#[test]
fn a_data_folder_that_cannot_be_used_is_named() {
    let test = TestFolders::new().unwrap();
    test.root().write("plain", b"").unwrap();
    let folder = test.root().path().join("plain/data");
    let folders = Folders {
        data: folder.clone(),
        ..test.folders().clone()
    };

    let why = "Not a directory (os error 20)".to_owned();
    assert_eq!(
        test.start_in(&folders).unwrap_err(),
        NotStarted::Folder { folder, why }
    );
}

/// A socket folder that cannot be made is named, with what the machine said, and no server is started.
///
/// Scenario: a socket folder under a file.
///
/// Expected behavior:
/// - the refusal names the socket folder, and not the data folder;
/// - the cluster was made, and no server was started over it.
#[test]
fn a_socket_folder_that_cannot_be_made_is_named() {
    let test = TestFolders::new().unwrap();
    test.root().write("plain", b"").unwrap();
    let folder = test.root().path().join("plain/socket");
    let folders = Folders {
        socket: folder.clone(),
        ..test.folders().clone()
    };

    let refused = test.start_in(&folders).unwrap_err();

    let why = "Not a directory (os error 20)".to_owned();
    assert_eq!(refused, NotStarted::Folder { folder, why });
    assert_eq!(test.lines("ran").unwrap(), ["version", "initdb"]);
}

/// Each reason is said to a person in full sentences, with the folder, the version or the program that it is about.
///
/// Scenario: a value of each case.
///
/// Expected behavior:
/// - each reads as its sentence below;
/// - the two that an earlier step gave read as that step says them.
#[test]
fn each_reason_is_said_in_full_sentences() {
    let (folder, why) = (PathBuf::from("/x"), "it is full".to_owned());
    let none = NoBuild::Loader {
        gnu: "/g",
        musl: "/m",
    };
    let cache = NotUnpacked::Cache {
        folder: folder.clone(),
        why: why.clone(),
    };
    for (reason, said) in [
        (
            NotStarted::Root,
            "Postgres does not run as root, and this program runs as root.",
        ),
        (
            NotStarted::NoBuild(none),
            "No build of Postgres runs on this machine: neither glibc's loader stands at `/g`, nor musl's at `/m`.",
        ),
        (
            NotStarted::NotUnpacked(cache),
            "The cache folder `/x` could not be used: it is full.",
        ),
        (
            NotStarted::SocketFolder {
                folder: PathBuf::from("/a b"),
                longest: 89,
            },
            "The folder `/a b` cannot hold the socket of Postgres: its path must start at the root, hold ASCII letters, digits, `.`, `-`, `_` and `/` alone, and have at most 89 bytes.",
        ),
        (
            NotStarted::AnotherMajor {
                folder: folder.clone(),
                written: "16".to_owned(),
                pinned: "17".to_owned(),
            },
            "The data folder `/x` was written by version 16 of Postgres, and this program runs version 17. The folder is left as it was.",
        ),
        (
            NotStarted::InUse {
                folder: folder.clone(),
            },
            "The data folder `/x` is in use: another program runs its Postgres, or what one that was killed left there has not ended yet.",
        ),
        (
            NotStarted::Folder {
                folder: folder.clone(),
                why: why.clone(),
            },
            "The folder `/x` could not be used: it is full.",
        ),
        (
            NotStarted::NotRun { folder, why },
            "The build of Postgres in `/x` does not run on this machine: it is full.",
        ),
        (
            NotStarted::Ended {
                program: "postgres",
                status: "exit status: 1".to_owned(),
                words: "one\ntwo".to_owned(),
            },
            "The program `postgres` of Postgres ended with exit status: 1 before its work was done. Its last words: \"one\\ntwo\".",
        ),
    ] {
        assert_eq!(reason.to_string(), said);
    }
}
