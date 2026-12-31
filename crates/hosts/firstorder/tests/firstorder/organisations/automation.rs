// SPDX-License-Identifier: Apache-2.0
//! `automation create`: an automation of an organisation that is there, with its token, written to its new file alone; and what is refused, in order, with no file made. What the token opens over HTTP is in `endpoints/automations.rs`.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use access_application::{Bearer, Store as _, Token};
use access_infrastructure::bound;
use access_ports::Found;
use cli::LOG_VARIABLE;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::Credentials;

use super::first_token::{SERVER, file, keeps_no_token};
use super::{ACME, AUTOMATION_CREATE, ORG_CREATE, acme, answered, migrate};
use crate::running::{Running, program};
use crate::schema::admitted;
use crate::serve::{VARIABLE, fresh};

/// Returns the words that make the automation `deploys` of the organisation `org`, whose first token goes to the file at `path`.
pub(super) fn deploys<'a>(org: &'a str, path: &'a str) -> [&'a str; 8] {
    [
        "automation",
        "create",
        org,
        "deploys",
        "--first-token",
        path,
        "--server",
        SERVER,
    ]
}

/// Makes the automation `deploys` of the organisation `org`, which `test` keeps, its first token to the new file `file`; returns the token's text, as a request shows it.
pub(crate) fn automation_made(test: &TestDatabase, org: &str, file: &Path) -> String {
    let words = deploys(org, file.to_str().unwrap());
    let (exit, answer) = answered(test, &words, AUTOMATION_CREATE);
    assert_eq!(exit, Some(0), "{answer}");
    credentials(file).token
}

/// Returns the credentials that the file at `path` holds.
fn credentials(path: &Path) -> Credentials {
    toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// Returns a database of the program's tables on which `org create` made `acme`, for the test `name`, and an empty folder where that test's tokens go.
async fn created(name: &str) -> (TestDatabase, PathBuf) {
    let test = fresh().await;
    let (migrated, _) = migrate(&test, name, &[]);
    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    assert_eq!((migrated, exit), (Some(0), Some(0)), "{made}");
    let folder = file(name).parent().unwrap().to_owned();
    (test, folder)
}

/// Runs `automation create` for `deploys` of the organisation `org` on `test`, its first token to the file at `path`.
fn makes(test: &TestDatabase, org: &str, path: &Path) -> (Option<i32>, Value) {
    let words = deploys(org, path.to_str().unwrap());
    answered(test, &words, AUTOMATION_CREATE)
}

/// Returns the status and the code of the refusal `answered`.
fn refused((exit, answer): &(Option<i32>, Value)) -> (Option<i32>, &str) {
    let code = answer["error"]["code"].as_str().unwrap_or_default();
    (*exit, code)
}

/// `automation create` makes an automation of an organisation that is there, and writes its token, with the server's address, to a new file of its user's alone, and to nothing that it prints or logs.
///
/// Scenario: `automation create acme deploys` is run with a new file and a server's address, with `FIRSTORDER_LOG` at `trace`, on a database that `org create` filled, and its two streams are kept whole.
///
/// Expected behavior:
/// - it exits 0, and its last line, which the committed schema admits, answers `acme`, `deploys` and an actor, and nothing else;
/// - the file is readable and writable by the user that it belongs to alone, and holds that server's address and an automation's token of `acme`, which the store finds live, that actor's;
/// - standard error holds log lines, and neither stream holds the token.
#[tokio::test]
async fn automation_create_writes_its_token_to_a_file_alone() {
    let (test, folder) = created("automation").await;
    let path = folder.join("token");
    let mut command = program(&deploys("acme", path.to_str().unwrap()));
    command.env(LOG_VARIABLE, "trace");
    test.hand_to(&mut command, VARIABLE);

    let output = Running::spawn(&mut command).output();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    let credentials = credentials(&path);
    let token = Token::read(&credentials.token).unwrap();
    let access = access_infrastructure::PostgresStore::new(bound(test.database().clone(), &acme()));
    let found = access.token(&token.hash()).await.unwrap();
    test.remove().await.unwrap();

    let [out, err] = [output.stdout, output.stderr].map(|text| String::from_utf8(text).unwrap());
    assert!(!err.is_empty(), "no log line was written");
    for (stream, text) in [("output", &out), ("error", &err)] {
        assert!(
            !text.contains(&credentials.token),
            "standard {stream} holds the token"
        );
    }
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(output.status.code(), Some(0), "{answer}");
    assert!(admitted(AUTOMATION_CREATE, &answer), "{answer}");
    let actor = &answer["result"]["actor"];
    assert_eq!(
        answer["result"],
        json!({"organisation": "acme", "id": "deploys", "actor": actor})
    );
    assert_eq!((mode, credentials.url.as_str()), (0o600, SERVER));
    assert_eq!(token.organisation(), &acme());
    let actor = serde_json::from_value(actor.clone()).unwrap();
    assert_eq!(found, Found::Live(Bearer::Automation(actor)));
}

/// An id that the organisation gave already is refused before the file is looked at, whether the file is there or not, and leaves no file and no file changed.
///
/// Scenario: `automation create acme deploys` is run with a new file; again with another new file; and again with the first file, which exists now, so that both its refusals are true.
///
/// Expected behavior:
/// - the first exits 0; each other exits 4, refused `already_exists`, with the organisation and the automation in its details;
/// - the second file is not made, and the first is as it was.
#[tokio::test]
async fn an_id_that_is_taken_leaves_no_file() {
    let (test, folder) = created("automation taken").await;
    let [first, second] = ["first", "second"].map(|name| folder.join(name));

    let (made, _) = makes(&test, "acme", &first);
    let kept = fs::read_to_string(&first).unwrap();
    let apart = makes(&test, "acme", &second);
    let is_left = second.exists();
    let both = makes(&test, "acme", &first);
    let after = fs::read_to_string(&first).unwrap();
    test.remove().await.unwrap();

    assert_eq!(made, Some(0));
    assert_eq!(refused(&apart), (Some(4), "already_exists"), "{apart:?}");
    assert!(!is_left, "a file is left");
    assert_eq!(refused(&both), (Some(4), "already_exists"), "{both:?}");
    assert_eq!(after, kept);
    for (_, answer) in [apart, both] {
        let details = &answer["error"]["details"];
        assert_eq!(
            (&details["organisation"], &details["automation"]),
            (&json!("acme"), &json!("deploys"))
        );
    }
}

/// No automation is made in an organisation that is not there, which is said before the file is looked at, and no file is made.
///
/// Scenario: `automation create beta deploys` is run on a database that keeps `acme` alone, with a new file; and with a file that holds a line already, so that both its refusals are true.
///
/// Expected behavior:
/// - each exits 3, refused `no_organisation`, with `beta` in its details, and a fix that says to run `org list`, for an organisation that it does not say is removed;
/// - the new file is not made, and the other holds its line alone.
#[tokio::test]
async fn no_automation_is_made_in_an_organisation_that_is_not_there() {
    let (test, folder) = created("automation nowhere").await;
    let [new, there] = ["new", "there"].map(|name| folder.join(name));
    fs::write(&there, "kept = true\n").unwrap();

    let met = [&new, &there].map(|path| makes(&test, "beta", path));
    test.remove().await.unwrap();

    for met in &met {
        assert_eq!(refused(met), (Some(3), "no_organisation"), "{met:?}");
        let (_, answer) = met;
        assert_eq!(answer["error"]["details"]["organisation"], "beta");
        assert_eq!(
            answer["fix"],
            "Run `org list` on the same database, and name an organisation that it lists and does not say is removed."
        );
    }
    assert!(!new.exists(), "a file is left");
    assert_eq!(fs::read_to_string(&there).unwrap(), "kept = true\n");
}

/// `automation create` naming a file that exists is refused, leaves the file as it was, and makes no automation, so that the same line with a new file makes it.
///
/// Scenario: `automation create acme deploys` is run with a file that holds a line already; and again with a new file.
///
/// Expected behavior:
/// - the first exits 2, refused `usage`, with the file in its details, and the file holds its line alone;
/// - the second exits 0, and its file holds a token.
#[tokio::test]
async fn a_file_that_exists_is_refused_and_no_automation_is_made() {
    let (test, folder) = created("automation over").await;
    let [new, there] = ["new", "there"].map(|name| folder.join(name));
    fs::write(&there, "kept = true\n").unwrap();

    let met = makes(&test, "acme", &there);
    let held = fs::read_to_string(&there).unwrap();
    let token = automation_made(&test, "acme", &new);
    test.remove().await.unwrap();

    assert_eq!(refused(&met), (Some(2), "usage"), "{met:?}");
    let (_, answer) = met;
    assert_eq!(
        answer["error"]["details"]["file"],
        json!(there.to_str().unwrap())
    );
    assert_eq!(held, "kept = true\n");
    assert!(
        token.starts_with("fo_auto_acme_"),
        "a token of another kind"
    );
}

/// A token goes to a folder that can be synced alone: where it cannot, the file is removed and nothing is kept, so that no automation has a token whose file a machine that stops may lose.
///
/// Scenario: `automation create acme deploys` is run with a new file in a folder of mode 0300, which its user may write in and not read; the test first sees that it cannot read that folder, and fails in words where it can, since the case could not then be shown; and it is run again with a new file in a folder that its user may read.
///
/// Expected behavior:
/// - the first run exits 2, refused `usage`, saying that the file is removed and that no token is kept, with a fix that names `--first-token`;
/// - the folder is left empty, and the database keeps no token;
/// - the second exits 0, and its file holds a token, so the id was not given.
#[tokio::test]
async fn a_folder_that_cannot_be_synced_takes_no_token_and_no_automation_is_made() {
    let (test, folder) = created("automation unread").await;
    // A folder of this run's own, since one that a run which was ended left shut cannot be
    // removed by the next.
    let shut = std::env::temp_dir().join(format!("firstorder-automation-create-{}", test.name()));
    fs::create_dir(&shut).unwrap();

    fs::set_permissions(&shut, Permissions::from_mode(0o300)).unwrap();
    let is_shut = fs::read_dir(&shut).is_err();
    let met = makes(&test, "acme", &shut.join("token"));
    fs::set_permissions(&shut, Permissions::from_mode(0o700)).unwrap();
    let left = fs::read_dir(&shut).unwrap().count();
    fs::remove_dir_all(&shut).unwrap();
    let no_token = keeps_no_token(&test).await;
    let (again, _) = makes(&test, "acme", &folder.join("token"));
    test.remove().await.unwrap();

    assert!(
        is_shut,
        "this test's user reads a folder of mode 0300, so the test cannot show a folder that cannot be read: run it as a user that the folder's mode binds"
    );
    assert_eq!(refused(&met), (Some(2), "usage"), "{met:?}");
    let (_, answer) = met;
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.ends_with("The file is removed, and no token is kept."),
        "{message}"
    );
    assert_eq!(
        answer["fix"],
        "Give `--first-token` a new file in a folder that this user may read and write in."
    );
    assert_eq!(left, 0, "the folder is not left empty");
    assert!(no_token, "a token was kept");
    assert_eq!(again, Some(0));
    assert!(folder.join("token").exists(), "no file is written");
}
