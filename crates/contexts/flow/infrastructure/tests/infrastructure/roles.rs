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
use crate::granted::GRANTED;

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

/// The flow's migrations keep each organisation's rows apart: every table but the fleet's and the history carries the organisation's key `org`, under the row rule, first in each of its unique indexes, and no view or function runs with its owner's rights; and the one read across organisations is the platform's database role's, bound to none, of the engine's places, the cards' due times, the effects and which organisations have a pool, which hold ids, numbers and times alone.
///
/// Scenario: on an empty database of the flow's shape, the catalogue is read for the key `org`, with `fleet` and the history named as carrying none, and with the platform's database role's read across organisations of `effects`, `places`, `pooled` and `runs`.
///
/// Expected behavior:
/// - the catalogue finds no gap.
#[tokio::test]
async fn the_tables_keep_each_organisations_rows_apart() {
    let empty = Empty::create().await.unwrap();

    let across = Across {
        tables: &["effects", "places", "pooled", "runs"],
        role: TestDatabase::ROLES.platform,
    };
    let gaps = keyed_across(empty.database(), "org", &["fleet", HISTORY], across).await;
    empty.remove().await.unwrap();

    assert_eq!(gaps, Ok(vec![]));
}

/// The flow's migrations grant each database role what its calls need, the platform's those of the store, of the attempts' side, of the effects' side and of the cell's side and the callers' those of the pools' side, of the turn hosts' side and the front's read of when the lease runs out, how many beats failed and since when the oldest card and the oldest effect are due, and nothing else: no other privilege, no other table or sequence and no column, and nothing to any other role or to every role.
///
/// Scenario: on an empty database of the flow's shape, every grant on a table or a sequence of its schema, or on a column, to anyone but its owner is read from the catalogue.
///
/// Expected behavior:
/// - the grants are the list that names, for each, the call that needs it.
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

/// Each of the flow's database roles is refused, as a right not held, what it is not granted: the callers', every call of the store and of the cell's side, its reads of every organisation among them, every read of the fleet's row but when the lease runs out, how many beats failed and since when the oldest card and the oldest effect are due, with its lock and its change, every call of the attempts' side that writes but the one that keeps a stop, whose column a report marks, the one that keeps a work order's signature among them, though it may lock a card's attempts, and what no call makes, a change of a pool's slots and its removal, of an attempt, its work order, and any read of a card's due time or of an effect; the platform's, every call of the pools' side that needs no other first, and what no call makes, a due time's removal, and a change of an attempt's work order, of its runner (of a pool) or of what it reported, or of an effect's card, the read of who paused the organisation, and a change of its pause; and either, a change of the history of migrations, which the migrations' database role alone writes.
///
/// Scenario: on an empty database of the flow's shape, the store of `acme` as the callers' database role is fenced for the lease 1 in a unit, and reads the cards due outside one; the cell's side as the callers' database role claims the lease, renews the lease 1, gives it back, reads every place and reads which organisations hold cards due; a unit of `acme`'s attempts' side as the callers' database role locks a card's; the store of `acme`'s pools as the platform's database role keeps a pool, locks one, and locks the organisation's row, each in a unit; the platform's database role deletes `acme`'s due times by hand, in a transaction bound to `acme`, and changes the work orders of its attempts, their runners, what a report of one says that it does and that it spent and the cards of its effects, reads who paused `acme` and changes the line of its pause, each in one, and the callers' changes the slots of `acme`'s pools and deletes them, makes, lapses, signs and deletes an attempt, changes its work order, reads the due times of the cards, reads the effects, and, of the fleet's row, reads the whole, reads the lease's number, locks it as it reads when the lease runs out, and changes that time, the failed beats and since when the oldest card and the oldest effect are due, each in one; then the callers' database role and the platform's each delete the history's rows.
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
        cell.renew(lease(1), 0).await.err(),
        cell.give_back(lease(1)).await.err(),
        cell.places().await.map(drop).err(),
        cell.organisations_due(None).await.map(drop).err(),
    ];
    let unit = bound(&callers, &acme).begin().await.unwrap();
    let attempts = PostgresAttempts::new(bound(&callers, &acme));
    let locked = attempts.lock_attempts(unit, card(1)).await;
    let locked = locked.map(|(_, kept)| kept);
    let main = by_token("main", 1);
    let served = empty.served();
    let pools = PostgresPools::new(bound(served, &acme));
    let begun = || empty.begin(at(0, 0));
    let pool_calls = [
        pools.keep_pool(begun().await, &main).await.err(),
        pools.lock_pool(begun().await, &main.id).await.err(),
        pools.lock_organisation(begun().await).await.err(),
    ];
    let code = |error: sqlx::Error| TestDatabase::code(&Postgres::of(&error));
    let mut refused = Vec::new();
    for (role, statement) in [
        (served, "DELETE FROM runs"),
        (served, "UPDATE attempts SET work_order = '{}'"),
        (served, "UPDATE attempts SET runner = 'one'"),
        (served, "UPDATE attempts SET doing = 'It reads.'"),
        (served, "UPDATE attempts SET spend = 0"),
        (served, "UPDATE effects SET card = id"),
        (served, "SELECT paused_by FROM organisation_flow"),
        (served, "UPDATE organisation_flow SET paused_line = 1"),
        (&callers, "UPDATE pools SET slots = '{}'"),
        (&callers, "DELETE FROM pools"),
        (&callers, "INSERT INTO attempts (org) VALUES ('acme')"),
        (&callers, "UPDATE attempts SET lapsed_at = now()"),
        (&callers, "UPDATE attempts SET signature = 'a-signature'"),
        (&callers, "UPDATE attempts SET work_order = '{}'"),
        (&callers, "DELETE FROM attempts"),
        (&callers, "SELECT due_at FROM runs"),
        (&callers, "SELECT FROM effects"),
        (&callers, "SELECT * FROM fleet"),
        (&callers, "SELECT engine FROM fleet"),
        (&callers, "SELECT until FROM fleet FOR UPDATE"),
        (&callers, "UPDATE fleet SET until = now()"),
        (&callers, "UPDATE fleet SET failed_beats = 0"),
        (&callers, "UPDATE fleet SET oldest_due_card = NULL"),
        (&callers, "UPDATE fleet SET oldest_due_effect = NULL"),
    ] {
        let mut writing = bound(role, &acme).begin().await.unwrap();
        let written = sqlx::query(statement).execute(writing.connection()).await;
        refused.push(written.err().map(code));
    }
    for role in [&callers, served] {
        let mut writing = role.begin().await.unwrap();
        let written = sqlx::query(AssertSqlSafe(format!("DELETE FROM {HISTORY}")))
            .execute(writing.connection())
            .await;
        refused.push(written.err().map(code));
    }
    empty.remove().await.unwrap();

    let corrupt = Some(Failure::Corrupt("Postgres failed with `42501`.".to_owned()));
    assert_eq!([fenced, due], [&corrupt; 2].map(Clone::clone));
    assert_eq!(locked, Ok(vec![]));
    assert_eq!(cell_calls, [&corrupt; 5].map(Clone::clone));
    assert_eq!(pool_calls, [corrupt.clone(), corrupt.clone(), corrupt]);
    assert_eq!(refused, vec![Some("42501".to_owned()); 26]);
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

/// The migration that grants the callers' database role what a turn host's report keeps is refused, on a database that ran those before it, where its run is not told that role's name; and it keeps nothing, so that a later run told it grants.
///
/// Scenario: an empty database runs the flow's migrations before the fifteenth, told both names; then every migration, told only the platform's; then the versions that ran are read; then every migration is run, told both, after which the callers' database role changes the four things that a report keeps by hand, bound to `acme`, which has no attempt.
///
/// Expected behavior:
/// - the second run is refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds those before the fifteenth;
/// - the third runs, and the change is let through.
#[tokio::test]
async fn a_run_that_grants_the_callers_a_report_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(15).await.unwrap();
    let before = empty.versions().await.unwrap();
    let platforms = &TestDatabase::ROLES.told()[1..];
    let untold = pg::migrate(empty.database(), HISTORY, sqlx::migrate!(), platforms).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let acme = bound(&empty.callers(), &id("acme"));
    let mut unit = acme.begin().await.unwrap();
    let changed = sqlx::query(
        "UPDATE attempts SET doing = 'It reads.', doing_at = now(), spend = 0, started_at = now()",
    )
    .execute(unit.connection())
    .await
    .map(|changed| changed.rows_affected())
    .map_err(|error| TestDatabase::code(&Postgres::of(&error)));
    drop(unit);
    empty.remove().await.unwrap();

    assert_eq!(untold, Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations grant the callers' database role what a turn host's report keeps, and were not told its name: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    })));
    assert_eq!(versions, before);
    assert_eq!(changed, Ok(0));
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
