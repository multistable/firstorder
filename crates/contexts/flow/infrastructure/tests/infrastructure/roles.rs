// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of the flow's two database roles: the row rule on the tables that carry an organisation, which neither passes by, and which the platform's alone reads across, bound to none; what each is granted, and nothing else; what each is refused, a change of the history of migrations among it; and a run of the migrations not told both of their names, which is refused, and the store's manifest and its migrations, which say the keys that a run is told.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use firstorder_flow_infrastructure::{
    HISTORY, PostgresAttempts, PostgresCell, PostgresPools, PostgresStore, migrate,
};
use flow_ports::suite::{Stores, at, by_token, card, lease};
use flow_ports::{Attempts, Cell, Failure, Pools, Store};
use jiff::Timestamp;
use pg::{Across, Failure as Postgres, TestDatabase, Unmigrated, catalogue, keyed_across};
use sqlx::AssertSqlSafe;
use sqlx::migrate::Migrator;
use wire::access::OrganisationId;

use crate::empty::{DatabaseRole, Empty, bound};

/// What the flow's migrations grant to anyone but the tables' owner, each a database role, a table or a sequence, and a privilege, in their order: what each call of the store needs, and nothing else.
const GRANTED: [(&str, &str, &str); 34] = [
    // `lock_claims` and `lock_offers`, which read what a pool claimed and what waits for it;
    // `keep_claim`, which reads the work order; and `keep_listed`, which finds each attempt.
    (TestDatabase::ROLES.callers, "attempts", "SELECT"),
    // `keep_claim` and `keep_listed`, which keep when a claim was last heard of.
    (TestDatabase::ROLES.callers, "attempts.heard_at", "UPDATE"),
    // `keep_listed`, which keeps that a call listed an attempt.
    (TestDatabase::ROLES.callers, "attempts.listed", "UPDATE"),
    // `keep_claim`, which names the runner that claimed an attempt; and the locks of
    // `lock_claims` and `lock_offers`, which ask one of the three.
    (TestDatabase::ROLES.callers, "attempts.runner", "UPDATE"),
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.callers, "flow_migrations", "SELECT"),
    // `keep_pool`, `lock_organisation` and `share_organisation`, which make the
    // organisation's row where there is none.
    (TestDatabase::ROLES.callers, "organisation_flow", "INSERT"),
    // `lock_organisation` and `share_organisation`, which read the pause.
    (TestDatabase::ROLES.callers, "organisation_flow", "SELECT"),
    // `keep_pause`, which keeps the three values of a pause, or clears them; and the two
    // locks of the row, which ask one of them.
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_by",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_since",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "organisation_flow.paused_why",
        "UPDATE",
    ),
    // The read of what the engine has taken, by its organisation: `taken`, as a call of a
    // pool's is to make it, to learn that what it told was acted on.
    (TestDatabase::ROLES.callers, "places.org", "SELECT"),
    (TestDatabase::ROLES.callers, "places.taken", "SELECT"),
    // `keep_pool`, which makes a pool.
    (TestDatabase::ROLES.callers, "pools", "INSERT"),
    // `lock_pool`, which reads it.
    (TestDatabase::ROLES.callers, "pools", "SELECT"),
    // `keep_active` and `keep_none_active`, which move it; and `lock_pool`'s lock, which
    // asks it.
    (TestDatabase::ROLES.callers, "pools.active", "UPDATE"),
    // `keep_active`, which makes a runner's row as it first registers.
    (TestDatabase::ROLES.callers, "runners", "INSERT"),
    // `keep_active`, whose insert reads the row that it finds, and `keep_heard`, which
    // finds a runner's.
    (TestDatabase::ROLES.callers, "runners", "SELECT"),
    // `keep_active`, which keeps what a runner that registers again says, and
    // `keep_heard`, what one that is heard does.
    (TestDatabase::ROLES.callers, "runners.build", "UPDATE"),
    (TestDatabase::ROLES.callers, "runners.heard_at", "UPDATE"),
    (TestDatabase::ROLES.callers, "runners.version", "UPDATE"),
    // `remove_offer` and `remove_gone`, which remove an offer and an attempt that is gone.
    (TestDatabase::ROLES.platform, "attempts", "DELETE"),
    // `keep_offer`, which makes an attempt's row.
    (TestDatabase::ROLES.platform, "attempts", "INSERT"),
    // `lock_attempts`, which reads a card's; and the other four, which find a turn's.
    (TestDatabase::ROLES.platform, "attempts", "SELECT"),
    // `keep_stopped`, which writes it; and `lock_attempts`'s lock, which asks it.
    (
        TestDatabase::ROLES.platform,
        "attempts.stopped_at",
        "UPDATE",
    ),
    // The cell's `claim`, `renew` and `give_back`, and `fence`, which read the fleet's row
    // under its lock.
    (TestDatabase::ROLES.platform, "fleet", "SELECT"),
    // The cell's `claim`, `renew` and `give_back`, which write the lease into it; and its
    // lock, which asks it.
    (TestDatabase::ROLES.platform, "fleet", "UPDATE"),
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.platform, "flow_migrations", "SELECT"),
    // The cell's `claim`, which draws the lease's number.
    (TestDatabase::ROLES.platform, "leases", "USAGE"),
    // `mark_due` and `take_to`, which make an organisation's place where it has none.
    (TestDatabase::ROLES.platform, "places", "INSERT"),
    // `place`, which reads it under its lock; `taken`, which reads what is taken;
    // `mark_due` and `take_to`, which read each as they move it;
    // and the cell's `places`, which reads every organisation's.
    (TestDatabase::ROLES.platform, "places", "SELECT"),
    // `mark_due` and `take_to`, which move it; and `place`'s lock, which asks it.
    (TestDatabase::ROLES.platform, "places", "UPDATE"),
    // `mark_due`, `keep_due` and `keep_failing`, which make a card's due time where it
    // has none.
    (TestDatabase::ROLES.platform, "runs", "INSERT"),
    // `due_at` and `due`, which read it; `failing_since`, which reads since when the card
    // has failed; `mark_due`, which reads the due time as it moves it; and the cell's
    // `organisations_due`, which reads every organisation's.
    (TestDatabase::ROLES.platform, "runs", "SELECT"),
    // `mark_due`, `keep_due` and `keep_failing`, which move it, the last two with since
    // when the card has failed.
    (TestDatabase::ROLES.platform, "runs", "UPDATE"),
];

/// Returns the organisation's id `text`.
fn id(text: &str) -> OrganisationId {
    text.parse().unwrap()
}

/// The store runs as the database role that a test makes it as, and as the platform's where the test names none.
///
/// Scenario: an empty database of the flow's shape is made with no database role named, one with the callers' named and one with the migrations'; a unit of the store on each, and one bound to no organisation, read the role that they run as.
///
/// Expected behavior:
/// - with none named, both run as the platform's database role; with one named, as that one.
#[tokio::test]
async fn the_store_runs_as_the_database_role_that_it_is_made_as() {
    let made = tokio::join!(
        Empty::create(),
        Empty::create_as(DatabaseRole::Callers),
        Empty::create_as(DatabaseRole::Migrations),
    );
    let mut ran = Vec::new();
    for made in <[_; 3]>::from(made) {
        let empty = made.unwrap();
        for mut unit in [empty.begin(at(0, 0)).await, empty.unbound().await] {
            let role: String = sqlx::query_scalar("SELECT current_user::text")
                .fetch_one(unit.connection())
                .await
                .unwrap();
            ran.push(role);
        }
        empty.remove().await.unwrap();
    }

    let (callers, platform) = (TestDatabase::ROLES.callers, TestDatabase::ROLES.platform);
    let owner = "firstorder_test_owner";
    assert_eq!(ran, [platform, platform, callers, callers, owner, owner]);
}

/// The flow's migrations leave its two database roles passing no row rule by.
///
/// Scenario: on an empty database of the flow's shape, the catalogue is read for the flow's two database roles.
///
/// Expected behavior:
/// - the catalogue finds no flaw.
#[tokio::test]
async fn the_database_roles_pass_no_row_rule_by() {
    let empty = Empty::create().await.unwrap();

    let flaws = catalogue(
        empty.database(),
        &[TestDatabase::ROLES.callers, TestDatabase::ROLES.platform],
    )
    .await;
    empty.remove().await.unwrap();

    assert_eq!(flaws, Ok(vec![]));
}

/// The flow's migrations keep each organisation's rows apart: every table but the fleet's and the history carries the organisation's key `org`, under the row rule, first in each of its unique indexes, and no view or function runs with its owner's rights; and the one read across organisations is the platform's database role's, bound to none, of the engine's places and the cards' due times, which hold ids, numbers and times alone.
///
/// Scenario: on an empty database of the flow's shape, the catalogue is read for the key `org`, with `fleet` and the history named as carrying none, and with the platform's database role's read across organisations of `places` and `runs`.
///
/// Expected behavior:
/// - the catalogue finds no gap.
#[tokio::test]
async fn the_tables_keep_each_organisations_rows_apart() {
    let empty = Empty::create().await.unwrap();

    let across = Across {
        tables: &["places", "runs"],
        role: TestDatabase::ROLES.platform,
    };
    let gaps = keyed_across(empty.database(), "org", &["fleet", HISTORY], across).await;
    empty.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
}

/// The flow's migrations grant each database role what its calls need, the platform's those of the store, of the attempts' side and of the cell's side and the callers' those of the pools' side, and nothing else: no other privilege, no other table or sequence and no column, and nothing to any other role or to every role.
///
/// Scenario: on an empty database of the flow's shape, every grant on a table or a sequence of its schema, or on a column, to anyone but its owner is read from the catalogue.
///
/// Expected behavior:
/// - the grants are the list that names, for each, the store's call that needs it.
#[tokio::test]
async fn each_database_role_is_granted_what_its_calls_need_and_nothing_else() {
    let empty = Empty::create().await.unwrap();
    let grants = TestDatabase::grants(empty.database()).await.unwrap();
    empty.remove().await.unwrap();
    let granted: Vec<(String, String, String)> = GRANTED
        .iter()
        .map(|&(role, table, privilege)| (role.to_owned(), table.to_owned(), privilege.to_owned()))
        .collect();

    assert_eq!(grants, granted);
}

/// Each of the flow's database roles is refused, as a right not held, what it is not granted: the callers', every call of the store and of the cell's side, its reads of every organisation among them, every call of the attempts' side that writes, though it may lock a card's attempts, and what no call makes, a change of a pool's slots and its removal, and of an attempt, its work order; the platform's, every call of the pools' side that needs no other first, and what no call makes, a due time's removal, and a change of an attempt's work order or of its runner (of a pool); and either, a change of the history of migrations, which the migrations' database role alone writes.
///
/// Scenario: on an empty database of the flow's shape, the store of `acme` as the callers' database role is fenced for the lease 1 in a unit, and reads the cards due outside one; the cell's side as the callers' database role claims the lease, renews the lease 1, gives it back, reads every place and reads which organisations hold cards due; a unit of `acme`'s attempts' side as the callers' database role locks a card's; the store of `acme`'s pools as the platform's database role keeps a pool, locks one, and locks the organisation's row, each in a unit; the platform's database role deletes `acme`'s due times by hand, in a transaction bound to `acme`, and changes the work orders of its attempts and their runners, each in one, and the callers' changes the slots of `acme`'s pools and deletes them, and makes, stops, lapses and deletes an attempt, and changes its work order, each in one; then the callers' database role and the platform's each delete the history's rows.
///
/// Expected behavior:
/// - each of the callers' seven calls of the store and of the cell's side, and of the platform's three, is `Corrupt`, with the code of a right not held, `42501`, and the lock of a card's attempts finds none;
/// - each statement by hand, on the history among them, is refused with that code.
#[tokio::test]
async fn each_database_role_is_refused_what_it_is_not_granted() {
    let empty = Empty::create().await.unwrap();
    let callers = empty.callers();
    let acme = id("acme");
    let store = PostgresStore::new(bound(&callers, &acme));
    let micros = Timestamp::from(at(0, 0)).as_microsecond();
    let unit = bound(&callers, &acme).fixed(micros).begin().await.unwrap();
    let fenced = store.fence(unit, lease(1)).await.err();
    let due = store.due(at(0, 0), NonZeroU16::MIN).await.err();
    let cell = PostgresCell::new(callers.fixed(micros));
    let cell_calls = [
        cell.claim().await.err(),
        cell.renew(lease(1)).await.err(),
        cell.give_back(lease(1)).await.err(),
        cell.places().await.map(drop).err(),
        cell.organisations_due().await.map(drop).err(),
    ];
    let unit = bound(&callers, &acme).begin().await.unwrap();
    let attempts = PostgresAttempts::new(bound(&callers, &acme));
    let locked = attempts.lock_attempts(unit, card(1)).await;
    let locked = locked.map(|(_, kept)| kept);
    let main = by_token("main", 1);
    let pools = PostgresPools::new(bound(empty.served(), &acme));
    let pool_calls = [
        pools
            .keep_pool(empty.begin(at(0, 0)).await, &main)
            .await
            .err(),
        pools
            .lock_pool(empty.begin(at(0, 0)).await, &main.id)
            .await
            .err(),
        pools
            .lock_organisation(empty.begin(at(0, 0)).await)
            .await
            .err(),
    ];
    let mut refused = Vec::new();
    for (role, statement) in [
        (empty.served(), "DELETE FROM runs"),
        (empty.served(), "UPDATE attempts SET work_order = '{}'"),
        (empty.served(), "UPDATE attempts SET runner = 'one'"),
        (&callers, "UPDATE pools SET slots = '{}'"),
        (&callers, "DELETE FROM pools"),
        (&callers, "INSERT INTO attempts (org) VALUES ('acme')"),
        (&callers, "UPDATE attempts SET stopped_at = now()"),
        (&callers, "UPDATE attempts SET lapsed_at = now()"),
        (&callers, "UPDATE attempts SET work_order = '{}'"),
        (&callers, "DELETE FROM attempts"),
    ] {
        let mut writing = bound(role, &acme).begin().await.unwrap();
        let written = sqlx::query(statement).execute(writing.connection()).await;
        refused.push(written.err());
    }
    for role in [callers, empty.served().clone()] {
        let mut writing = role.begin().await.unwrap();
        let written = sqlx::query(AssertSqlSafe(format!("DELETE FROM {HISTORY}")))
            .execute(writing.connection())
            .await;
        refused.push(written.err());
    }
    empty.remove().await.unwrap();
    let refused: Vec<Option<String>> = refused
        .into_iter()
        .map(|error| error.map(|error| TestDatabase::code(&Postgres::of(&error))))
        .collect();

    let corrupt = Some(Failure::Corrupt("Postgres failed with `42501`.".to_owned()));
    assert_eq!([fenced, due], [&corrupt; 2].map(Clone::clone));
    assert_eq!(locked, Ok(vec![]));
    assert_eq!(cell_calls, [&corrupt; 5].map(Clone::clone));
    assert_eq!(pool_calls, [corrupt.clone(), corrupt.clone(), corrupt]);
    assert_eq!(refused, vec![Some("42501".to_owned()); 12]);
}

/// A run of the flow's migrations that is not told both of its database roles' names is refused, with what to tell it, and keeps nothing, so that a later run told them grants to them.
///
/// Scenario: on an empty database made with the flow's two database roles, the flow's migrations are run under their history, told no name, as a run by hand is; then told only the callers'; then told only the platform's; then told both, after which the store of `acme`, as the platform's database role, reads the cards due.
///
/// Expected behavior:
/// - each of the first three runs is refused by the migration that grants, with the code of a raised exception, `P0001`, and the sentence that says what to tell it; it keeps no table and no history;
/// - the fourth runs, and the platform's database role finds no card due.
#[tokio::test]
async fn a_run_not_told_both_names_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &[]).await;
    let callers_alone = pg::migrate(
        empty.database(),
        HISTORY,
        sqlx::migrate!(),
        &TestDatabase::ROLES.told()[..1],
    )
    .await;
    let platform_alone = pg::migrate(
        empty.database(),
        HISTORY,
        sqlx::migrate!(),
        &TestDatabase::ROLES.told()[1..],
    )
    .await;
    let tables = empty.tables().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let found = PostgresStore::new(bound(empty.served(), &id("acme")))
        .due(at(0, 0), NonZeroU16::MIN)
        .await;
    empty.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations put a row rule on its tables for the callers' database role and for the platform's, and grant to the platform's, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    }));
    assert_eq!(
        [untold, callers_alone, platform_alone],
        [refused.clone(), refused.clone(), refused]
    );
    assert_eq!(tables, Vec::<String>::new());
    assert_eq!(found, Ok(vec![]));
}

/// The migration that makes the pools' tables is refused, as the one that first granted is, on a database that ran those before it, where its run is not told both of the flow's database roles' names; and it keeps nothing, so that a later run told them makes the tables.
///
/// Scenario: an empty database runs the flow's migrations before the fifth, told both names; then every migration, told only the callers' name; then every migration, told both, after which the store of `acme`'s pools, as the callers' database role, locks a pool.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the database holds no table of the pools';
/// - the third runs, and the callers' database role finds no pool.
#[tokio::test]
async fn a_run_that_makes_the_pools_tables_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let before: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|migration| migration.version < 5)
        .cloned()
        .collect();
    let (before, told) = (
        Migrator::with_migrations(before),
        TestDatabase::ROLES.told(),
    );
    pg::migrate(empty.database(), HISTORY, before, &told)
        .await
        .unwrap();
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told[..1]).await;
    let tables = empty.tables().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let acme = bound(&empty.callers(), &id("acme"));
    let unit = acme.begin().await.unwrap();
    let locked = PostgresPools::new(acme)
        .lock_pool(unit, &"main".parse().unwrap())
        .await
        .map(|(_, pool)| pool);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations put a row rule on the tables of the pools for the callers' database role and for the platform's, and grant to the callers', and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert!(
        !tables.contains(&"pools".to_owned()),
        "a refused run kept {tables:?}"
    );
    assert_eq!(locked, Ok(None));
}

/// The migration that makes the attempts' table is refused, as the one that first granted is, on a database that ran those before it, where its run is not told both of the flow's database roles' names; and it keeps nothing, so that a later run told them makes the table.
///
/// Scenario: an empty database runs the flow's migrations before the sixth, told both names; then every migration, told only the callers' name, and told only the platform's; then every migration, told both, after which the store of `acme`'s attempts, as the platform's database role, locks those of a card.
///
/// Expected behavior:
/// - the second run and the third are refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the database holds no table of the attempts;
/// - the fourth runs, and the platform's database role finds no attempt.
#[tokio::test]
async fn a_run_that_makes_the_attempts_table_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let before: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|migration| migration.version < 6)
        .cloned()
        .collect();
    let (before, told) = (
        Migrator::with_migrations(before),
        TestDatabase::ROLES.told(),
    );
    pg::migrate(empty.database(), HISTORY, before, &told)
        .await
        .unwrap();
    let callers_alone = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told[..1]).await;
    let platform_alone = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told[1..]).await;
    let tables = empty.tables().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let unit = empty.begin(at(0, 0)).await;
    let locked = empty.attempts().lock_attempts(unit, card(1)).await;
    let locked = locked.map(|(_, kept)| kept);
    empty.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations put a row rule on the table of the attempts for the callers' database role and for the platform's, and grant to the platform's, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    }));
    assert_eq!([callers_alone, platform_alone], [refused.clone(), refused]);
    assert!(
        !tables.contains(&"attempts".to_owned()),
        "a refused run kept {tables:?}"
    );
    assert_eq!(locked, Ok(vec![]));
}

/// The migration that grants the callers' database role what it does with the attempts is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants.
///
/// Scenario: an empty database runs the flow's migrations before the seventh, told both names; then every migration, told only the platform's; then the versions that ran are read; then every migration is run, told both, after which the callers' database role reads the attempts by hand, bound to `acme`.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first six;
/// - the third runs, and the read is let through.
#[tokio::test]
async fn a_run_that_grants_the_callers_the_attempts_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    let before: Vec<_> = sqlx::migrate!()
        .iter()
        .filter(|migration| migration.version < 7)
        .cloned()
        .collect();
    let (before, told) = (
        Migrator::with_migrations(before),
        TestDatabase::ROLES.told(),
    );
    pg::migrate(empty.database(), HISTORY, before, &told)
        .await
        .unwrap();
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), &told[1..]).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let acme = bound(&empty.callers(), &id("acme"));
    let mut unit = acme.begin().await.unwrap();
    let read = sqlx::query("SELECT FROM attempts")
        .execute(unit.connection())
        .await
        .map(|read| read.rows_affected())
        .map_err(|error| TestDatabase::code(&Postgres::of(&error)));
    drop(unit);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role what it does with the table of the attempts, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, [1, 2, 3, 4, 5, 6]);
    assert_eq!(read, Ok(0));
}

/// The manifest of the flow's store, whose `told` the check of the queries' descriptions reads.
const MANIFEST: &str = include_str!("../../Cargo.toml");

/// The flow's manifest declares, and its migrations read, the keys of its two database roles that `migrate` tells them, and no other: those of `pg`'s `DatabaseRoles::told`, their one home.
///
/// Scenario: the keys of `DatabaseRoles::told` are taken; the store's manifest is read for the keys that it declares its migrations are told, and its migrations for the keys that they read.
///
/// Expected behavior:
/// - the manifest declares those keys, and the migrations read those keys.
#[test]
fn the_manifest_and_the_migrations_say_the_keys_that_migrate_tells() {
    let keys: BTreeSet<String> = TestDatabase::ROLES
        .told()
        .iter()
        .map(|&(key, _)| key.to_owned())
        .collect();

    let declared = pg::told_declared(MANIFEST);
    let read = pg::told_read(&sqlx::migrate!());

    assert_eq!([declared, read], [keys.clone(), keys]);
}
