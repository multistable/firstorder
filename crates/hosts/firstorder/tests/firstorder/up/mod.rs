// SPDX-License-Identifier: Apache-2.0
//! `up`, run by the built program on a test database of its own, in a folder of the test's own that stands in a git repository, by a user whom the test names.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use access_application::Store as _;
use access_domain::Email;
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::access::{At, GrantGiven};
use wire::policy::{self, default_policy};

use crate::organisations::log;
use crate::policy::folder;
use crate::running::{Running, ended, program};
use crate::schema::admitted;
use crate::serve::organisation::{served_from, unowned};
use crate::serve::{LOCAL, SAYINGS, VARIABLE, asked, local, stopped};
use crate::unreached::NOWHERE;

/// The schema of `up`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../../contracts/up.json");

/// The chart's settings, which name the two database roles of a cell.
const CHART: &str = include_str!("../../../../../../charts/firstorder/values.yaml");

/// A folder of a test's own, outside every repository but one that the test makes in it. Dropped, it is removed.
struct Folder(PathBuf);

impl Folder {
    /// Makes the empty folder of the test `name`.
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("firstorder-up-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder.canonicalize().unwrap())
    }

    /// Makes the folder of the test `name` a repository, by an empty `.git`, and returns it.
    fn repository(name: &str) -> Self {
        let folder = Self::new(name);
        fs::create_dir_all(folder.0.join(".git")).unwrap();
        folder
    }

    /// Returns `up` of the built program, run in a folder below this one by the user `user`.
    fn up(&self, user: &str) -> Command {
        let below = self.0.join("below");
        fs::create_dir_all(&below).unwrap();
        let mut command = program(&["up"]);
        command.current_dir(below).env("USER", user);
        command
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Makes an empty test database whose server holds the two roles that `up` names, since the role that its address names may make none.
async fn empty() -> TestDatabase {
    let roles = ["firstorder_front", "firstorder_engine"];
    TestDatabase::create_with(TestDatabase::TIMEOUTS, &roles)
        .await
        .unwrap()
}

/// Runs `up` in `folder` by `user` on `test` until it serves, asks whether it is ready, and stops it: returns the line that it said, the status of its readiness and its answer, which its contract admits.
fn brought_up(test: &TestDatabase, folder: &Folder, user: &str) -> (Value, u16, Value) {
    let mut command = folder.up(user);
    test.hand_to(&mut command, VARIABLE);
    let mut running = Running::reading(&mut command);
    let line = running.line().expect("the program says a line in time");
    let said: Value = serde_json::from_str(&line).unwrap();
    assert!(admitted(SAYINGS, &said), "{line}");
    let address = said["address"].as_str().unwrap_or_else(|| panic!("{line}"));
    let ready = asked(address.parse().unwrap(), "/readyz");
    let (exit, answer) = stopped(running, "TERM");
    assert_eq!(exit, Some(0), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    (said, ready, answer)
}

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

/// Returns each grant of the person at `address` in the organisation `local` of `test`, none where access keeps no such person; and the number and the files of its policy.
async fn kept(
    test: &TestDatabase,
    address: &str,
) -> (Vec<GrantGiven>, Option<(u32, BTreeMap<String, String>)>) {
    let access = access_infrastructure::PostgresStore::new(local(test));
    let board = PostgresStore::new(local(test));
    let person = Email::read(&address.parse::<policy::Email>().unwrap());
    let actors = access.actors(std::slice::from_ref(&person)).await.unwrap();
    let unit = board.begin().await.unwrap();
    let (unit, grants) = match actors.get(&person) {
        Some(&actor) => access.grants(unit, actor).await.unwrap(),
        None => (unit, Vec::new()),
    };
    let (_, policy) = board.policy(unit).await.unwrap();
    (
        grants,
        policy.map(|kept| (kept.number.get().get(), kept.files)),
    )
}

/// `up` on an empty database leaves the organisation `local`, with the default policy and the person who ran it as its admin, and a server on the loopback that is ready; and says and answers where, and whom it serves.
///
/// Scenario: the user `ada` runs `up` in a folder below one that holds a `.git`, on an empty database; it is asked whether it is ready where it says that it listens, and is sent a request to end.
///
/// Expected behavior:
/// - it says one line, that it listens on a port of `127.0.0.1`, for the organisation `local` and the person `ada@localhost`, and is ready;
/// - it exits 0, and answers the same three, with nothing to run next;
/// - ada holds one grant, of the role `admin` at the organisation;
/// - the policy is the default one, its number 1.
#[tokio::test]
async fn up_leaves_an_organisation_its_admin_and_a_server() {
    let test = empty().await;
    let folder = Folder::repository("made");

    let (said, ready, answer) = brought_up(&test, &folder, "ada");
    let (grants, policy) = kept(&test, "ada@localhost").await;
    test.remove().await.unwrap();

    let listened = said["address"].as_str().unwrap();
    assert!(listened.starts_with("127.0.0.1:"), "{said}");
    assert_eq!(
        said,
        json!({
            "said": "listening",
            "address": listened,
            "organisation": "local",
            "person": "ada@localhost",
        })
    );
    assert_eq!(ready, 200);
    assert_eq!(
        answer,
        json!({
            "ok": true,
            "command": "firstorder up",
            "result": {"listened": listened, "organisation": "local", "person": "ada@localhost"},
            "next_actions": [],
        })
    );
    let given: Vec<_> = grants
        .iter()
        .map(|grant| (grant.role.as_str(), grant.at.clone()))
        .collect();
    assert_eq!(given, [("admin", At::Organisation.into())]);
    assert_eq!(policy, Some((1, default_policy())));
}

/// The migrations of `up` are told the callers' database role and the platform's by the two names that the chart gives them, and grant to each what it may do, so that the two stay apart.
///
/// Scenario: `up` runs on an empty database once; the database is asked what each of the two roles may read; and the chart's settings are read for the two names.
///
/// Expected behavior:
/// - `firstorder_front` may read a token, and `firstorder_engine` may not;
/// - the chart names both.
#[tokio::test]
async fn the_two_roles_are_told_apart() {
    let test = empty().await;
    let folder = Folder::repository("roles");

    brought_up(&test, &folder, "ada");
    let granted = test
        .kept(
            "DO $$ BEGIN
                IF NOT has_table_privilege('firstorder_front', 'tokens', 'SELECT')
                    OR has_table_privilege('firstorder_engine', 'tokens', 'SELECT') THEN
                    RAISE EXCEPTION 'the two roles are granted otherwise';
                END IF;
            END $$",
        )
        .await;
    test.remove().await.unwrap();

    assert_eq!(granted, Ok(()));
    for name in ["firstorder_front", "firstorder_engine"] {
        assert!(CHART.contains(&format!("name: {name}\n")), "{name}");
    }
}

/// A second `up` by the same person finds what the first made, writes nothing over it, and serves.
///
/// Scenario: `ada` runs `up` on an empty database and stops it, and then runs it again.
///
/// Expected behavior:
/// - each is ready, and names the same organisation and person;
/// - the organisation's log holds the two lines of its making after each, and the policy is still number 1.
#[tokio::test]
async fn a_second_up_makes_nothing_twice() {
    let test = empty().await;
    let folder = Folder::repository("twice");
    let organisation = LOCAL.parse().unwrap();

    let first = brought_up(&test, &folder, "ada");
    let lines = log(&test, &organisation).await;
    let second = brought_up(&test, &folder, "ada");
    let after = log(&test, &organisation).await;
    let (grants, policy) = kept(&test, "ada@localhost").await;
    test.remove().await.unwrap();

    for (said, ready, _) in [&first, &second] {
        assert_eq!(*ready, 200);
        assert_eq!(
            (&said["organisation"], &said["person"]),
            (&json!("local"), &json!("ada@localhost"))
        );
    }
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(after, lines);
    assert_eq!(grants.len(), 1, "{grants:?}");
    assert_eq!(policy.map(|(number, _)| number), Some(1));
}

/// A policy that changed since `up` made the organisation is left in force by the next `up`.
///
/// Scenario: `ada` runs `up` on an empty database; `serve` then takes another policy there, which the store keeps as number 2; and `ada` runs `up` again.
///
/// Expected behavior:
/// - the last run is ready;
/// - the policy in force is still number 2, with the files that `serve` took.
#[tokio::test]
async fn a_policy_that_changed_is_left_in_force() {
    let test = empty().await;
    let repository = Folder::repository("changed");
    let changed = folder("up changed", "OPS", "grace@example.com");

    brought_up(&test, &repository, "ada");
    served_from(&test, &changed);
    let (_, ready, _) = brought_up(&test, &repository, "ada");
    let (_, policy) = kept(&test, "ada@localhost").await;
    test.remove().await.unwrap();

    assert_eq!(ready, 200);
    let files = ["board.toml", "people.toml", "tags.toml"].map(|name| {
        let taken = fs::read_to_string(changed.join(name)).unwrap();
        (name.to_owned(), taken)
    });
    assert_eq!(policy, Some((2, files.into())));
}

/// An organisation that is there already, whose admin is not the person who runs `up`, is refused before anything is served: one that another person made, and one that `serve` made, which gives nobody a grant, though it names this person first.
///
/// Scenario: `ada` runs `up` on an empty database, and then `grace` does; and on another database, `serve` takes a policy whose owner is `ada@localhost`, and then `ada` runs `up`.
///
/// Expected behavior:
/// - each is refused `already_exists`, exit 4, with one line, whose details give the database, the organisation and the person;
/// - its message says that the person is not the organisation's admin, and its fix to name a new database, or, where another user's `up` made the organisation, to run it as that user.
#[tokio::test]
async fn an_organisation_of_another_person_is_refused() {
    let repository = Folder::repository("another");
    let (theirs, served) = (empty().await, empty().await);
    let owned = folder("up served", "OPS", "ada@localhost");
    let people = fs::read_to_string(owned.join("people.toml")).unwrap();
    let people = people.replace("grace@example.com", "ada@localhost");
    fs::write(owned.join("people.toml"), people).unwrap();

    brought_up(&theirs, &repository, "ada");
    let by_another = refused(&theirs, &repository, "grace");
    served_from(&served, &owned);
    let by_serve = refused(&served, &repository, "ada");
    let names = [theirs.name().to_owned(), served.name().to_owned()];
    theirs.remove().await.unwrap();
    served.remove().await.unwrap();

    let runs = [(by_another, "grace@localhost"), (by_serve, "ada@localhost")];
    for (((exit, answer), person), name) in runs.into_iter().zip(names) {
        let error = &answer["error"];
        assert_eq!(
            (exit, &error["code"]),
            (Some(4), &json!("already_exists")),
            "{answer}"
        );
        assert_eq!(
            error["message"],
            json!(format!(
                "The organisation `local` is there already, and `{person}` is not its admin."
            ))
        );
        let database = error["details"]["database"].as_str().unwrap();
        assert!(database.ends_with(&format!("/{name}")), "{database}");
        assert_eq!(
            error["details"],
            json!({"database": database, "organisation": "local", "person": person})
        );
        assert_eq!(
            answer["fix"],
            "Name a new, empty database, and run `up` again; or, where another user's `up` made the organisation, run it as that user."
        );
    }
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
/// Scenario: `ada` runs `up` on an empty database, the organisation is marked removed by hand, and `ada` runs it again; and on another database, `serve` takes a policy that names no owner, and then `ada` runs `up`.
///
/// Expected behavior:
/// - each is refused `already_exists`, exit 4, the first saying that the id is never given again, and the second that it holds a policy;
/// - the fix of each is to name a new, empty database, and only the second's names `serve`;
/// - the second's log holds no line.
#[tokio::test]
async fn an_id_that_cannot_be_made_is_refused() {
    let repository = Folder::repository("removed");
    let (removed, held) = (empty().await, empty().await);

    brought_up(&removed, &repository, "ada");
    removed
        .kept("UPDATE organisations SET removed = made WHERE id = 'local'")
        .await
        .unwrap();
    let was_removed = refused(&removed, &repository, "ada");
    served_from(&held, &unowned("up held"));
    let holds_a_policy = refused(&held, &repository, "ada");
    let lines = log(&held, &LOCAL.parse().unwrap()).await;
    removed.remove().await.unwrap();
    held.remove().await.unwrap();

    for ((exit, answer), said, names_serve) in [
        (
            was_removed,
            "The organisation `local` was removed, and its id is never given again.",
            false,
        ),
        (
            holds_a_policy,
            "The organisation `local` is not made: its id already holds a policy.",
            true,
        ),
    ] {
        assert_eq!(
            (exit, &answer["error"]["code"], &answer["error"]["message"]),
            (Some(4), &json!("already_exists"), &json!(said))
        );
        let fix = answer["fix"].as_str().unwrap();
        assert!(fix.starts_with("Name a new, empty database"), "{fix}");
        assert_eq!(fix.contains("`serve`"), names_serve, "{fix}");
    }
    assert!(lines.is_empty(), "{lines:?}");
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

/// The person is the user's name, as `USER` gives it, else as `LOGNAME` does, and a user whose name no address can hold is refused before the database is opened.
///
/// Scenario: `up` is run on a database that no server answers, with `USER` and `LOGNAME` not set; with `USER` holding a space; with `USER` holding an `@`; and with `USER` empty and `LOGNAME` a name.
///
/// Expected behavior:
/// - the first three are refused `usage`, exit 2, with a fix that says to set `USER`;
/// - the last is not: it goes on to the database, which is `away`, exit 7.
#[test]
fn a_user_whose_name_no_address_can_hold_is_refused() {
    let folder = Folder::repository("nameless");
    let runs = [
        (None, None, 2, "usage"),
        (Some("ada lovelace"), None, 2, "usage"),
        (Some("ada@home"), None, 2, "usage"),
        (Some(""), Some("ada"), 7, "away"),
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
