// SPDX-License-Identifier: Apache-2.0
//! The credentials file of `up` where no run of the built program can show it: a write that fails, a second run that waits, the file as an older reader reads it, and a token's unit that ends otherwise than kept, since the program cannot be handed a store whose unit's end the test chooses. What a run leaves in the file is held by the built program's tests.

use std::fs::{self, File, TryLockError};
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Barrier;
use std::thread;

use access_application::{Bearer, Email, Found, Store as _, Token};
use board_infrastructure::PostgresStore;
use cli::{Refused, UP};
use client::{Filed, found};
use pg::{Address, DatabaseRoles, TestDatabase};
use serde_json::json;
use wire::{Code, Credentials, CredentialsFile, policy};

use super::{entries, kept, locked};
use crate::card::filed;
use crate::database::local;
use crate::lossy::{Ends, Lossy};
use crate::refused::parts;
use crate::tables;

/// The text of a credentials file of two servers, as the program writes it.
const TWO: &str = "url = \"http://127.0.0.1:7171\"\ntoken = \"fo_laptop_acme_one\"\n\n[[others]]\nurl = \"http://127.0.0.1:7272\"\ntoken = \"fo_laptop_beta_two\"\n";

/// Returns the place of the credentials file of the test `name`, in a folder of the test's own that is not made yet.
fn place(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "firstorder-up-credentials-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&folder);
    folder.join("credentials.toml")
}

/// Removes the folder of the credentials file at `path`, with all that it holds.
fn cleared(path: &std::path::Path) {
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

/// Writes `text` as the credentials file at `path`, its owner's alone, in a folder that it makes.
fn written(path: &std::path::Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
}

/// Returns the made-up credentials of the server at `port`, for the organisation `org`.
fn credentials(port: u16, org: &str, end: &str) -> Credentials {
    Credentials {
        url: format!("http://127.0.0.1:{port}"),
        token: format!("fo_laptop_{org}_{end}"),
    }
}

/// Returns what [`TWO`] holds.
fn two() -> CredentialsFile {
    CredentialsFile {
        first: credentials(7171, "acme", "one"),
        others: vec![credentials(7272, "beta", "two")],
    }
}

/// The credentials file is written as TOML that holds the credentials in use first, and a reader of one server's credentials reads those.
///
/// Scenario: the credentials of two servers are written in a folder that is not there; the file is read as the card commands read it, and as `up` does; and then the first alone are written.
///
/// Expected behavior:
/// - the file is the text of [`TWO`], readable and writable by its user alone, in a folder that is its user's alone;
/// - the card commands read the first, and `up` both;
/// - with one server, the file holds its two keys and nothing of others.
#[test]
fn a_reader_of_one_servers_credentials_reads_the_first() {
    let path = place("reader");

    locked(&path).ok().unwrap().write(&two()).ok().unwrap();
    let text = fs::read_to_string(&path).unwrap();
    let modes = [&path, path.parent().unwrap()]
        .map(|path| fs::metadata(path).unwrap().permissions().mode() & 0o777);
    let called = found(None, None, || filed(Some(&path))).unwrap();
    let again = locked(&path).ok().unwrap().held;
    let one = CredentialsFile {
        first: two().first,
        others: Vec::new(),
    };
    locked(&path).ok().unwrap().write(&one).ok().unwrap();
    let alone = fs::read_to_string(&path).unwrap();
    cleared(&path);

    assert_eq!(text, TWO);
    assert_eq!(modes, [0o600, 0o700]);
    assert_eq!(
        (called.url(), called.token()),
        ("http://127.0.0.1:7171", "fo_laptop_acme_one")
    );
    assert_eq!(again, [vec![two().first], two().others].concat());
    assert_eq!(
        alone,
        "url = \"http://127.0.0.1:7171\"\ntoken = \"fo_laptop_acme_one\"\n"
    );
}

/// `up` takes every credentials that the one reading of the file found, and looks at the file no second time; and it refuses a file of which the first alone read, since it writes the whole file again and would lose the others.
///
/// Scenario: a reading that found [`TWO`] is given for a path where no file stands; and `up` locks a file whose other credentials hold no token.
///
/// Expected behavior:
/// - the first gives both, in their order;
/// - the second is refused `usage`, saying that one of its `others` is no `url` and `token`, with the file's path, a fix that says to move it away, and nothing of a token.
#[test]
fn up_takes_all_that_the_one_reading_found_or_refuses_the_file() {
    let read = Filed::Read {
        path: place("nowhere").display().to_string(),
        credentials: two(),
    };
    let path = place("broken");
    let (broken, _) = TWO.rsplit_once("token").unwrap();
    written(&path, broken);

    let all = entries(read).ok().unwrap();
    let refused = locked(&path).err().unwrap();
    cleared(&path);

    assert_eq!(all, [vec![two().first], two().others].concat());
    let shown = path.display().to_string();
    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert_eq!(
        message,
        format!(
            "The credentials file at `{shown}` is not read: one of its `others` is no `url` and `token`."
        )
    );
    assert_eq!(fix, "Move it away, and run `up` again.");
    assert_eq!(details, json!({ "path": shown }));
}

/// A credentials file that cannot be written whole is left as it was, and the refusal names it and holds nothing of it.
///
/// Scenario: a file holds [`TWO`]; a folder stands where the next file is written before it takes the file's name; then the credentials of another server are written.
///
/// Expected behavior:
/// - the writing is refused `usage`, with the file's path, and a fix that says to make its folder one that this user may write in;
/// - neither the message nor the fix holds a token;
/// - the file is still [`TWO`].
#[test]
fn a_file_that_cannot_be_written_is_left_as_it_was() {
    let path = place("whole");
    written(&path, TWO);
    fs::create_dir(path.with_extension("toml.part")).unwrap();
    let other = CredentialsFile {
        first: credentials(7373, "gamma", "three"),
        others: Vec::new(),
    };

    let refused = locked(&path).ok().unwrap().write(&other).err().unwrap();
    let left = fs::read_to_string(&path).unwrap();
    cleared(&path);

    let (code, message, fix, details) = parts(&refused);
    assert_eq!(code, Code::Usage);
    assert!(message.contains("cannot be written"), "{message}");
    assert_eq!(
        fix,
        "Make its folder one that this user may read and write in, and run `up` again."
    );
    assert_eq!(details, json!({ "path": path.display().to_string() }));
    assert!(!format!("{message}{fix}").contains("fo_laptop_"));
    assert_eq!(left, TWO);
}

/// Of two runs that write the credentials file at once, neither loses what the other wrote, since the folder is locked until the first is done with it.
///
/// Scenario: a first run locks the file, where there is none, and writes one server's credentials; the folder's lock is asked for while it holds it; the first run ends; and a second locks the file and writes another server's credentials before those that it found.
///
/// Expected behavior:
/// - the lock is not given while the first run holds it;
/// - the file holds both, the second's first.
#[test]
fn two_runs_that_write_at_once_lose_neither() {
    let path = place("both");
    let (acme, beta) = (
        credentials(7171, "acme", "one"),
        credentials(7272, "beta", "two"),
    );

    let first = locked(&path).ok().unwrap();
    let one = CredentialsFile {
        first: beta,
        others: Vec::new(),
    };
    first.write(&one).ok().unwrap();
    let beside = File::open(path.parent().unwrap()).unwrap().try_lock();
    drop(first);
    let second = locked(&path).ok().unwrap();
    let both = CredentialsFile {
        first: acme,
        others: second.held.clone(),
    };
    second.write(&both).ok().unwrap();
    let text = fs::read_to_string(&path).unwrap();
    cleared(&path);

    assert!(
        matches!(beside, Err(TryLockError::WouldBlock)),
        "{beside:?}"
    );
    assert_eq!(text, TWO);
}

/// Runs that start together each read the credentials file only once the lock is theirs, and so lose nothing that one before them wrote.
///
/// Scenario: eight runs, begun together where there is no file, each lock it and write the credentials of a server of their own before those that they found.
///
/// Expected behavior:
/// - the file then holds the credentials of all eight.
#[test]
fn runs_that_start_together_each_read_what_the_one_before_wrote() {
    let path = place("together");
    let runs = 7171..7179_u16;
    let together = Barrier::new(runs.len());

    thread::scope(|scope| {
        for port in runs.clone() {
            let (path, together) = (&path, &together);
            scope.spawn(move || {
                together.wait();
                let file = locked(path).ok().unwrap();
                let whole = CredentialsFile {
                    first: credentials(port, "acme", "one"),
                    others: file.held.clone(),
                };
                file.write(&whole).ok().unwrap();
            });
        }
    });
    let held = locked(&path).ok().unwrap().held;
    cleared(&path);

    let mut urls: Vec<String> = held.into_iter().map(|one| one.url).collect();
    urls.sort();
    let all: Vec<String> = runs
        .map(|port| credentials(port, "acme", "one").url)
        .collect();
    assert_eq!(urls, all);
}

/// What a test found once a credential was asked for, where the token's unit ended as the test chose.
struct Asked {
    /// The step's answer.
    answer: Result<(), Box<Refused>>,
    /// The credentials file's text.
    left: String,
    /// What the store finds of the token of the file's first credentials.
    found: Found,
    /// The credentials file's text once a credential was asked for again, of a store that keeps its units.
    again: String,
    /// What the store finds of the token of that file's first credentials.
    mended: Found,
}

/// Returns what `access` finds of the token of the first credentials of `text`, a credentials file's.
async fn first_found(access: &access_infrastructure::PostgresStore, text: &str) -> Found {
    let first = toml::from_str::<Credentials>(text).unwrap();
    let token = Token::read(&first.token).ok();
    match token {
        Some(token) => access.token(&token.hash()).await.unwrap(),
        None => Found::NotKept,
    }
}

/// Asks for a credential for `ada@localhost` of the server at `127.0.0.1:8080`, on an empty database that is migrated, where the credentials file of the test `name` holds [`TWO`], and the board's store ends the unit as `ends` says; asks again, of the store itself, as a second run does; and returns what it found.
async fn asked(name: &str, ends: Ends) -> Asked {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[callers, platform])
        .await
        .unwrap();
    let address = Address::read("postgresql://firstorder@localhost/firstorder").unwrap();
    tables::migrated(test.database(), TestDatabase::ROLES, &address, UP.words)
        .await
        .ok()
        .unwrap();
    let path = place(name);
    written(&path, TWO);
    let bound = local(test.database()).ok().unwrap();
    let sound = PostgresStore::new(bound.clone());
    let board = Lossy {
        store: sound.clone(),
        ends,
    };
    let access = access_infrastructure::PostgresStore::new(bound);
    let ada = Email::read(&policy::Email::from_str("ada@localhost").unwrap());
    let listened = SocketAddr::from(([127, 0, 0, 1], 8080));

    let file = locked(&path).ok().unwrap();
    let known = file.known(&access, &ada).await.unwrap();
    let answer = kept(&file, known, &board, &access, &ada, listened, &address).await;
    drop(file);
    let left = fs::read_to_string(&path).unwrap();
    let found = first_found(&access, &left).await;
    let file = locked(&path).ok().unwrap();
    let known = file.known(&access, &ada).await.unwrap();
    kept(&file, known, &sound, &access, &ada, listened, &address)
        .await
        .ok()
        .unwrap();
    let again = fs::read_to_string(&path).unwrap();
    let mended = first_found(&access, &again).await;
    cleared(&path);
    test.remove().await.unwrap();
    Asked {
        answer,
        left,
        found,
        again,
        mended,
    }
}

/// Returns whether `found` is a live token of the type `laptop`.
fn live(found: &Found) -> bool {
    match found {
        Found::Live(Bearer::Laptop(_)) => true,
        Found::Live(Bearer::Pool(_) | Bearer::Automation(_)) | Found::Ended(_) | Found::NotKept => {
            false
        }
    }
}

/// A token whose keeping failed stays in the credentials file, first, whether it was kept or not: the next `up` finds it kept, or keeps another.
///
/// Scenario: a credential is asked for where the file holds [`TWO`], and the board's store, once each: keeps the unit and then answers that the connection went; drops it and answers the same; and drops it and answers that the database refused it. Then it is asked for again, of the store itself.
///
/// Expected behavior:
/// - the first two are refused `away`, with a fix that ends in running `up` again, and the third `bug`; none holds a token;
/// - each file holds a token of `local` first, with the server's address, before the two that it held;
/// - the first run's token is live, and the others' are not kept;
/// - asked for again, each is given: the first's file is as it was, and the others hold another token first, which is live.
#[tokio::test]
async fn a_token_whose_keeping_failed_stays_in_the_file() {
    let (held, dropped, refused) = tokio::join!(
        asked("lost-kept", Ends::KeptThenLost),
        asked("lost-dropped", Ends::DroppedThenLost),
        asked("refused", Ends::Refused)
    );

    assert!(live(&held.found), "{:?}", held.found);
    assert_eq!(
        [&dropped.found, &refused.found],
        [&Found::NotKept, &Found::NotKept]
    );
    assert!(held.again == held.left, "the file is as it was");
    assert!(dropped.again != dropped.left && refused.again != refused.left);
    for (asked, expected, again) in [
        (held, Code::Away, true),
        (dropped, Code::Away, true),
        (refused, Code::Bug, false),
    ] {
        let (code, message, fix, _) = parts(&asked.answer.err().unwrap());
        assert_eq!(code, expected);
        assert!(live(&asked.mended), "{:?}", asked.mended);
        assert_eq!(fix.ends_with("and run `up` again."), again, "{fix}");
        assert!(!format!("{message}{fix}").contains("fo_laptop_"));
        let file: CredentialsFile = toml::from_str(&asked.left).unwrap();
        assert_eq!(file.first.url, "http://127.0.0.1:8080");
        assert!(file.first.token.starts_with("fo_laptop_local_"));
        assert_eq!(
            file.others,
            [vec![two().first], two().others].concat(),
            "the two that the file held"
        );
    }
}
