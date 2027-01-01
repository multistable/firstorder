// SPDX-License-Identifier: Apache-2.0
//! Where the Postgres that `up` runs keeps its folders, and what a person is told where it is not up. No Postgres runs here: where one is started, it is the crate's stand-in for its programs.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use cli::Refused;
use postgres_server::{NoBuild, NotStarted, NotUnpacked, TestFolders};
use serde_json::{Value, json};
use wire::Code;

use super::{Homes, folders, mended, stopped, unstarted};
use crate::refused::{parts, reason};

/// The published contract of a refusal, whose sentence of each code lists the finer causes that it has.
const REFUSAL: &str = include_str!("../../../../../../contracts/refusal.json");

/// The repository of the tests that need no other.
const ROOT: &str = "/work/firstorder";

/// The first twelve digits of the SHA-256 of [`ROOT`], which `printf %s /work/firstorder | shasum -a 256` gives.
const ID: &str = "72f029abdc7d";

/// Returns the homes that these values of `HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_RUNTIME_DIR` name, an empty one standing for none.
fn homes(values: [&str; 4]) -> Homes {
    let names = ["HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_RUNTIME_DIR"];
    Homes::read(|asked| {
        let mut set = names.into_iter().zip(values);
        let (_, value) = set.find(|(name, _)| *name == asked)?;
        (!value.is_empty()).then(|| OsString::from(value))
    })
}

/// The folders of a repository's Postgres stand where the system keeps a person's data, their caches and their sockets.
///
/// Scenario: a table of the operating system and the four variables, each set, not set or relative, for one repository.
///
/// Expected behavior:
/// - on macOS they are under `Library` of the home, whatever the other three say;
/// - on Linux each is under its own variable, and where that is not set or relative, under `.local/share` and `.cache` of the home;
/// - the data and the socket are in a folder of the repository's own, and the cache is not;
/// - where a folder has no place, the refusal is `usage`, and says to set `HOME`.
#[test]
fn the_folders_stand_where_the_system_keeps_them() {
    let found = |system, values| {
        folders(system, &homes(values), Path::new(ROOT))
            .map(|found| [found.data, found.socket, found.cache])
    };
    let at = |data: &str, socket: &str, cache: &str| {
        [
            PathBuf::from(format!("{data}/firstorder/{ID}")),
            PathBuf::from(format!("{socket}/{ID}")),
            PathBuf::from(format!("{cache}/firstorder/postgres")),
        ]
    };
    let mac = at(
        "/home/ada/Library/Application Support",
        "/home/ada/Library/Caches/firstorder/run",
        "/home/ada/Library/Caches",
    );
    let under_home = at(
        "/home/ada/.local/share",
        "/home/ada/.cache/firstorder/run",
        "/home/ada/.cache",
    );

    let cases = [
        ("macos", ["/home/ada", "", "", ""], &mac),
        ("macos", ["/home/ada", "/data", "/cache", "/run"], &mac),
        ("linux", ["/home/ada", "", "", ""], &under_home),
        ("linux", ["/home/ada", "data", "cache", "run"], &under_home),
        (
            "linux",
            ["/home/ada", "/data", "/cache", "/run/user/501"],
            &at("/data", "/run/user/501/firstorder", "/cache"),
        ),
    ];
    for (system, values, expected) in cases {
        let found = found(system, values).ok().unwrap();
        assert_eq!(&found, expected, "{system} {values:?}");
    }
    for (system, values) in [
        ("macos", ["", "/data", "/cache", "/run"]),
        ("macos", ["home", "", "", ""]),
        ("linux", ["home", "/data", "/cache", ""]),
    ] {
        let (code, _, fix, _) = parts(&found(system, values).err().unwrap());
        assert_eq!(code, Code::Usage);
        assert_eq!(fix, "Set `HOME` to your own folder.");
    }
}

/// Two repositories share neither data nor socket, and one repository has the same each time.
///
/// Scenario: the folders are asked for a repository twice, for one that stands in it, and for one beside it.
///
/// Expected behavior:
/// - the first two are the same;
/// - the data folders of the three repositories are three, and so are the socket folders.
#[test]
fn two_repositories_share_no_folder_of_data() {
    let of = |root: &str| {
        let homes = homes(["/home/ada", "", "", ""]);
        let found = folders("linux", &homes, Path::new(root)).ok().unwrap();
        (found.data, found.socket)
    };

    let first = of(ROOT);
    let (within, beside) = (of("/work/firstorder/nested"), of("/work/other"));

    assert_eq!(first, of(ROOT));
    for (one, other) in [(&first, &within), (&first, &beside), (&within, &beside)] {
        assert_ne!(one.0, other.0);
        assert_ne!(one.1, other.1);
    }
}

/// A home whose path is too long for a socket's is refused with the way out, and one byte less starts.
///
/// Scenario: the stand-in for Postgres is started in the socket folder of a home whose path has as many bytes as may be, 46 on macOS and 58 on Linux with no runtime folder, and in that of a home one byte longer.
///
/// Expected behavior:
/// - the first starts;
/// - the second is refused `database_down`, for the reason `socket_folder`, with the folder and a fix that names `up --database <address>`, and its folder is not made.
#[test]
fn a_home_too_long_for_a_socket_is_refused_with_the_way_out() {
    let test = TestFolders::new().unwrap();
    let longest = if cfg!(target_os = "macos") { 46 } else { 58 };
    let started = |bytes: usize| {
        let mut home = test.root().path().display().to_string();
        home.push('/');
        home.push_str(&"h".repeat(bytes - home.len()));
        let homes = homes([&home, "", "", ""]);
        let mut own = folders(std::env::consts::OS, &homes, Path::new(ROOT))
            .ok()
            .unwrap();
        own.cache.clone_from(&test.folders().cache);
        (test.start_in(&own).map(drop), own.socket)
    };

    let (fits, _) = started(longest);
    let (over, socket) = started(longest + 1);

    assert_eq!(fits, Ok(()));
    let refused = unstarted(&over.unwrap_err());
    let (code, _, fix, details) = parts(&refused);
    assert_eq!(code, Code::DatabaseDown);
    assert_eq!(
        fix,
        "Name a database of your own, as `up --database <address>`: no socket of Postgres can stand in that folder."
    );
    assert_eq!(details, json!({"folder": socket.display().to_string()}));
    assert_eq!(reason(&refused), "socket_folder");
    assert!(!socket.exists());
}

/// Why no Postgres starts, with what its refusal is to hold: the code, the finer cause, the details, each of the two null where it says none, and the words with which its fix is to begin.
type Case = (NotStarted, Code, Value, Value, &'static str);

/// How the fix begins of a person whom no Postgres of the program's own can serve.
const OWN: &str = "Name a database of your own, as `up --database <address>`";

/// The fix of a folder that the machine did not let be used.
const USABLE: &str = "Make `/f` a folder that this user may read and write in, with room left on its disk, and run `up` again; or name a database of your own, as `up --database <address>`.";

/// Returns the details of a refusal that is of the folder `/f`.
fn within() -> Value {
    json!({"folder": "/f"})
}

/// Returns each case in which the archive of the build was not unpacked.
fn not_unpacked() -> Vec<Case> {
    let address = || "https://maker.example/a".to_owned();
    let text = || "w".to_owned();
    let bad = [
        NotUnpacked::AnotherSize {
            address: address(),
            pinned: 1,
        },
        NotUnpacked::AnotherDigest {
            address: address(),
            pinned: text(),
            found: text(),
        },
        NotUnpacked::Unread {
            address: address(),
            why: text(),
        },
        NotUnpacked::Stray {
            address: address(),
            entry: text(),
        },
    ];
    let away = NotUnpacked::NotFetched {
        address: address(),
        why: text(),
    };
    let cache = NotUnpacked::Cache {
        folder: PathBuf::from("/f"),
        why: text(),
    };
    let mut cases = vec![
        (
            NotStarted::NotUnpacked(away),
            Code::Away,
            json!("not_fetched"),
            json!({ "address": address() }),
            "See that this machine reaches that address",
        ),
        (
            NotStarted::NotUnpacked(cache),
            Code::DatabaseDown,
            json!("folder"),
            within(),
            USABLE,
        ),
    ];
    cases.extend(bad.map(|why| {
        (
            NotStarted::NotUnpacked(why),
            Code::DatabaseDown,
            json!("bad_archive"),
            Value::Null,
            OWN,
        )
    }));
    cases
}

/// Returns each other case, whose code is one.
fn not_started() -> Vec<Case> {
    let folder = PathBuf::from("/f");
    let text = || "w".to_owned();
    let loader = NoBuild::Loader {
        gnu: "/g",
        musl: "/m",
    };
    let root = "Run `up` as a user who is not root.";
    let socket = NotStarted::SocketFolder {
        folder: folder.clone(),
        longest: 1,
    };
    let major = NotStarted::AnotherMajor {
        folder: folder.clone(),
        written: text(),
        pinned: text(),
    };
    let used = NotStarted::InUse {
        folder: folder.clone(),
    };
    let unusable = NotStarted::Folder {
        folder: folder.clone(),
        why: text(),
    };
    let not_run = NotStarted::NotRun {
        folder,
        why: text(),
    };
    let ended = NotStarted::Ended {
        program: "initdb",
        status: text(),
        words: text(),
    };
    let move_away = "Move the folder `/f` away, and run `up` again";
    let stop_it = "Stop the `up` that runs for this repository already, and run `up` again; or use that one, at the address that it said.";
    let remove =
        "Remove `/f`, and run `up` again, which unpacks the build again; or name a database";
    let mend = "Mend what its last words name, and run `up` again; or name a database";
    [
        (NotStarted::Root, "root", Value::Null, root),
        (NotStarted::NoBuild(loader), "no_build", Value::Null, OWN),
        (socket, "socket_folder", within(), OWN),
        (major, "another_major", within(), move_away),
        (used, "in_use", within(), stop_it),
        (unusable, "folder", within(), USABLE),
        (not_run, "not_run", within(), remove),
        (ended, "ended", Value::Null, mend),
    ]
    .map(|(why, reason, details, fix)| (why, Code::DatabaseDown, json!(reason), details, fix))
    .into()
}

/// Each reason for which the program's own Postgres is not up has one next step of its own, and none is told as a bug of the program.
///
/// Scenario: each case of why no Postgres starts is read as `up` answers it, and then the stop that came before it served.
///
/// Expected behavior:
/// - each is refused with its own sentence as the message, and with the code, the details, the finer cause and the fix that the two tables give it: `away` for the archive that was not fetched, and `database_down` for the others, whose details never hold the cause;
/// - the stop is `away`, for the cause `stopped` and with no details, whose fix is to run `up` again.
#[test]
fn each_reason_has_one_next_step_and_none_is_a_bug() {
    for (why, code, cause, details, fix) in not_unpacked().into_iter().chain(not_started()) {
        let refusal = unstarted(&why);
        let refused = parts(&refusal);
        assert_eq!(refused.0, code, "{why}");
        assert!(refused.1.contains(&why.to_string()), "{}", refused.1);
        assert!(refused.2.starts_with(fix), "{}", refused.2);
        assert_eq!(refused.3, details, "{why}");
        assert_eq!(reason(&refusal), cause, "{why}");
    }
    let refusal = stopped();
    let (code, _, fix, details) = parts(&refusal);
    assert_eq!(code, Code::Away);
    assert_eq!(
        fix,
        "Run `up` again, which goes on from what this run made."
    );
    assert_eq!((details, reason(&refusal)), (Value::Null, json!("stopped")));
}

/// Returns the sentence with which the published contract says what the code `code` means.
fn published(code: &str) -> String {
    let contract: Value = serde_json::from_str(REFUSAL).unwrap();
    let sentence = &contract["$defs"]["Code"]["x-known-values"][code];
    sentence.as_str().unwrap().to_owned()
}

/// The published sentence of `database_down` lists the finer causes that `up` gives it, and no other, so that a caller finds there each word that it may meet.
///
/// Scenario: the words between backticks that follow "`reason` says why" in the contract's sentence of `database_down` are read, and so is the finer cause of each case of why no Postgres starts that is refused with that code.
///
/// Expected behavior:
/// - the sentence lists nine causes, each once, and they are those of the cases.
#[test]
fn the_published_sentence_lists_each_cause_that_up_gives() {
    let sentence = published("database_down");
    let (_, after) = sentence.split_once("`reason` says why: ").unwrap();
    let listed: Vec<&str> = after.split('`').skip(1).step_by(2).collect();

    let given: BTreeSet<String> = not_unpacked()
        .into_iter()
        .chain(not_started())
        .map(|(why, ..)| unstarted(&why))
        .filter(|refused| refused.refusal.code() == Code::DatabaseDown)
        .map(|refused| reason(&refused).as_str().unwrap().to_owned())
        .collect();

    assert_eq!(listed.len(), 9, "{listed:?}");
    let listed: BTreeSet<String> = listed.into_iter().map(str::to_owned).collect();
    assert_eq!(listed, given);
}

/// The published sentence of `away` lists each finer cause that the program gives it, and no other, those that `up` gives among them, so that a caller finds there each word that it may meet.
///
/// Scenario: the sentence that follows "`reason` says which" in the contract's words for `away` is read, whose parts, each after a `;`, begin with a cause between backticks; and so are the finer causes of an archive that was not fetched and of a stop before `up` served.
///
/// Expected behavior:
/// - the sentence lists the nine causes that this test writes out, each once: of a call of the server, of an issuer, of the cloud's credentials, of `up`, of an organisation's making, of an invitation and of `doctor`;
/// - the two of `up` are among them.
#[test]
fn the_published_sentence_lists_each_reason_of_away() {
    let sentence = published("away");
    let (_, after) = sentence.split_once("`reason` says which: ").unwrap();
    let (list, _) = after.split_once(". ").unwrap();
    let listed: Vec<&str> = list
        .split("; ")
        .map(|part| part.split('`').nth(1).unwrap())
        .collect();

    let given: Vec<String> = not_unpacked()
        .into_iter()
        .map(|(why, ..)| unstarted(&why))
        .chain([stopped()])
        .filter(|refused| refused.refusal.code() == Code::Away)
        .map(|refused| reason(&refused).as_str().unwrap().to_owned())
        .collect();

    assert_eq!(
        listed,
        [
            "no_connection",
            "late",
            "no_issuer",
            "no_credentials",
            "not_fetched",
            "stopped",
            "making_lost",
            "invitation_lost",
            "unread",
        ]
    );
    assert_eq!(given.len(), 2, "{given:?}");
    for cause in given {
        assert!(listed.contains(&cause.as_str()), "{cause} is not listed");
    }
}

/// What a step refuses on the program's own Postgres is told with a fix that a person can follow there, since they named no database.
///
/// Scenario: the refusals `already_exists`, `away` and `busy` of a step, each with a fix that speaks of a named database, are read for the data folder `/d`.
///
/// Expected behavior:
/// - each keeps its code and its message;
/// - the first says to move `/d` away, or to set `USER` as it was, the second to run `up` again, and the third is as it was.
#[test]
fn a_refusal_on_the_programs_own_postgres_names_no_other_database() {
    let read = |code| {
        let refused = Refused::new(code, "It is so.", "Start the database.");
        let (code, message, fix, _) = parts(&mended(refused, Path::new("/d")));
        (code, message, fix)
    };

    let [taken, away, busy] = [Code::AlreadyExists, Code::Away, Code::Busy].map(read);

    assert_eq!(taken.0, Code::AlreadyExists);
    assert_eq!(
        taken.2,
        "Move the folder `/d` away, and run `up` again, which begins with an empty database; or, where `up` made the organisation under another user's name, set `USER` to that name."
    );
    assert_eq!(away.0, Code::Away);
    assert_eq!(away.2, "Run `up` again, which starts its Postgres again.");
    assert_eq!(busy.0, Code::Busy);
    assert_eq!(busy.2, "Start the database.");
    for (_, message, _) in [taken, away, busy] {
        assert!(message.contains("It is so."), "{message}");
    }
}
