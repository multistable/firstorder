// SPDX-License-Identifier: Apache-2.0
//! A server that outlived its caller, as one whose caller was killed does, and what the next start does with it.

use firstorder_postgres_server::{Folders, Leftover, NotStarted, Server, TestFolders};

/// A server that outlived its caller is ended before the next one starts on the same data.
///
/// Scenario: a server is started and left by its caller; a server is started on the same folders.
///
/// Expected behavior:
/// - the leftover hears SIGINT, and has ended before the second server starts;
/// - the second is another process, over the same cluster.
#[test]
fn a_leftover_server_is_ended_before_the_next_starts() {
    let test = TestFolders::new().unwrap();
    let mut leftover = Leftover::of(test.start().unwrap());
    let first = leftover.id();
    assert!(!leftover.ended().unwrap());

    let _server = test.start().unwrap();

    assert!(leftover.ended().unwrap());
    let second = test.lines("data/pgdata/postmaster.pid").unwrap().remove(0);
    assert_eq!(
        test.lines("ran").unwrap(),
        [
            "version".to_owned(),
            "initdb".to_owned(),
            format!("serves {first}"),
            "version".to_owned(),
            format!("INT {first}"),
            format!("serves {second}"),
        ]
    );
    assert_ne!(second, first.to_string());
}

/// A leftover is known by its cluster's folder, whichever build it is of.
///
/// Scenario: a leftover of one build; a start on the same folders with another build, as after a program that pins a newer one took the place of the one that was killed.
///
/// Expected behavior:
/// - the start is made, and the leftover heard SIGINT and has ended.
#[test]
fn a_leftover_of_another_build_is_ended() {
    let test = TestFolders::new().unwrap();
    let mut leftover = Leftover::of(test.start_with_another_build().unwrap());

    let _server = test.start().unwrap();

    assert!(leftover.ended().unwrap());
    let heard = format!("INT {}", leftover.id());
    assert!(test.lines("ran").unwrap().contains(&heard));
}

/// A leftover that its cluster does not name is sent nothing, and the data folder is in use until it ends.
///
/// Scenario: a leftover whose cluster's `postmaster.pid` is absent, as while a cluster is made; or is empty, or holds in place of the process's id a word, a zero, the id with a sign before it, which is a group's, or a number that no process has; a start on the same folders for each.
///
/// Expected behavior:
/// - each start is refused as in use;
/// - the leftover hears nothing, and still runs.
#[test]
fn a_leftover_that_is_not_named_is_sent_nothing() {
    let test = TestFolders::new().unwrap();
    let mut leftover = Leftover::of(test.start().unwrap());
    let group = format!("-{}", leftover.id());
    let named = "data/pgdata/postmaster.pid";
    let in_use = NotStarted::InUse {
        folder: test.folders().data.clone(),
    };

    for text in ["", "no number", "0", &group, "4000000000"] {
        test.root().write(named, text.as_bytes()).unwrap();
        assert_eq!(test.start().unwrap_err(), in_use, "{text:?}");
    }
    test.remove(named).unwrap();
    assert_eq!(test.start().unwrap_err(), in_use, "no file");

    assert!(!leftover.ended().unwrap());
    let heard = format!("INT {}", leftover.id());
    assert!(!test.lines("ran").unwrap().contains(&heard));
}

/// A leftover is known by its cluster's folder, however a caller spells the path to it.
///
/// Scenario: a leftover on a data folder whose name holds a space and a letter past ASCII; a start that names the same folder by a link to it.
///
/// Expected behavior:
/// - the start is made, and the leftover heard SIGINT and has ended.
#[test]
fn a_leftover_is_known_by_another_spelling_of_its_folder() {
    let test = TestFolders::new().unwrap();
    let within = |name: &str| Folders {
        data: test.root().path().join(name),
        ..test.folders().clone()
    };
    let mut leftover = Leftover::of(test.start_in(&within("d\u{e9} ta")).unwrap());
    test.link("linked", "d\u{e9} ta").unwrap();

    let _server = test.start_in(&within("linked")).unwrap();

    assert!(leftover.ended().unwrap());
    let heard = format!("INT {}", leftover.id());
    assert!(test.lines("ran").unwrap().contains(&heard));
}

/// A process that the cluster's file names, and that serves another cluster, is sent nothing, though it runs the same build.
///
/// Scenario: two test folders, with a leftover in the first and a running server in the second; the second's id stands in the first's `postmaster.pid`, as where the number of a server that was killed has gone to another process; a start on the first.
///
/// Expected behavior:
/// - the start is refused as in use, and does not wait;
/// - the leftover and the other server both hear nothing, and the leftover still runs.
#[test]
fn a_server_of_another_folder_is_sent_nothing() {
    let (test, other) = (TestFolders::new().unwrap(), TestFolders::new().unwrap());
    let named = "data/pgdata/postmaster.pid";
    let mut leftover = Leftover::of(test.start().unwrap());
    let _server = other.start().unwrap();
    let id = other.lines(named).unwrap().remove(0);
    test.root().write(named, id.as_bytes()).unwrap();

    let refused = test.start().unwrap_err();

    let folder = test.folders().data.clone();
    assert_eq!(refused, NotStarted::InUse { folder });
    assert!(!leftover.ended().unwrap());
    for ran in [test.lines("ran").unwrap(), other.lines("ran").unwrap()] {
        assert!(!ran.iter().any(|line| line.starts_with("INT")), "{ran:?}");
    }
}

/// Starts a server on the data folder `name` of `test`, writes its id where the cluster of `data` names its own server, and returns it.
fn named_in_the_leftovers_place(test: &TestFolders, name: &str) -> Server {
    let folders = Folders {
        data: test.root().path().join(name),
        ..test.folders().clone()
    };
    let server = test.start_in(&folders).unwrap();
    let id = test.lines(&format!("{name}/pgdata/postmaster.pid"));
    let id = id.unwrap().remove(0);
    test.root()
        .write("data/pgdata/postmaster.pid", id.as_bytes())
        .unwrap();
    server
}

/// A cluster's folder whose path only begins with this one's is another cluster.
///
/// Scenario: a leftover on the cluster `data/pgdata`, and a running server on `data/pgdata2/pgdata`, whose id stands in the leftover's `postmaster.pid`; a start on the leftover's folder.
///
/// Expected behavior:
/// - the start is refused as in use;
/// - neither server hears anything.
#[test]
fn a_folder_that_begins_with_the_clusters_is_another() {
    let test = TestFolders::new().unwrap();
    let mut leftover = Leftover::of(test.start().unwrap());
    let _server = named_in_the_leftovers_place(&test, "data/pgdata2");

    let refused = test.start().unwrap_err();

    let folder = test.folders().data.clone();
    assert_eq!(refused, NotStarted::InUse { folder });
    assert!(!leftover.ended().unwrap());
    let ran = test.lines("ran").unwrap();
    assert!(!ran.iter().any(|line| line.starts_with("INT")), "{ran:?}");
}

/// A space in a folder's name does not end it, where the system says a process's words with a space between them.
///
/// Scenario: a leftover on the cluster `data/pgdata`, and a running server on `data/pgdata 2/pgdata`, whose id stands in the leftover's `postmaster.pid`; a start on the leftover's folder.
///
/// Expected behavior:
/// - the start is refused as in use;
/// - neither server hears anything.
#[test]
fn a_folder_that_goes_on_after_a_space_is_another() {
    let test = TestFolders::new().unwrap();
    let mut leftover = Leftover::of(test.start().unwrap());
    let _server = named_in_the_leftovers_place(&test, "data/pgdata 2");

    let refused = test.start().unwrap_err();

    let folder = test.folders().data.clone();
    assert_eq!(refused, NotStarted::InUse { folder });
    assert!(!leftover.ended().unwrap());
    let ran = test.lines("ran").unwrap();
    assert!(!ran.iter().any(|line| line.starts_with("INT")), "{ran:?}");
}
