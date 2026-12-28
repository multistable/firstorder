// SPDX-License-Identifier: Apache-2.0
//! `org create --first-token`: the first admin's token, kept with the organisation that the line makes and written to its new file alone; and no file where no organisation is made.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use access_application::{Store as _, Token, TokenType};
use access_infrastructure::bound;
use access_ports::Found;
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use cli::LOG_VARIABLE;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::Credentials;

use super::{ACME, ORG_CREATE, acme, answered, empty, listed, migrate};
use crate::policy::folder;
use crate::running::{Running, program};
use crate::schema::admitted;
use crate::serve::VARIABLE;

/// The address of the server that each line names.
pub(super) const SERVER: &str = "http://127.0.0.1:7171";

/// Returns where the first token of the test `name` goes, in an empty folder of its own.
pub(super) fn file(name: &str) -> PathBuf {
    let place = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-org-create")
        .join(name);
    if place.exists() {
        fs::remove_dir_all(&place).unwrap();
    }
    fs::create_dir_all(&place).unwrap();
    place.join("credentials.toml")
}

/// Returns the words that make `acme` with a first token to the file at `path`, and then `more`.
fn giving<'a>(path: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    let token = ["--first-token", path, "--server", SERVER];
    [ACME.as_slice(), &token, more].concat()
}

/// Returns whether `test` keeps no token, of whatever organisation.
pub(super) async fn keeps_no_token(test: &TestDatabase) -> bool {
    test.kept(
        "DO $$ BEGIN IF EXISTS (SELECT FROM tokens) THEN RAISE 'a token is kept'; END IF; END $$",
    )
    .await
    .is_ok()
}

/// `org create --first-token` keeps a token for the first admin of the organisation that it makes, and writes it, with the server's address, to a new file of its user's alone, and to nothing that it prints.
///
/// Scenario: `org create acme` is run with Grace's address, a new file and a server's address, with `FIRSTORDER_LOG` at `trace`, and its two streams are kept whole.
///
/// Expected behavior:
/// - it exits 0, and its last line, which the committed schema admits, answers `acme` with its first admin, and names the file and the server among its arguments;
/// - the file is readable and writable by the user that it belongs to alone, and holds that server's address and a laptop's token of `acme`, which the store finds live, for that admin;
/// - standard error holds log lines, and neither stream holds the token.
#[tokio::test]
async fn org_create_writes_its_first_admins_token_to_a_file_alone() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "token", &[]);
    let path = file("once");
    let mut command = program(&giving(path.to_str().unwrap(), &[]));
    command.env(LOG_VARIABLE, "trace");
    test.hand_to(&mut command, VARIABLE);

    let output = Running::spawn(&mut command).output();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    let credentials: Credentials = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let token = Token::read(&credentials.token).unwrap();
    let access = access_infrastructure::PostgresStore::new(bound(test.database().clone(), &acme()));
    let found = access.token(&token.hash()).await.unwrap();
    test.remove().await.unwrap();

    let [out, err] = [output.stdout, output.stderr].map(|text| String::from_utf8(text).unwrap());
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((migrated, output.status.code()), (Some(0), Some(0)));
    assert!(admitted(ORG_CREATE, &answer), "{answer}");
    assert_eq!(answer["result"]["organisation"], "acme");
    assert_eq!(answer["args"]["first_token"], json!(path.to_str().unwrap()));
    assert_eq!(answer["args"]["server"], SERVER);
    assert_eq!((mode, credentials.url.as_str()), (0o600, SERVER));
    assert_eq!(token.organisation(), &acme());
    let admin = serde_json::from_value(answer["result"]["admin"].clone()).unwrap();
    assert_eq!(
        found,
        Found::Live {
            actor: admin,
            r#type: TokenType::Laptop
        }
    );
    assert!(!err.is_empty(), "no log line was written");
    for (stream, text) in [("output", &out), ("error", &err)] {
        assert!(
            !text.contains(&credentials.token),
            "standard {stream} holds the token"
        );
    }
}

/// `org create --first-token` naming a file that exists is refused, leaves the file as it was, and makes no organisation.
///
/// Scenario: a file holds a line already; `org create acme` is run with a first token to that file.
///
/// Expected behavior:
/// - it exits 2, refused `usage`, with a message that says that the file exists already and that no organisation is made, and a fix that says to look for `acme` in `org list` first;
/// - the file holds its line alone, `org list` lists nothing, and the database keeps no token.
#[tokio::test]
async fn a_file_that_exists_is_refused_and_no_organisation_is_made() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "exists", &[]);
    let path = file("exists");
    fs::write(&path, "kept = true\n").unwrap();

    let (exit, answer) = answered(&test, &giving(path.to_str().unwrap(), &[]), ORG_CREATE);
    let held = fs::read_to_string(&path).unwrap();
    let organisations = listed(&test);
    let no_token = keeps_no_token(&test).await;
    test.remove().await.unwrap();

    assert_eq!(migrated, Some(0));
    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("exists already, and the first token goes to a new file alone, so no organisation is made."),
        "{message}"
    );
    let fix = answer["fix"].as_str().unwrap();
    assert!(
        fix.starts_with("Run `org list`, and look for `acme`"),
        "{fix}"
    );
    assert_eq!(held, "kept = true\n");
    assert_eq!(organisations, []);
    assert!(no_token, "a token was kept");
}

/// An organisation that is there already, or was removed, is refused, and leaves no file and no token.
///
/// Scenario: `org create acme` is run with no first token, and makes `acme`; it is run again with a first token to a new file; `acme` is marked removed by hand, and it is run once more.
///
/// Expected behavior:
/// - the first exits 0, and the database then keeps no token, since none was asked for;
/// - each other exits 4, refused `already_exists`, and leaves no file;
/// - the database keeps no token at the end.
#[tokio::test]
async fn an_organisation_that_is_there_already_leaves_no_file() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "there", &[]);
    let path = file("there");
    let words = giving(path.to_str().unwrap(), &[]);

    let (made, _) = answered(&test, &ACME, ORG_CREATE);
    let none_asked = keeps_no_token(&test).await;
    let there = answered(&test, &words, ORG_CREATE);
    let left_there = path.exists();
    test.kept("UPDATE organisations SET removed = made WHERE id = 'acme'")
        .await
        .unwrap();
    let removed = answered(&test, &words, ORG_CREATE);
    let left_removed = path.exists();
    let no_token = keeps_no_token(&test).await;
    test.remove().await.unwrap();

    assert_eq!((migrated, made), (Some(0), Some(0)));
    assert!(none_asked, "a token was kept that no line asked for");
    for ((exit, answer), left) in [(there, left_there), (removed, left_removed)] {
        assert_eq!(
            (exit, &answer["error"]["code"]),
            (Some(4), &json!("already_exists")),
            "{answer}"
        );
        assert!(!left, "a file is left: {answer}");
    }
    assert!(no_token, "a token was kept");
}

/// A making that fails keeps nothing: neither the organisation, nor its first admin's token, nor the folder's policy, and leaves no file, so that the same line makes all of it once the cause is gone.
///
/// Scenario: a constraint is planted that refuses the engine's place, the last row of a making; `org create acme` is run with a first token to a new file and a folder's policy; the constraint is taken away, and the same line is run again.
///
/// Expected behavior:
/// - the first is refused `bug`, and leaves no file; `org list` lists nothing, and the database keeps no token and no policy of `acme`;
/// - the second exits 0, leaves the file, and the folder's policy is `acme`'s number 2.
#[tokio::test]
async fn a_making_that_fails_keeps_no_organisation_no_policy_and_no_file() {
    let test = empty().await;
    let (migrated, _) = migrate(&test, "failing", &[]);
    test.kept("ALTER TABLE places ADD CONSTRAINT planted CHECK (followed > 0)")
        .await
        .unwrap();
    let path = file("failing");
    let policy = folder("org create failing", "OPS", "grace@example.com");
    let words = giving(
        path.to_str().unwrap(),
        &["--policy", policy.to_str().unwrap()],
    );
    let board = PostgresStore::new(bound(test.database().clone(), &acme()));

    let (_, failed) = answered(&test, &words, ORG_CREATE);
    let left = path.exists();
    let organisations = listed(&test);
    let no_token = keeps_no_token(&test).await;
    let (_, none) = board.policy(board.begin().await.unwrap()).await.unwrap();
    test.kept("ALTER TABLE places DROP CONSTRAINT planted")
        .await
        .unwrap();
    let (exit, made) = answered(&test, &words, ORG_CREATE);
    let (_, kept) = board.policy(board.begin().await.unwrap()).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(migrated, Some(0));
    assert_eq!(failed["error"]["code"], "bug", "{failed}");
    assert!(!left, "a file is left");
    assert_eq!(organisations, []);
    assert!(no_token, "a token was kept");
    assert_eq!(none, None);
    assert_eq!(exit, Some(0), "{made}");
    assert!(path.exists(), "the file is there");
    assert_eq!(kept.map(|kept| kept.number.get().get()), Some(2));
}
