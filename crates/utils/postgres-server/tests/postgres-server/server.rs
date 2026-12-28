// SPDX-License-Identifier: Apache-2.0
//! A server's start and its end, over stand-ins for the two programs of a build: what each is given, in which order they run, and how the server is ended.

use firstorder_postgres_server::{NotStarted, TestFolders};

/// A first start makes a cluster and starts its server, each program with the words and the variables that this crate states, and nothing of the caller's environment.
///
/// Scenario: folders of which the cache folder alone stands, with a build in it; a server is started.
///
/// Expected behavior:
/// - the build is asked for its version, then the cluster is made, then the server is started;
/// - the program that makes the cluster holds the server's lock as its standard input, through which it writes its name;
/// - the cluster is of UTF-8 text sorted by `C.UTF-8`, and lets in nobody by a port;
/// - the server is given its cluster by the whole path, with links resolved, listens on no port, on a socket that this user alone may open, and is not told to leave out its writes to the disk;
/// - what it says goes to its standard error, from a warning up and in English, whatever the cluster's own files say;
/// - each program has the variables that are stated for it and no other;
/// - the data folder and the socket folder are open to this user alone;
/// - the address names the socket folder, the user and the database, and no TLS.
#[test]
fn a_first_start_makes_the_cluster_and_starts_its_server() {
    let test = TestFolders::new().unwrap();
    let server = test.start().unwrap();
    let (data, socket) = (
        test.folders().data.display().to_string(),
        test.folders().socket.display().to_string(),
    );

    let id = test.lines("data/pgdata/postmaster.pid").unwrap().remove(0);
    assert_eq!(
        test.lines("ran").unwrap(),
        ["version", "initdb", &format!("serves {id}")]
    );
    assert_eq!(test.lines("data/server.lock").unwrap(), ["initdb"]);
    assert_eq!(
        test.lines("initdb.words").unwrap(),
        [
            &format!("--pgdata={data}/pgdata.new"),
            "--username=postgres",
            "--auth-local=trust",
            "--auth-host=reject",
            "--encoding=UTF8",
            "--locale-provider=builtin",
            "--builtin-locale=C.UTF-8",
            "--locale=C",
            "--no-instructions",
        ]
    );
    assert_eq!(
        test.lines("postgres.words").unwrap(),
        [
            "-D",
            &test.resolved("data/pgdata").unwrap().display().to_string(),
            "-k",
            &socket,
            "-p",
            "5432",
            "-c",
            "listen_addresses=",
            "-c",
            "unix_socket_permissions=0700",
            "-c",
            "logging_collector=off",
            "-c",
            "log_destination=stderr",
            "-c",
            "log_min_messages=warning",
            "-c",
            "lc_messages=C",
        ]
    );
    assert_eq!(
        test.environment("initdb").unwrap(),
        ["LC_ALL=C", "PATH=/usr/bin:/bin", "TZ=UTC"]
    );
    assert_eq!(test.environment("postgres").unwrap(), ["LC_ALL=C"]);
    let modes = ["data", "socket"].map(|folder| test.root().mode(folder).unwrap());
    assert_eq!(modes, [0o700, 0o700]);
    assert_eq!(
        server.address(),
        format!("postgresql:///postgres?host={socket}&port=5432&user=postgres&sslmode=disable")
    );
}

/// The end of a server's value is the server's own: it is asked to end by SIGINT, and has ended when the value is gone.
///
/// Scenario: a server is started and dropped.
///
/// Expected behavior:
/// - the server was the first of a process group of its own;
/// - it heard SIGINT and no other signal, and had ended its work once the value was gone.
#[test]
fn a_server_is_ended_by_sigint_and_waited_for() {
    let test = TestFolders::new().unwrap();
    test.root().write("told", b"say the group").unwrap();
    let server = test.start().unwrap();
    let id = test.lines("data/pgdata/postmaster.pid").unwrap().remove(0);
    assert_eq!(test.lines("postgres.group").unwrap(), [id.as_str()]);

    drop(server);

    let ran = test.lines("ran").unwrap();
    assert_eq!(ran[2..], [format!("serves {id}"), format!("INT {id}")]);
    assert!(!test.holds("data/pgdata/postmaster.pid"));
}

/// A second start on a data folder takes the cluster that the first made.
///
/// Scenario: a server is started and dropped, a file is written in its cluster, and a server is started again.
///
/// Expected behavior:
/// - one cluster is made in all, and the file stands in it;
/// - the second server is given that cluster by its whole path, with its links resolved, by which a later start knows it again;
/// - the data folder holds the cluster and the two files of the locks, and nothing else.
#[test]
fn a_second_start_takes_the_cluster_that_stands() {
    let test = TestFolders::new().unwrap();
    drop(test.start().unwrap());
    test.root().write("data/pgdata/kept", b"kept").unwrap();

    let _server = test.start().unwrap();

    let ran = test.lines("ran").unwrap();
    assert_eq!(ran.iter().filter(|line| *line == "initdb").count(), 1);
    assert_eq!(test.lines("data/pgdata/kept").unwrap(), ["kept"]);
    let cluster = test.resolved("data/pgdata").unwrap();
    let words = test.lines("postgres.words").unwrap();
    assert_eq!(words[..2], ["-D".to_owned(), cluster.display().to_string()]);
    let mut names: Vec<_> = test
        .data()
        .unwrap()
        .into_iter()
        .filter_map(|(path, _, _)| {
            let path = path.strip_prefix(&test.folders().data).ok()?;
            (path.components().count() == 1).then(|| path.display().to_string())
        })
        .collect();
    names.sort();
    assert_eq!(names, ["caller.lock", "pgdata", "server.lock"]);
}

/// A cluster whose making failed is no cluster, and the next start makes one.
///
/// Scenario: a start whose `initdb` writes one file and fails; then a start whose `initdb` does its work.
///
/// Expected behavior:
/// - the first says how `initdb` ended and what it said last, and leaves no cluster;
/// - the second makes a cluster, with nothing in it of the first's.
#[test]
fn a_cluster_whose_making_failed_is_made_again() {
    let test = TestFolders::new().unwrap();
    test.root().write("told", b"initdb fails").unwrap();
    let failed = test.start().unwrap_err();
    assert_eq!(
        failed,
        NotStarted::Ended {
            program: "initdb",
            status: "exit status: 1".to_owned(),
            words: "no space is left".to_owned(),
        }
    );
    assert!(!test.holds("data/pgdata"));
    assert!(test.holds("data/pgdata.new/half"));

    test.root().write("told", b"").unwrap();
    let _server = test.start().unwrap();

    assert_eq!(test.lines("data/pgdata/PG_VERSION").unwrap(), ["17"]);
    assert!(!test.holds("data/pgdata/half"));
    assert!(!test.holds("data/pgdata.new"));
}

/// Of two starts on one data folder, the second is refused while the first's server lives, and does it no harm.
///
/// Scenario: a server is started; a second start on the same folders; the first server is dropped; a third start.
///
/// Expected behavior:
/// - the second is refused as in use, and starts no program;
/// - the first server hears nothing until it is dropped;
/// - the third start is made.
#[test]
fn a_data_folder_has_one_server_at_a_time() {
    let test = TestFolders::new().unwrap();
    let first = test.start().unwrap();
    let before = test.lines("ran").unwrap();

    let refused = test.start().unwrap_err();

    let folder = test.folders().data.clone();
    assert_eq!(refused, NotStarted::InUse { folder });
    assert_eq!(test.lines("ran").unwrap(), before);
    drop(first);
    drop(test.start().unwrap());
}
