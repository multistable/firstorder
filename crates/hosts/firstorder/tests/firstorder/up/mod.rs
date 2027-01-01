// SPDX-License-Identifier: Apache-2.0
//! `up`, run by the built program on a test database of its own, in a folder of the test's own that stands in a git repository, by a user whom the test names, whose home is in that folder. What it leaves in that user's credentials file is held in `credentials`, how that user is signed in from a browser, by what it says at a terminal, in `opened`, and that it serves a turn host by the key that it drew in `turns`.

mod credentials;
mod opened;

#[cfg(test)]
mod refused;
mod turns;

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

use crate::organisations::{files, last_and_first, log, policy_kept};
use crate::policy::folder;
use crate::running::{Running, program};
use crate::schema::admitted;
use crate::serve::{LOCAL, SAYINGS, VARIABLE, WAITS, asked, local, stopped};

/// The schema of `up`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../../contracts/up.json");

/// The chart's settings, which name the two database roles of a cell.
const CHART: &str = include_str!("../../../../../../charts/firstorder/values.yaml");

/// A folder of a test's own, outside every repository but one that the test makes in it. Dropped, it is removed.
pub(crate) struct Folder(PathBuf);

impl Folder {
    /// Makes the empty folder of the test `name`.
    fn new(name: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("firstorder-up-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        Self(folder.canonicalize().unwrap())
    }

    /// Makes the folder of the test `name` a repository, by an empty `.git`, and returns it.
    pub(crate) fn repository(name: &str) -> Self {
        let folder = Self::new(name);
        fs::create_dir_all(folder.0.join(".git")).unwrap();
        folder
    }

    /// Returns `up` of the built program, run in a folder below this one by the user `user`, whose home is a folder below it too.
    pub(crate) fn up(&self, user: &str) -> Command {
        let below = self.0.join("below");
        fs::create_dir_all(&below).unwrap();
        let mut command = program(&["up"]);
        command
            .current_dir(below)
            .env("USER", user)
            .env("HOME", self.0.join("home"));
        command
    }

    /// Returns where the user's credentials file is, in the home that [`Folder::up`] gives them.
    fn credentials(&self) -> PathBuf {
        self.0.join("home/.config/firstorder/credentials.toml")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Makes an empty test database whose server holds the two roles that `up` names, since the role that its address names may make none.
pub(crate) async fn empty() -> TestDatabase {
    let roles = ["firstorder_front", "firstorder_engine"];
    TestDatabase::create_with(WAITS, &roles).await.unwrap()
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

/// `up` runs every context's migrations itself, bottom-up as `migrate` does: access's, then the board's, then the flow's.
///
/// Scenario: `up` runs on an empty database once; the database is asked when each migration of each context was installed.
///
/// Expected behavior:
/// - each context's history holds its migrations;
/// - every migration of access's was installed before any of the board's, and every one of the board's before any of the flow's.
#[tokio::test]
async fn up_runs_each_contexts_migrations_bottom_up() {
    let test = empty().await;
    let folder = Folder::repository("migrations");
    let (access, board, flow) = (
        access_infrastructure::HISTORY,
        board_infrastructure::HISTORY,
        flow_infrastructure::HISTORY,
    );

    brought_up(&test, &folder, "ada");
    let below = last_and_first(&test, access, board).await;
    let above = last_and_first(&test, board, flow).await;
    test.remove().await.unwrap();

    assert!(below.0 < below.1, "access's, then the board's: {below:?}");
    assert!(above.0 < above.1, "the board's, then the flow's: {above:?}");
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

/// A second `up` by the same person finds what the first made, writes nothing over it, and serves where the first did.
///
/// Scenario: `ada` runs `up` on an empty database and stops it, and then runs it again.
///
/// Expected behavior:
/// - each is ready, at the same address, and names the same organisation and person;
/// - the organisation's log holds the two lines of its making after each, and the policy is still number 1;
/// - the credentials file is as the first left it, and the database keeps one token.
#[tokio::test]
async fn a_second_up_makes_nothing_twice() {
    let test = empty().await;
    let folder = Folder::repository("twice");
    let organisation = LOCAL.parse().unwrap();

    let first = brought_up(&test, &folder, "ada");
    let lines = log(&test, &organisation).await;
    let written = fs::read_to_string(folder.credentials()).unwrap();
    let second = brought_up(&test, &folder, "ada");
    let after = log(&test, &organisation).await;
    let left = fs::read_to_string(folder.credentials()).unwrap();
    let (grants, policy) = kept(&test, "ada@localhost").await;
    let one = test.kept(credentials::ONE_TOKEN).await;
    test.remove().await.unwrap();

    for (said, ready, _) in [&first, &second] {
        assert_eq!(*ready, 200);
        assert_eq!(
            (&said["organisation"], &said["person"]),
            (&json!("local"), &json!("ada@localhost"))
        );
    }
    assert_eq!(second.0["address"], first.0["address"]);
    assert!(left == written, "the file is as the first run left it");
    assert_eq!(one, Ok(()));
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(after, lines);
    assert_eq!(grants.len(), 1, "{grants:?}");
    assert_eq!(policy.map(|(number, _)| number), Some(1));
}

/// A policy that changed since `up` made the organisation is left in force by the next `up`.
///
/// Scenario: `ada` runs `up` on an empty database; another policy is then kept there, as number 2; and `ada` runs `up` again.
///
/// Expected behavior:
/// - the last run is ready;
/// - the policy in force is still number 2, with that policy's files.
#[tokio::test]
async fn a_policy_that_changed_is_left_in_force() {
    let test = empty().await;
    let repository = Folder::repository("changed");
    let changed = folder("up changed", "OPS", "grace@example.com");

    brought_up(&test, &repository, "ada");
    policy_kept(&test, &changed).await;
    let (_, ready, _) = brought_up(&test, &repository, "ada");
    let (_, policy) = kept(&test, "ada@localhost").await;
    test.remove().await.unwrap();

    assert_eq!(ready, 200);
    assert_eq!(policy, Some((2, files(&changed))));
}
