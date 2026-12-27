// SPDX-License-Identifier: Apache-2.0
//! A server that outlived its caller, as one whose caller was killed does, and what the next start does with it.

use firstorder_postgres_server::{Leftover, NotStarted, TestFolders};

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
