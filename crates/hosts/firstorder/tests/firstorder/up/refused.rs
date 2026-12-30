// SPDX-License-Identifier: Apache-2.0
//! What `up` refuses, and what it does not: an organisation that is there and is not this person's, a folder in no repository, a user whose name no address can hold, a token that no header may hold, and a credentials file that it cannot use or write.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use pg::{DatabaseRoles, TestDatabase};
use serde_json::{Value, json};

use super::credentials::{ONE_TOKEN, written};
use super::{Folder, SCHEMA, brought_up, empty, kept};
use crate::calls::made_up;
use crate::organisations::{log, policy_kept};
use crate::policy::folder;
use crate::running::{Running, ended, program};
use crate::schema::admitted;
use crate::serve::{LOCAL, VARIABLE, WAITS};
use crate::shaped::shaped;
use crate::unreached::NOWHERE;

/// The statement that fails unless the database keeps no token.
const NO_TOKEN: &str = "DO $$ BEGIN
    IF EXISTS (SELECT FROM tokens) THEN
        RAISE EXCEPTION 'the database keeps a token';
    END IF;
END $$";

/// Runs `up` in `folder` by `user` on `test`, which refuses it, and returns its status and its one line, which its contract admits.
fn refused(test: &TestDatabase, folder: &Folder, user: &str) -> (Option<i32>, Value) {
    let mut command = folder.up(user);
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::reading(&mut command);
    let line = running.line().expect("the program says a line in time");
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert!(admitted(SCHEMA, &answer), "{line}");
    let output = running.output();
    let printed = String::from_utf8_lossy(&output.stdout);
    assert_eq!(printed.lines().count(), 1, "{printed}");
    assert!(output.stderr.is_empty(), "{output:?}");
    (output.status.code(), answer)
}

/// An organisation that is there already, whose admin is not the person who runs `up`, is refused before anything is served, and that person is given no token.
///
/// Scenario: `ada` runs `up` on an empty database, and then `grace` does, with the same credentials file.
///
/// Expected behavior:
/// - the credentials file is as ada's run left it, and the database keeps one token;
/// - `grace`'s run is refused `already_exists`, exit 4, with one line, whose details give the database, the organisation and the person;
/// - its message says that the person is not the organisation's admin, and its fix to name a new database, or, where another user's `up` made the organisation, to run it as that user.
#[tokio::test]
async fn an_organisation_of_another_person_is_refused() {
    let repository = Folder::repository("another");
    let test = empty().await;

    let file = || fs::read_to_string(repository.credentials()).unwrap();
    brought_up(&test, &repository, "ada");
    let before = file();
    let (exit, answer) = refused(&test, &repository, "grace");
    let after = file();
    let one = test.kept(ONE_TOKEN).await;
    let name = test.name().to_owned();
    test.remove().await.unwrap();

    assert!(after == before, "grace's run wrote the file");
    assert_eq!(one, Ok(()));
    let error = &answer["error"];
    assert_eq!(
        (exit, &error["code"]),
        (Some(4), &json!("already_exists")),
        "{answer}"
    );
    assert_eq!(
        error["message"],
        "The organisation `local` is there already, and `grace@localhost` is not its admin."
    );
    let database = error["details"]["database"].as_str().unwrap();
    assert!(database.ends_with(&format!("/{name}")), "{database}");
    assert_eq!(
        error["details"],
        json!({"database": database, "organisation": "local", "person": "grace@localhost"})
    );
    assert_eq!(
        answer["fix"],
        "Name a new, empty database, and run `up` again; or, where another user's `up` made the organisation, run it as that user."
    );
}

/// Only a live grant of the role `admin`, at the organisation, makes a person the admin whom `up` goes on for: a revoked one does not, nor another role there, nor `admin` at one board.
///
/// Scenario: `ada` runs `up` on an empty database, which makes her the admin; her grant is revoked by hand, and she runs it again; she is then given `member` at the organisation, and runs it; and then `admin` at the board `main`, and runs it, each grant beside those before.
///
/// Expected behavior:
/// - each run after the first is refused `already_exists`, exit 4, as by a person who is not the organisation's admin;
/// - she then holds the last two grants alone.
#[tokio::test]
async fn only_a_live_grant_of_admin_at_the_organisation_counts() {
    let test = empty().await;
    let repository = Folder::repository("grants");

    brought_up(&test, &repository, "ada");
    let mut runs = Vec::new();
    for (case, planted) in [
        (
            "revoked",
            "INSERT INTO revocations (org, id, revoked_by, at)
                SELECT org, id, given_by, since FROM grants",
        ),
        (
            "another role",
            "INSERT INTO grants (org, id, member, role, board, given_by, since)
                SELECT org, gen_random_uuid(), member, 'member', NULL, given_by, since
                FROM grants WHERE role = 'admin'",
        ),
        (
            "at a board",
            "INSERT INTO grants (org, id, member, role, board, given_by, since)
                SELECT org, gen_random_uuid(), member, 'admin', 'main', given_by, since
                FROM grants WHERE role = 'admin'",
        ),
    ] {
        test.kept(planted).await.unwrap();
        runs.push((case, refused(&test, &repository, "ada")));
    }
    let (grants, _) = kept(&test, "ada@localhost").await;
    test.remove().await.unwrap();

    for (case, (exit, answer)) in runs {
        assert_eq!(
            (exit, &answer["error"]["code"], &answer["error"]["message"]),
            (
                Some(4),
                &json!("already_exists"),
                &json!(
                    "The organisation `local` is there already, and `ada@localhost` is not its admin."
                )
            ),
            "{case}"
        );
    }
    assert_eq!(grants.len(), 2, "{grants:?}");
}

/// An organisation that was removed, and an id that holds a policy and no organisation, are refused, and nothing is made there.
///
/// Scenario: `ada` runs `up` on an empty database, the organisation is marked removed by hand, and `ada` runs it again; and on another database, of the program's tables and with no organisation, a made-up policy is kept under the id `local`, and then `ada` runs `up`.
///
/// Expected behavior:
/// - each is refused `already_exists`, exit 4, the first saying that the id is never given again, and the second that it holds a policy;
/// - the fix of each is to name a new, empty database and run `up` again, and nothing else;
/// - the second's log holds no line.
#[tokio::test]
async fn an_id_that_cannot_be_made_is_refused() {
    let repository = Folder::repository("removed");
    let removed = empty().await;
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let roles = [callers, platform, "firstorder_front", "firstorder_engine"];
    let held = TestDatabase::create_with(WAITS, &roles).await.unwrap();

    brought_up(&removed, &repository, "ada");
    removed
        .kept("UPDATE organisations SET removed = made WHERE id = 'local'")
        .await
        .unwrap();
    let was_removed = refused(&removed, &repository, "ada");
    shaped(held.database()).await;
    policy_kept(&held, &folder("up held", "OPS", "grace@example.com")).await;
    let holds_a_policy = refused(&held, &repository, "ada");
    let lines = log(&held, &LOCAL.parse().unwrap()).await;
    removed.remove().await.unwrap();
    held.remove().await.unwrap();

    for ((exit, answer), said) in [
        (
            was_removed,
            "The organisation `local` was removed, and its id is never given again.",
        ),
        (
            holds_a_policy,
            "The organisation `local` is not made: its id already holds a policy.",
        ),
    ] {
        assert_eq!(
            (exit, &answer["error"]["code"], &answer["error"]["message"]),
            (Some(4), &json!("already_exists"), &json!(said))
        );
        assert_eq!(
            answer["fix"],
            "Name a new, empty database, and run `up` again."
        );
    }
    assert!(lines.is_empty(), "{lines:?}");
}

/// The tests of the built program never run `up` with no database named, which would fetch a build of Postgres and run it on the machine of whoever runs them.
///
/// Scenario: a test starts `up` with no `--database` and `FIRSTORDER_DATABASE` empty, in a folder of no repository and with no home, so that the program would refuse it if it were started.
///
/// Expected behavior:
/// - the helper that starts the program panics before it does, and says why.
#[test]
#[should_panic(expected = "`up` with no database named fetches a build of Postgres and runs it")]
fn up_with_no_database_named_is_never_started_here() {
    let folder = Folder::new("unnamed");

    ended(folder.up("ada").env_remove("HOME").env(VARIABLE, ""));
}

/// Outside a git repository `up` refuses before it opens the database, so that it makes nothing there.
///
/// Scenario: `ada` runs `up` on a database that no server answers, in a folder that holds no `.git` and has none above it.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, and not `away`, as the opening of that database would be;
/// - the folder is in its details, and its fix says to run it in the repository.
#[test]
fn outside_a_repository_nothing_is_made() {
    let folder = Folder::new("outside");

    let (exit, answer) = ended(folder.up("ada").env(VARIABLE, NOWHERE));

    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    let below = folder.0.join("below");
    assert_eq!(
        answer["error"]["details"],
        json!({ "folder": below.to_str().unwrap() })
    );
    assert_eq!(
        answer["fix"],
        "Run `up` in a folder of the repository to work on."
    );
}

/// A worktree of a repository counts as one, though its `.git` is a file and no folder.
///
/// Scenario: `ada` runs `up` on a database that no server answers, in a folder below one whose `.git` is a file.
///
/// Expected behavior:
/// - it goes on to the database, which is `away`, exit 7.
#[test]
fn a_worktree_counts_as_a_repository() {
    let folder = Folder::new("worktree");
    fs::write(folder.0.join(".git"), "gitdir: elsewhere\n").unwrap();

    let (exit, answer) = ended(folder.up("ada").env(VARIABLE, NOWHERE));

    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(7), &json!("away")),
        "{answer}"
    );
}

/// The person is the user's name, as `USER` gives it, else as `LOGNAME` does, held to the rule of an address and to no other, and a user whose name no address can hold is refused before the database is opened.
///
/// Scenario: `up` is run on a database that no server answers, with `USER` and `LOGNAME` not set; with `USER` holding a space; with `USER` holding an `@`; with `USER` holding a control character; with `USER` empty and `LOGNAME` a name; and with `USER` a name that holds a letter outside ASCII, a dot and a plus.
///
/// Expected behavior:
/// - the first four are refused `usage`, exit 2, with a fix that says to set `USER`;
/// - the last two are not: each goes on to the database, which is `away`, exit 7.
#[test]
fn a_user_whose_name_no_address_can_hold_is_refused() {
    let folder = Folder::repository("nameless");
    let runs = [
        (None, None, 2, "usage"),
        (Some("ada lovelace"), None, 2, "usage"),
        (Some("ada@home"), None, 2, "usage"),
        (Some("ada\u{7}"), None, 2, "usage"),
        (Some(""), Some("ada"), 7, "away"),
        (Some("zo\u{eb}.l+cards"), None, 7, "away"),
    ];

    for (user, login, status, code) in runs {
        let mut command = folder.up("ada");
        command.env_remove("USER").env(VARIABLE, NOWHERE);
        for (variable, name) in [("USER", user), ("LOGNAME", login)] {
            if let Some(name) = name {
                command.env(variable, name);
            }
        }
        let (exit, answer) = ended(&mut command);

        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(
            (exit, &answer["error"]["code"]),
            (Some(status), &json!(code)),
            "{user:?} {login:?}"
        );
        if code == "usage" {
            assert_eq!(answer["fix"], "Set `USER` to a name of letters and digits.");
        }
    }
}

/// A token of the forge that no header may hold is refused as `up` starts, before the database is opened, so that no forge is asked by it.
///
/// Scenario: `ada` runs `up` on a database that no server answers, with `FIRSTORDER_FORGE_TOKEN` set to a made-up token followed by a line feed, as a file of one line gives it.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, and not `away`, as the opening of that database would be;
/// - its message names `FIRSTORDER_FORGE_TOKEN`, and holds nothing of the token.
#[test]
fn a_token_that_no_header_may_hold_is_refused_as_up_starts() {
    let folder = Folder::repository("refused token");
    let mut command = folder.up("ada");
    command
        .env(VARIABLE, NOWHERE)
        .env(cli::FORGE_TOKEN_VARIABLE, "made-up-token-0000\n");

    let (exit, answer) = ended(&mut command);

    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(message.contains("FIRSTORDER_FORGE_TOKEN"), "{message}");
    assert!(!message.contains("made-up"), "{message}");
}

/// A credentials file that `up` cannot use is refused before the database is opened, by what is wrong with it, and nothing that it holds is said.
///
/// Scenario: `up` is run on a database that no server answers, in a home whose path holds a space: with no `HOME`; with a file that its group may read; with a file that holds a marked word and is no credentials file; with a folder in the file's place; with a file whose folder its user may not enter; and with a file in the place of the file's folder.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with one next step: to set `HOME`; to let the owner alone read and write the file, by a command that quotes its path, or to move it away where others may have read it; for the next two, to move it away; and, for the last two, whose path cannot be reached, to make its folder one that this user may read and write in;
/// - the details of all but the first give the file's path;
/// - no answer holds the token or the marked word.
#[test]
fn a_file_that_up_cannot_use_is_refused_before_anything_is_made() {
    let folder = Folder::repository("not usable");
    let file = folder.credentials();
    let shown = file.display().to_string();
    let run = |home: bool| {
        let mut command = folder.up("ada");
        command.env(VARIABLE, NOWHERE);
        if !home {
            command.env_remove("HOME");
        }
        ended(&mut command)
    };
    let token = made_up(LOCAL);

    let homeless = run(false);
    let credentials = format!("url = \"http://127.0.0.1:1\"\ntoken = \"{token}\"\n");
    written(&folder, &credentials, 0o640);
    let open = run(true);
    written(&folder, "url = \"Tapirwords\n", 0o600);
    let other = run(true);
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    let unread = run(true);
    let within = file.parent().unwrap();
    fs::set_permissions(within, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        fs::metadata(&file).is_err(),
        "this user enters every folder, as root does, so the case cannot be shown"
    );
    let barred = run(true);
    fs::set_permissions(within, fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(within).unwrap();
    fs::write(within, "").unwrap();
    let unreached = run(true);

    let at = json!({ "path": shown });
    let chmod = format!(
        "Let its owner alone read and write it, as `chmod 600 '{shown}'`, or move it away where others may have read it, so that `up` keeps another token, and run `up` again."
    );
    for ((exit, answer), details, fix) in [
        (homeless, Value::Null, "Set `HOME` to your own folder."),
        (open, at.clone(), &chmod),
        (other, at.clone(), "Move it away, and run `up` again."),
        (unread, at.clone(), "Move it away, and run `up` again."),
        (
            barred,
            at.clone(),
            "Make its folder one that this user may read and write in, and run `up` again.",
        ),
        (
            unreached,
            at,
            "Make its folder one that this user may read and write in, and run `up` again.",
        ),
    ] {
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!((exit, &answer["error"]["code"]), (Some(2), &json!("usage")));
        assert_eq!(answer["error"]["details"], details, "{answer}");
        assert_eq!(answer["fix"], fix);
        let said = answer.to_string();
        assert!(!said.contains(&token) && !said.contains("Tapirwords"));
    }
}

/// A relative `HOME` is read as unset by the card commands and by `up` alike, so that neither reads a credentials file below the working folder.
///
/// Scenario: a credentials file of its owner alone names a server; `HOME` is the relative path from the working folder to the home that holds it; and there `ada` runs `up` on a database that no server answers, and `card show`.
///
/// Expected behavior:
/// - `up` is refused `usage`, exit 2, for want of a place for the file, with a fix that says to set `HOME`;
/// - `card show` is refused `not_signed_in`, since the environment names no folder to look for the file in, and calls no server.
#[test]
fn a_relative_home_is_read_as_unset_by_the_card_commands_and_by_up() {
    let folder = Folder::repository("relative");
    let token = made_up(LOCAL);
    let credentials = format!("url = \"http://127.0.0.1:1\"\ntoken = \"{token}\"\n");
    written(&folder, &credentials, 0o600);
    let mut up = folder.up("ada");
    let mut show = program(&["card", "show", "ABC-1"]);
    show.current_dir(folder.0.join("below"));

    let (exit, refused) = ended(up.env("HOME", "../home").env(VARIABLE, NOWHERE));
    let (_, unsigned) = ended(show.env("HOME", "../home"));

    assert_eq!(
        (
            exit,
            &refused["error"]["code"],
            &refused["error"]["message"]
        ),
        (
            Some(2),
            &json!("usage"),
            &json!(
                "There is no place for your credentials file: neither `XDG_CONFIG_HOME` nor `HOME` names a folder."
            )
        )
    );
    assert_eq!(refused["fix"], "Set `HOME` to your own folder.");
    assert_eq!(
        (&unsigned["error"]["code"], &unsigned["error"]["message"]),
        (
            &json!("not_signed_in"),
            &json!(
                "No server is named: `FIRSTORDER_URL` is not set, and the environment names no folder to look for a credentials file in."
            )
        )
    );
}

/// A credentials file that cannot be written is refused, stays as it was, and no token is kept.
///
/// Scenario: `ada`'s credentials file holds a made-up server's credentials, and a folder stands where the next file is written before it takes the file's name; she runs `up` on an empty database.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, with the file's path, and a fix that says to make its folder one that she may write in;
/// - the file is as it was, and the answer holds nothing of its token;
/// - the database keeps no token.
#[tokio::test]
async fn a_file_that_cannot_be_written_is_refused_and_no_token_is_kept() {
    let test = empty().await;
    let folder = Folder::repository("unwritten");
    let token = made_up("acme");
    let before = format!("url = \"http://127.0.0.1:1\"\ntoken = \"{token}\"\n");
    written(&folder, &before, 0o600);
    let file = folder.credentials();
    fs::create_dir(file.with_extension("toml.part")).unwrap();

    let (exit, answer) = refused(&test, &folder, "ada");
    let left = fs::read_to_string(&file).unwrap();
    let none = test.kept(NO_TOKEN).await;
    test.remove().await.unwrap();

    assert_eq!((exit, &answer["error"]["code"]), (Some(2), &json!("usage")));
    assert_eq!(
        answer["error"]["details"],
        json!({ "path": file.display().to_string() })
    );
    assert_eq!(
        answer["fix"],
        "Make its folder one that this user may read and write in, and run `up` again."
    );
    assert!(!answer.to_string().contains("fo_laptop_"));
    assert!(left == before, "the file is as it was");
    assert_eq!(none, Ok(()));
}
