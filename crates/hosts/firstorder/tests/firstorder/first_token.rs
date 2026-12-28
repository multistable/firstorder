// SPDX-License-Identifier: Apache-2.0
//! `serve --first-token`: the first token, written to its new file once, and kept for the policy's first owner by its hash alone.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::slice;
use std::str::FromStr;

use access_application::{Store, Token, TokenType};
use access_domain::Email;
use access_ports::Found;
use serde_json::json;
use wire::Credentials;
use wire::board::ActorId;
use wire::policy;

use crate::calls::kept_token;
use crate::organisations::{empty, migrate};
use crate::policy::folder;
use crate::running::ended;
use crate::schema::admitted;
use crate::serve::{
    LOCAL, LOOPBACK, SCHEMA, VARIABLE, asked, fresh, local, on, serve, started, stopped,
};

/// Returns where the files of the test `name` go, emptied or not.
fn spot(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-first-token")
        .join(name)
}

/// Returns an empty folder of its own for the files of the test `name`.
fn place(name: &str) -> PathBuf {
    let place = spot(name);
    if place.exists() {
        fs::remove_dir_all(&place).unwrap();
    }
    fs::create_dir_all(&place).unwrap();
    place
}

/// Gives a folder its owner's mode, 0700, when it is dropped, so that a run that fails after shutting the folder leaves it readable, and the next run can remove it.
struct Reopened<'a>(&'a Path);

impl Drop for Reopened<'_> {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o700));
    }
}

/// Returns the made-up policy's owner, `grace@example.com`, as access keeps the address.
fn grace() -> Email {
    Email::read(&policy::Email::from_str("grace@example.com").unwrap())
}

/// `serve --first-token` writes the first token to its new file once, for the policy's first owner, and keeps it by its hash alone; a later start, where that token is live, writes none.
///
/// Scenario: the program serves a made-up policy whose owner is `grace@example.com` on an empty test database, with `--first-token` naming a new file, and is stopped once ready; then it serves again with `--first-token` naming another new file.
///
/// Expected behavior:
/// - the first file is readable and writable by the user that it belongs to alone, and holds the address that the server said and a laptop's token, whose hash the store finds live, of the type `laptop` and of the organisation `local`, for the owner's actor;
/// - the first answer's arguments name the file;
/// - the second file is not made, and both runs exit 0.
#[tokio::test]
async fn serve_writes_the_first_token_once() {
    let test = fresh().await;
    let policy = folder("served first token", "OPS", "grace@example.com");
    let place = place("once");
    let (first, second) = (place.join("credentials.toml"), place.join("again.toml"));
    let mut runs = Vec::new();
    for file in [&first, &second] {
        let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
        command.arg("--first-token").arg(file);
        test.hand_to(&mut command, VARIABLE);
        let (running, listen) = started(&mut command);
        let ready = asked(listen, "/readyz");
        runs.push((listen, ready, stopped(running, "TERM")));
    }
    let mode = fs::metadata(&first).unwrap().permissions().mode() & 0o777;
    let credentials: Credentials = toml::from_str(&fs::read_to_string(&first).unwrap()).unwrap();
    let token = Token::read(&credentials.token).unwrap();
    let store = access_infrastructure::PostgresStore::new(local(&test));
    let found = store.token(&token.hash()).await.unwrap();
    let unit = local(&test).begin().await.unwrap();
    let unknown = ActorId::from_str("00000000-0000-0000-0000-000000000009").unwrap();
    let (_, owner) = store.actor(unit, &grace(), unknown).await.unwrap();
    test.remove().await.unwrap();

    let [(listen, ready, (exit, answer)), (_, again, (exit_again, _))] = runs.as_slice() else {
        panic!("two runs");
    };
    assert_eq!((*ready, *again), (200, 200));
    assert_eq!((*exit, *exit_again), (Some(0), Some(0)), "{answer}");
    assert!(admitted(SCHEMA, answer), "{answer}");
    assert_eq!(
        answer["args"]["first_token"],
        json!(first.to_str().unwrap())
    );
    assert_eq!(mode, 0o600);
    assert_eq!(credentials.url, format!("http://{listen}"));
    assert_eq!(token.r#type(), TokenType::Laptop);
    assert_eq!(token.organisation().as_str(), "local");
    assert_eq!(
        found,
        Found::Live {
            actor: owner,
            r#type: TokenType::Laptop
        }
    );
    assert_ne!(owner, unknown);
    assert!(!second.exists());
}

/// `serve --first-token` writes the first token for the policy's first owner though an admin by a grant alone holds a live one: only a token of an owner that `people.toml` lists keeps it from one.
///
/// Scenario: on an empty test database, `migrate` makes the organisation `local` with Ada as its first admin, and a laptop's token of hers is kept; then the program serves a made-up policy, which lists `grace@example.com` as its owner and does not list Ada, with `--first-token` naming a new file, and is stopped once ready.
///
/// Expected behavior:
/// - both runs exit 0;
/// - before the program serves, Ada holds a live token and Grace holds none;
/// - the file is made, and Grace then holds a live token.
#[tokio::test]
async fn a_token_of_an_admin_by_a_grant_alone_keeps_no_first_token_from_the_owner() {
    let test = empty().await;
    let ada = Email::read(&policy::Email::from_str("ada@example.com").unwrap());
    let (migrated, made) = migrate(&test, "first token", &[(LOCAL, "ada@example.com")]);
    kept_token(&local(&test), LOCAL, "ada@example.com").await;
    let store = access_infrastructure::PostgresStore::new(local(&test));
    let unit = local(&test).begin().await.unwrap();
    let (unit, admins) = store.live(unit, slice::from_ref(&ada)).await.unwrap();
    let (unit, before) = store.live(unit, slice::from_ref(&grace())).await.unwrap();
    // The unit holds the organisation's lock, which `serve` asks for: a drop would give it back only once this test waits.
    unit.finish().await.unwrap();
    let policy = folder("served first token by an admin", "OPS", "grace@example.com");
    let file = place("by an admin").join("credentials.toml");
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    command.arg("--first-token").arg(&file);
    test.hand_to(&mut command, VARIABLE);

    let (running, listen) = started(&mut command);
    let ready = asked(listen, "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    let unit = local(&test).begin().await.unwrap();
    let (_, after) = store.live(unit, slice::from_ref(&grace())).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(
        (migrated, ready, exit),
        (Some(0), 200, Some(0)),
        "{made} {answer}"
    );
    assert_eq!((admins, before), (true, false));
    assert!(file.exists(), "no first token was written");
    assert!(after, "the owner holds no live token");
}

/// `serve --first-token` naming a file that exists is refused `usage`, leaves the file as it was, and keeps no token.
///
/// Scenario: a file holds a line already; the program serves a made-up policy on an empty test database, with `--first-token` naming that file.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, whose message names the file as one that exists, and whose fix offers first to run `serve` without `--first-token`, since an earlier run may have kept the token in that file;
/// - the file holds its line alone, and the owner holds no live token.
#[tokio::test]
async fn a_first_tokens_file_that_exists_is_refused_and_no_token_is_kept() {
    let test = fresh().await;
    let policy = folder("served first token taken", "OPS", "grace@example.com");
    let file = place("exists").join("credentials.toml");
    fs::write(&file, "kept = true\n").unwrap();
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    command.arg("--first-token").arg(&file);
    test.hand_to(&mut command, VARIABLE);

    let (exit, answer) = ended(&mut command);
    let held = fs::read_to_string(&file).unwrap();
    let store = access_infrastructure::PostgresStore::new(local(&test));
    let unit = local(&test).begin().await.unwrap();
    let (_, live) = store.live(unit, slice::from_ref(&grace())).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("usage"));
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains("exists already"), "{message}");
    let fix = answer["fix"].as_str().unwrap_or_default();
    assert!(
        fix.starts_with("Run `serve` without `--first-token`"),
        "{answer}"
    );
    assert_eq!(held, "kept = true\n");
    assert!(!live, "no token was kept");
}

/// `serve --first-token` naming a file in a folder that its user may write in but not read is refused `usage`, since the folder cannot be synced after the file, removes the file, and keeps no token.
///
/// Scenario: a folder of mode 0300, which its user may write in and enter but not list; the test first sees that it cannot read the folder, and fails in words where it can, as a user that reads every folder does, since the case could not then be shown; then the program serves a made-up policy on an empty test database, with `--first-token` naming a new file in that folder.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, whose message says that the file was written, names the folder that could not be synced, and says that the file is removed and no token kept;
/// - its fix names a new file in a folder that this user may read and write in;
/// - the folder is left empty, and the owner holds no live token.
#[tokio::test]
async fn a_first_tokens_folder_that_cannot_be_read_is_refused_and_no_token_is_kept() {
    // A run that the test runner ended runs no destructor and leaves `shut` at 0300, which
    // `place` cannot remove: its mode is given back first. This test alone shuts a folder,
    // so it heals its own before it asks `place` for a new one.
    let stale = spot("unread").join("shut");
    if stale.exists() {
        fs::set_permissions(&stale, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let shut = place("unread").join("shut");
    fs::create_dir(&shut).unwrap();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o300)).unwrap();
    let reopened = Reopened(&shut);
    assert!(
        fs::read_dir(&shut).is_err(),
        "this test's user reads a folder of mode 0300, so the test cannot show a folder that cannot be read: run it as a user that the folder's mode binds"
    );
    let test = fresh().await;
    let policy = folder("served first token unread", "OPS", "grace@example.com");
    let file = shut.join("credentials.toml");
    let mut command = serve(&on(&policy, LOOPBACK).each_ref().map(String::as_str));
    command.arg("--first-token").arg(&file);
    test.hand_to(&mut command, VARIABLE);

    let (exit, answer) = ended(&mut command);
    drop(reopened);
    let left = fs::read_dir(&shut).unwrap().count();
    let store = access_infrastructure::PostgresStore::new(local(&test));
    let unit = local(&test).begin().await.unwrap();
    let (_, live) = store.live(unit, slice::from_ref(&grace())).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], json!("usage"), "{answer}");
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!(
            "The first token was written to `{}`, and its folder, `{}`, could not be synced: ",
            file.display(),
            shut.display()
        )),
        "{message}"
    );
    assert!(
        message.ends_with("The file is removed, and no token is kept."),
        "{message}"
    );
    assert_eq!(
        answer["fix"],
        json!("Give `--first-token` a new file in a folder that this user may read and write in."),
        "{answer}"
    );
    assert_eq!(left, 0, "the folder is left empty");
    assert!(!live, "no token was kept");
}
