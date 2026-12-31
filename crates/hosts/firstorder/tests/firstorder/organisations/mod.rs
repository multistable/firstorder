// SPDX-License-Identifier: Apache-2.0
//! The commands of organisations, as the built program runs them on the database that `FIRSTORDER_DATABASE` names: the tables that it brings there, what it writes of an organisation, which is all kept or none, the code by which a member of it first signs in, what is kept of them once they do, and its automations, each with its token.

mod automation;
mod first_admin;
mod first_token;
mod invited;
mod local;
mod policies;
mod signed_in;
mod tables;

use std::fs;
use std::num::NonZeroU16;
use std::path::PathBuf;

use access_application::Store as _;
use access_domain::Email;
use access_infrastructure::bound;
use board_infrastructure::PostgresStore;
use board_ports::{Fed, Store as _};
use pg::{DatabaseRoles, TestDatabase};
use serde_json::{Value, json};
use wire::access::{At, GrantGiven, OrgCreated, OrganisationId, To};
use wire::board::{ActorId, Via};
use wire::log::{Entry, Event};
use wire::policy::{self, default_policy};

use self::first_token::{SERVER, file, keeps_no_token};
use crate::policy::folder;
use crate::running::{ended, program};
use crate::schema::admitted;
use crate::serve::{LOCAL, VARIABLE, fresh, local};
use crate::shaped::shaped;

mod addresses;

pub(crate) use self::automation::automation_made;
pub(crate) use self::invited::{code, created, invites};
pub(crate) use self::local::{files, made, made_with_token, migrated, policy_kept};
pub(crate) use self::tables::last_and_first;

/// The schema of `migrate`, as the repository holds it.
const MIGRATE: &str = include_str!("../../../../../../contracts/migrate.json");

/// The schema of `org create`, as the repository holds it.
const ORG_CREATE: &str = include_str!("../../../../../../contracts/org-create.json");

/// The schema of `org invite`, as the repository holds it.
const ORG_INVITE: &str = include_str!("../../../../../../contracts/org-invite.json");

/// The schema of `org list`, as the repository holds it.
const ORG_LIST: &str = include_str!("../../../../../../contracts/org-list.json");

/// The schema of `automation create`, as the repository holds it.
const AUTOMATION_CREATE: &str = include_str!("../../../../../../contracts/automation-create.json");

/// The words that make `acme`, whose first admin is Grace.
const ACME: [&str; 5] = ["org", "create", "acme", "--admin", "Grace@Example.com"];

/// Runs the built program with `words` on `test`, and returns the status that it exits with and its one line, which `schema` admits.
fn answered(test: &TestDatabase, words: &[&str], schema: &str) -> (Option<i32>, Value) {
    let mut command = program(words);
    test.hand_to(&mut command, VARIABLE);
    let (exit, answer) = ended(&mut command);
    assert!(admitted(schema, &answer), "{answer}");
    (exit, answer)
}

/// Runs `migrate` on `test` with the tests' two database roles, and with a file of the organisations `listed`, each its id and its admin's address, of the test `name`.
pub(crate) fn migrate(
    test: &TestDatabase,
    name: &str,
    listed: &[(&str, &str)],
) -> (Option<i32>, Value) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("firstorder-organisations");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join(format!("{name}.json"));
    let list: Vec<Value> = listed
        .iter()
        .map(|(id, admin)| json!({"id": id, "admin": admin}))
        .collect();
    fs::write(&file, Value::from(list).to_string()).unwrap();
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let words = [
        "migrate",
        "--callers-role",
        callers,
        "--platform-role",
        platform,
        "--organisations",
        file.to_str().unwrap(),
    ];
    answered(test, &words, MIGRATE)
}

/// Returns each organisation that `org list` lists on `test`, by its id, and whether it was removed.
pub(crate) fn listed(test: &TestDatabase) -> Vec<(String, bool)> {
    let (exit, answer) = answered(test, &["org", "list"], ORG_LIST);
    assert_eq!(exit, Some(0), "{answer}");
    let kept = answer["result"]["organisations"].as_array().unwrap();
    kept.iter()
        .map(|kept| {
            let id = kept["id"].as_str().unwrap().to_owned();
            (id, kept["removed"].is_string())
        })
        .collect()
}

/// Returns the first ten lines of the log of the organisation `id` on `test`, in their order.
pub(crate) async fn log(test: &TestDatabase, id: &OrganisationId) -> Vec<Entry> {
    let store = PostgresStore::new(bound(test.database().clone(), id));
    let feed = store
        .follow(None, NonZeroU16::new(10).unwrap())
        .await
        .unwrap();
    feed.lines
        .into_iter()
        .map(|fed| match fed {
            Fed::Line(line) => *line,
            Fed::Newer {
                seq,
                card: _,
                kind,
                v: _,
            } => panic!("the program does not know the line {seq:?}, of the kind {kind}"),
            Fed::Unread { seq, card: _, kind } => {
                panic!("the line {seq:?} does not read as one of the kind {kind}")
            }
        })
        .collect()
}

/// Returns the id of `acme`.
pub(crate) fn acme() -> OrganisationId {
    "acme".parse().unwrap()
}

/// `migrate` brings an empty database to the program's tables, granting to each role it names what that role may do, and makes each organisation of its file once: a later run makes those that are missing, and leaves the others as they were.
///
/// Scenario: on an empty database, `migrate` is run with `beta` and `acme`, in that order; then with `gamma` before the two, `acme` with another admin.
///
/// Expected behavior:
/// - the first run exits 0, and made `beta` and `acme`; the second made `gamma`, and says that `acme` and `beta` were kept;
/// - the callers' role may read a token, and the platform's may not;
/// - `org list` lists the three by their ids, none removed;
/// - `acme`'s log holds the two lines of the first run alone;
/// - the database keeps no token, of any of the three.
#[tokio::test]
async fn migrate_brings_the_tables_and_makes_each_organisation_once() {
    let test = fresh().await;

    let first = migrate(
        &test,
        "first",
        &[("beta", "ada@example.com"), ("acme", "grace@example.com")],
    );
    let second = migrate(
        &test,
        "second",
        &[
            ("gamma", "ada@example.com"),
            ("acme", "alan@example.com"),
            ("beta", "ada@example.com"),
        ],
    );
    let granted = test
        .kept(
            "DO $$ BEGIN
                IF NOT has_table_privilege('firstorder_test_callers', 'tokens', 'SELECT')
                    OR has_table_privilege('firstorder_test_platform', 'tokens', 'SELECT') THEN
                    RAISE EXCEPTION 'the two roles are granted otherwise';
                END IF;
            END $$",
        )
        .await;
    let listed = listed(&test);
    let lines = log(&test, &acme()).await;
    let no_token = keeps_no_token(&test).await;
    test.remove().await.unwrap();

    assert_eq!(
        (first.0, &first.1["result"]),
        (Some(0), &json!({"made": ["beta", "acme"], "kept": []})),
        "{first:?}"
    );
    assert_eq!(
        (second.0, &second.1["result"]),
        (
            Some(0),
            &json!({"made": ["gamma"], "kept": ["acme", "beta"]})
        ),
        "{second:?}"
    );
    assert_eq!(granted, Ok(()));
    let ids = ["acme", "beta", "gamma"].map(|id| (id.to_owned(), false));
    assert_eq!(listed, ids);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(no_token, "a token was kept that no line asked for");
}

/// `org create` writes all of an organisation: its first admin with the grant of that role, its policy, the two first lines of its log, which name no card, and the engine's place before them; and a second making of the id is refused and writes nothing.
///
/// Scenario: on a database that `migrate` brought to the tables with no organisation, `org create acme` is run with Grace's address, and run again.
///
/// Expected behavior:
/// - the first exits 0 and answers `acme` with its first admin's actor;
/// - the log holds `org.created`, with that answer, and then `grant.given`, of the role `admin` at the organisation to that actor, each by one other actor, the platform's, through the engine's door, under the policy 1, with no card and no cause;
/// - access keeps that grant, and Grace's address for that actor; the policy is the default one, its number 1; and the engine's place is there, at none;
/// - the second is refused `already_exists`, exit 4, saying that it is there already, and the log holds two lines still.
#[tokio::test]
async fn org_create_writes_all_of_an_organisation_once() {
    let test = fresh().await;
    let (migrated, _) = migrate(&test, "none", &[]);

    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    let lines = log(&test, &acme()).await;
    let admin: ActorId = serde_json::from_value(made["result"]["admin"].clone()).unwrap();
    let organisation = bound(test.database().clone(), &acme());
    let access = access_infrastructure::PostgresStore::new(organisation.clone());
    let board = PostgresStore::new(organisation);
    let unit = board.begin().await.unwrap();
    let (unit, grants) = access.grants(unit, admin).await.unwrap();
    let (unit, policy) = board.policy(unit).await.unwrap();
    board.finish(unit).await.unwrap();
    let grace: policy::Email = "grace@example.com".parse().unwrap();
    let grace = Email::read(&grace);
    let actors = access.actors(std::slice::from_ref(&grace)).await.unwrap();
    let place = test
        .kept(
            "DO $$ BEGIN
                IF (SELECT followed FROM places WHERE org = 'acme') IS DISTINCT FROM 0 THEN
                    RAISE EXCEPTION 'the engine has no place before the first line';
                END IF;
            END $$",
        )
        .await;
    let (again_exit, again) = answered(&test, &ACME, ORG_CREATE);
    let after = log(&test, &acme()).await;
    test.remove().await.unwrap();

    assert_eq!((migrated, exit), (Some(0), Some(0)), "{made}");
    assert_eq!(made["result"]["organisation"], "acme");
    let [created, given] = lines.as_slice() else {
        panic!("two lines: {lines:?}");
    };
    let owed = OrgCreated {
        organisation: acme(),
        admin,
    };
    assert_eq!(created.event, Event::OrgCreated(owed));
    let [grant] = grants.as_slice() else {
        panic!("one grant: {grants:?}");
    };
    let owed = GrantGiven {
        grant: grant.grant,
        to: To::Member(admin).into(),
        role: "admin".parse().unwrap(),
        at: At::Organisation.into(),
    };
    assert_eq!(grant, &owed);
    assert_eq!(given.event, Event::GrantGiven(owed));
    for (seq, line) in (1..).zip(&lines) {
        let numbers = (line.seq.get().get(), line.policy.get().get());
        assert_eq!(numbers, (seq, 1), "{line:?}");
        assert_eq!((line.spot, line.cause), (None, None), "{line:?}");
        assert_eq!(
            (&line.via, line.actor),
            (&Via::Engine.into(), created.actor)
        );
        assert_ne!(line.actor, admin);
    }
    let policy = policy.map(|kept| (kept.number.get().get(), kept.files));
    assert_eq!(policy, Some((1, default_policy())));
    assert_eq!(actors.get(&grace), Some(&admin));
    assert_eq!(place, Ok(()));
    assert_eq!(
        (again_exit, &again["error"]["code"]),
        (Some(4), &json!("already_exists"))
    );
    assert_eq!(
        again["error"]["message"],
        "The organisation `acme` is there already."
    );
    assert_eq!(after, lines);
}

/// An id that holds a policy and no organisation is refused by either command that makes one, which writes nothing there, so that the policy kept there stays the one in force; and `migrate` is refused at that id, with those before it in its file made and those after it not.
///
/// Scenario: a made-up policy is kept under the id `local` on a database of the program's tables that holds no organisation; `org create local` is run with a first token to a new file, and then `migrate` with `beta`, `local` and `gamma` in its file, in that order.
///
/// Expected behavior:
/// - each is refused `already_exists`, exit 4, saying that the id already holds a policy, with the id in its details; the fix of each says to take another id, or, of `migrate`, to take the organisation out of its file;
/// - the policy in force is still the one that was kept, the number 1;
/// - `org list` lists `beta` alone, not removed;
/// - no file is left, and the database keeps no token.
#[tokio::test]
async fn an_id_that_holds_a_policy_and_no_organisation_is_refused_and_keeps_its_policy() {
    let test = fresh().await;
    shaped(test.database()).await;
    let policy = folder("held by a policy", "OPS", "grace@example.com");
    policy_kept(&test, &policy).await;

    let path = file("held");
    let token = path.to_str().unwrap();
    let words = ["org", "create", LOCAL, "--admin", "grace@example.com"];
    let giving = ["--first-token", token, "--server", SERVER];
    let created = answered(&test, &[words.as_slice(), &giving].concat(), ORG_CREATE);
    let left = path.exists();
    let migrated = migrate(
        &test,
        "held",
        &[
            ("beta", "ada@example.com"),
            (LOCAL, "grace@example.com"),
            ("gamma", "ada@example.com"),
        ],
    );
    let board = PostgresStore::new(local(&test));
    let (_, kept) = board.policy(board.begin().await.unwrap()).await.unwrap();
    let listed = listed(&test);
    let no_token = keeps_no_token(&test).await;
    test.remove().await.unwrap();

    let fixes = [
        "Make the organisation under another id; `org list` lists those that the database keeps.",
        "Take the organisation out of the file of `--organisations`, or list it there by another id; then run `migrate` again.",
    ];
    for ((exit, answer), fix) in [created, migrated].into_iter().zip(fixes) {
        assert_eq!(
            (exit, &answer["error"]["code"], &answer["error"]["message"]),
            (
                Some(4),
                &json!("already_exists"),
                &json!("The organisation `local` is not made: its id already holds a policy.")
            ),
            "{answer}"
        );
        assert_eq!(answer["error"]["details"]["organisation"], LOCAL);
        assert_eq!(answer["fix"], fix);
    }
    let kept = kept.map(|kept| (kept.number.get().get(), kept.files));
    assert_eq!(kept, Some((1, files(&policy))));
    assert_eq!(listed, [("beta".to_owned(), false)]);
    assert!(!left, "a file is left");
    assert!(no_token, "a token was kept");
}

/// `org list` lists a hundred organisations at most, and names the last of them only where the database keeps one more.
///
/// Scenario: on a database that `migrate` brought to the tables, 101 organisations, `org-100` to `org-200`, are kept by hand; `org list` is run, and then `org list --after org-100`, after which 100 are left.
///
/// Expected behavior:
/// - each exits 0 and lists 100: the first from `org-100` to `org-199`, and the second from `org-101` to `org-200`;
/// - the first alone names its last, `org-199`, to list from.
#[tokio::test]
async fn a_list_that_is_cut_names_its_last_and_a_whole_one_does_not() {
    let test = fresh().await;
    let (migrated, _) = migrate(&test, "many", &[]);
    test.kept(
        "INSERT INTO organisations (id, made)
        SELECT 'org-' || n, now() FROM generate_series(100, 200) AS n",
    )
    .await
    .unwrap();

    let cut = answered(&test, &["org", "list"], ORG_LIST);
    let whole = answered(&test, &["org", "list", "--after", "org-100"], ORG_LIST);
    test.remove().await.unwrap();

    assert_eq!(migrated, Some(0));
    for ((exit, answer), first, last, after) in [
        (cut, "org-100", "org-199", json!("org-199")),
        (whole, "org-101", "org-200", Value::Null),
    ] {
        let listed = answer["result"]["organisations"].as_array().unwrap();
        assert_eq!((exit, listed.len()), (Some(0), 100), "{answer}");
        assert_eq!(
            (&listed[0]["id"], &listed[99]["id"]),
            (&json!(first), &json!(last))
        );
        assert_eq!(answer["result"]["after"], after);
    }
}

/// An organisation whose last row fails keeps nothing: neither its row nor its log, so that the same command makes it whole once the cause is gone.
///
/// Scenario: on a database that `migrate` brought to the tables, a constraint is planted that refuses the engine's place, the last row of a making; `org create acme` is run; the constraint is taken away, and it is run again.
///
/// Expected behavior:
/// - the first is refused `bug`, and `org list` lists nothing;
/// - the second exits 0, and the log holds its two lines, from 1.
#[tokio::test]
async fn an_organisation_whose_last_row_fails_keeps_nothing() {
    let test = fresh().await;
    let (migrated, _) = migrate(&test, "planted", &[]);
    test.kept("ALTER TABLE places ADD CONSTRAINT planted CHECK (followed > 0)")
        .await
        .unwrap();

    let (_, failed) = answered(&test, &ACME, ORG_CREATE);
    let kept = listed(&test);
    test.kept("ALTER TABLE places DROP CONSTRAINT planted")
        .await
        .unwrap();
    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    let lines = log(&test, &acme()).await;
    test.remove().await.unwrap();

    assert_eq!(migrated, Some(0));
    assert_eq!(failed["error"]["code"], "bug", "{failed}");
    assert!(kept.is_empty(), "{kept:?}");
    assert_eq!(exit, Some(0), "{made}");
    let numbers: Vec<u64> = lines.iter().map(|line| line.seq.get().get()).collect();
    assert_eq!(numbers, [1, 2]);
}

/// The id of an organisation that was removed is never given again, by either command that makes one, and `org list` says that it was removed; `migrate` is refused at that id, with those before it in its file made and those after it not, and makes the rest once it is run again without it.
///
/// Scenario: `migrate` makes `acme`, which is then marked removed by hand; `org create acme` is run, and then `migrate` with `beta`, `acme` and `gamma` in its file, in that order; last, `migrate` is run with `beta` and `gamma` alone.
///
/// Expected behavior:
/// - `org create`, and `migrate` with `acme` in its file, are each refused `already_exists`, exit 4, saying that the id is never given again;
/// - after the refused `migrate`, `org list` lists `acme` as removed, and `beta`, and not `gamma`;
/// - the last `migrate` exits 0, and says that `beta` was kept and that it made `gamma`;
/// - `acme`'s log holds the two lines of its making alone.
#[tokio::test]
async fn a_removed_organisations_id_is_never_given_again() {
    let test = fresh().await;
    let (made, _) = migrate(&test, "removed", &[("acme", "grace@example.com")]);
    test.kept("UPDATE organisations SET removed = made WHERE id = 'acme'")
        .await
        .unwrap();

    let created = answered(&test, &ACME, ORG_CREATE);
    let [beta, gamma] = ["beta", "gamma"].map(|id| (id, "ada@example.com"));
    let migrated = migrate(
        &test,
        "removed",
        &[beta, ("acme", "grace@example.com"), gamma],
    );
    let listed = listed(&test);
    let (rest_exit, rest) = migrate(&test, "removed", &[beta, gamma]);
    let lines = log(&test, &acme()).await;
    test.remove().await.unwrap();

    assert_eq!(made, Some(0));
    for (exit, answer) in [created, migrated] {
        assert_eq!(
            (exit, &answer["error"]["code"], &answer["error"]["message"]),
            (
                Some(4),
                &json!("already_exists"),
                &json!("The organisation `acme` was removed, and its id is never given again.")
            )
        );
    }
    let kept = [("acme", true), ("beta", false)].map(|(id, removed)| (id.to_owned(), removed));
    assert_eq!(listed, kept);
    assert_eq!(
        (rest_exit, &rest["result"]),
        (Some(0), &json!({"made": ["gamma"], "kept": ["beta"]})),
        "{rest}"
    );
    assert_eq!(lines.len(), 2, "{lines:?}");
}

/// Each command of organisations but `migrate`, on a database that is not of the program's tables, is a wrong line, which writes nothing there and says what brings it to them.
///
/// Scenario: each is run on an empty database.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, whose fix names `migrate`;
/// - the database holds no table.
#[tokio::test]
async fn a_database_without_the_tables_is_refused_and_told_of_migrate() {
    let test = fresh().await;

    let created = answered(&test, &ACME, ORG_CREATE);
    let inviting = ["org", "invite", "acme", "--code", "no-such-folder/code"];
    let invited = answered(&test, &inviting, ORG_INVITE);
    let automating = automation::deploys("acme", "no-such-folder/token");
    let automated = answered(&test, &automating, AUTOMATION_CREATE);
    let listed = answered(&test, &["org", "list"], ORG_LIST);
    let tables = test.tables().await.unwrap();
    test.remove().await.unwrap();

    for (exit, answer) in [created, invited, automated, listed] {
        assert_eq!((exit, &answer["error"]["code"]), (Some(2), &json!("usage")));
        let fix = answer["fix"].as_str().unwrap();
        assert!(fix.contains("`migrate`"), "{fix}");
    }
    assert!(tables.is_empty(), "{tables:?}");
}
