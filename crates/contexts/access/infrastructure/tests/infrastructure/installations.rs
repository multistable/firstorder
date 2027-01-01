// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of a consent and of the installation (of an app) that it binds of its port's suite, each on an empty database of access's shape: as the platform's database role, which binds, and as the callers', which keeps a consent; and the clause that keeps organisations apart a second time as the migrations' database role, which no row rule binds. Then what only Postgres shows of the two tables: that the role that writes a code reads none, what a row may not say, what is kept of an installation, that a database role that the row rule binds reaches them in their organisation's transactions alone, and a row that does not read.

use access_ports::suite::{self, Stores, actor, at, bound_by, consent, members};
use access_ports::{ConsentCode, Failure, Installations, Route};
use firstorder_access_infrastructure::testing::{DatabaseRole, Empty};
use pg::{Failure as Postgres, TestDatabase};

use crate::apart::id;

/// An organisation keeps a consent of an id once, and for a member of its own alone.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the callers' database role, which keeps a consent.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_consent_is_kept_once_and_for_a_member_alone() {
    let empty = Empty::create_as(DatabaseRole::Callers).await.unwrap();
    suite::a_consent_is_kept_once_and_for_a_member_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A consent waits with its code until it has an outcome, and its code goes as the outcome is kept, once.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_code_goes_with_the_outcome() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_code_goes_with_the_outcome(&empty).await;
    empty.remove().await.unwrap();
}

/// A route that stands is an answer, which says whether it is the organisation's own and never whose it is.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_route_that_stands_is_ours_or_anothers_and_never_whose() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_route_that_stands_is_ours_or_anothers_and_never_whose(&empty).await;
    empty.remove().await.unwrap();
}

/// The installation of an organisation that was removed is refused as it was while that one stood.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_removed_organisations_installation_is_refused_alike() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_removed_organisations_installation_is_refused_alike(&empty).await;
    empty.remove().await.unwrap();
}

/// A binding whose unit is dropped leaves no route, no row of the installation's own, and its consent as it waited.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_binding_whose_unit_is_dropped_leaves_nothing() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_binding_whose_unit_is_dropped_leaves_nothing(&empty).await;
    empty.remove().await.unwrap();
}

/// A consent that has ended binds nothing, and no route is kept by it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_consent_that_has_ended_binds_nothing() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_consent_that_has_ended_binds_nothing(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two organisations that bind one installation at once, one has it, and the other waits and finds it another's.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_organisations_that_bind_one_installation_at_once_one_has_it() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::of_two_organisations_that_bind_one_installation_at_once_one_has_it(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units that lock one consent at once, the second waits, and finds the outcome that the first kept.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_units_that_lock_one_consent_at_once_the_second_finds_its_outcome() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::of_two_units_that_lock_one_consent_at_once_the_second_finds_its_outcome(&empty).await;
    empty.remove().await.unwrap();
}

/// A consent is read again by the unit that locked it, and bound by or ended under its own lock alone.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_consent_is_bound_or_ended_under_its_own_lock_alone() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_consent_is_bound_or_ended_under_its_own_lock_alone(&empty).await;
    empty.remove().await.unwrap();
}

/// A consent of one organisation is not found under another, as a database role that the row rule binds reads it.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the platform's database role, which binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_consent_is_not_found_under_another_organisation() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    suite::a_consent_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A consent of one organisation is not found under another, by the store's own statements, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on an empty database of access's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_consent_is_not_found_under_another_organisation_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_consent_is_not_found_under_another_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// Runs `statement` as `role`, in a transaction bound to `acme`, which is dropped, and returns the code of the failure, where it fails.
async fn met(empty: &Empty, role: DatabaseRole, statement: &'static str) -> Option<String> {
    let bound = firstorder_access_infrastructure::bound(empty.as_role(role), &id("acme"));
    let mut asking = bound.begin().await.unwrap();
    let met = sqlx::query(statement).execute(asking.connection()).await;
    met.err()
        .map(|error| TestDatabase::code(&Postgres::of(&error)))
}

/// The database role as which the front runs writes a consent's code, and reads neither it nor anything else of a consent, nor binds an installation; the one as which the engine runs reads the code, and keeps no consent, changes nothing of one but its outcome and its code, and moves or takes away no route.
///
/// Scenario: a database keeps `acme` with a member, for whom the callers' database role keeps the consent 1 through the store; the store, run as that role, is asked for the consent, and, run as the platform's, to keep the consent 2; then each role runs by hand, in a transaction of `acme`, each statement that it is to be refused, and the platform's last reads the code.
///
/// Expected behavior:
/// - each of the store's two calls is `Corrupt`, with the code of a right not held, `42501`;
/// - each statement is refused with that code;
/// - the platform's database role reads the code that was kept.
#[tokio::test]
async fn the_front_keeps_a_code_and_reads_none() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    empty
        .consent_in(&id("acme"), &consent(1, 42), at(0, 0))
        .await;

    let callers = || {
        let database = empty.as_role(DatabaseRole::Callers);
        firstorder_access_infrastructure::bound(database, &id("acme"))
    };
    let unit = callers().begin().await.unwrap();
    let read = firstorder_access_infrastructure::PostgresStore::new(callers())
        .lock_consent(unit, consent(1, 42).id)
        .await
        .err();
    let unit = empty.begin(at(0, 0)).await;
    let kept = empty
        .store()
        .keep_consent(unit, &consent(2, 42))
        .await
        .err();
    let mut fronts = Vec::new();
    for statement in [
        "SELECT code FROM consents",
        "SELECT id FROM consents",
        "SELECT outcome FROM consents",
        "UPDATE consents SET code = 'another'",
        "DELETE FROM consents",
        "INSERT INTO consents (org, id, member, app, installation, kept, outcome, ended)
        VALUES ('acme', '00000000-0000-0000-0000-000000000003',
            '00000000-0000-0000-0000-000000000001', 'github', '42', now(), 'bound', now())",
        "INSERT INTO installations (org, app, installation, account, selection, member, bound)
        VALUES ('acme', 'github', '42', 'octo-org', 'all',
            '00000000-0000-0000-0000-000000000001', now())",
        "INSERT INTO routes (app, installation, organisation) VALUES ('github', '42', 'acme')",
    ] {
        fronts.push(met(&empty, DatabaseRole::Callers, statement).await);
    }
    let mut engines = Vec::new();
    for statement in [
        "UPDATE consents SET member = '00000000-0000-0000-0000-000000000002'",
        "UPDATE consents SET installation = '43'",
        "DELETE FROM consents",
        "SELECT FROM installations",
        "UPDATE routes SET organisation = 'acme'",
        "DELETE FROM routes",
    ] {
        engines.push(met(&empty, DatabaseRole::Platform, statement).await);
    }
    let mut reading = empty.bound(&id("acme")).begin().await.unwrap();
    let codes: Vec<String> = sqlx::query_scalar("SELECT code FROM consents")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    let code = Some("42501".to_owned());
    assert_eq!(fronts, vec![code.clone(); 8]);
    assert_eq!(engines, vec![code; 6]);
    let refused = Some(Failure::Corrupt("Postgres failed with `42501`.".to_owned()));
    assert_eq!([read, kept], [refused.clone(), refused]);
    assert_eq!(codes, ["code-1"]);
}

/// A consent's row holds a code or an outcome and when, and never both or neither, and no empty code and no word that is no outcome's; and an installation's names its account, and selects all or those chosen.
///
/// Scenario: a database keeps `acme` with a member; a consent's row is inserted by hand for each way of holding a code, an outcome and when, then one with an empty code, and one with an outcome of no such word; then an installation's with no name of its account, one of no such selection, and one of each that there is; each in a transaction of its own that is dropped.
///
/// Expected behavior:
/// - the row with a code alone, and the one with an outcome and when, are taken, and so are the last two;
/// - each other is refused by the check that is named for what is wrong.
#[tokio::test]
async fn a_consents_row_waits_with_a_code_or_has_ended_and_never_both() {
    let empty = Empty::create().await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    let mut consents = Vec::new();
    for (code, outcome, ends) in [
        (Some("code-1"), None, false),
        (None, Some("bound"), true),
        (None, None, false),
        (Some("code-1"), Some("bound"), true),
        (Some("code-1"), None, true),
        (None, Some("bound"), false),
        (Some(""), None, false),
        (None, Some("mine"), true),
    ] {
        let inserting = sqlx::query(
            "INSERT INTO consents (org, id, member, app, installation, kept, code, outcome, ended)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001',
                '00000000-0000-0000-0000-000000000001', 'github', '42', now(), $1, $2,
                CASE WHEN $3 THEN now() END)",
        );
        let mut writing = empty.database().begin().await.unwrap();
        let inserted = inserting
            .bind(code)
            .bind(outcome)
            .bind(ends)
            .execute(writing.connection())
            .await;
        consents.push(check(inserted.err()));
    }
    let mut installations = Vec::new();
    for (account, selection) in [
        ("", "all"),
        ("octo-org", "some"),
        ("octo-org", "all"),
        ("octo-org", "chosen"),
    ] {
        let inserting = sqlx::query(
            "INSERT INTO installations (org, app, installation, account, selection, member, bound)
            VALUES ('acme', 'github', '42', $1, $2,
                '00000000-0000-0000-0000-000000000001', now())",
        );
        let mut writing = empty.database().begin().await.unwrap();
        let inserted = inserting
            .bind(account)
            .bind(selection)
            .execute(writing.connection())
            .await;
        installations.push(check(inserted.err()));
    }
    empty.remove().await.unwrap();

    let refused = |check: &str| Some(check.to_owned());
    let whole = refused("consents_a_code_until_an_outcome");
    assert_eq!(
        consents,
        [
            None,
            None,
            whole.clone(),
            whole.clone(),
            whole.clone(),
            whole,
            refused("consents_code_check"),
            refused("consents_outcome_check"),
        ]
    );
    assert_eq!(
        installations,
        [
            refused("installations_account_check"),
            refused("installations_selection_check"),
            None,
            None,
        ]
    );
}

/// Returns the constraint by which `error` refused a row, where there is one.
fn check(error: Option<sqlx::Error>) -> Option<String> {
    let error = error?.into_database_error().unwrap();
    Some(error.constraint().unwrap_or_default().to_owned())
}

/// What is kept of an installation is what the service said as it was bound, and who bound it and when, once; and of a consent that has ended, its outcome, and no form of its code.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; `acme` binds the installation 42, and then again by a second consent, and `beta` is asked to bind it, each at 1 s; every row of the installations, and of the consents, is read by hand.
///
/// Expected behavior:
/// - there is one installation: `acme`'s, on `octo-org`, of repositories that were chosen, bound by the actor 1 at 1 s;
/// - `acme`'s consents ended as bound, and `beta`'s as elsewhere, and no row holds a code.
#[tokio::test]
async fn an_installation_is_kept_once_as_the_service_says_it_is() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    for organisation in ["acme", "beta"].map(id) {
        members(&empty, &organisation, &[actor(1)]).await;
    }
    let met = [
        bound_by(&empty, &id("acme"), 1, 42).await,
        bound_by(&empty, &id("acme"), 2, 42).await,
        bound_by(&empty, &id("beta"), 1, 42).await,
    ];
    let mut reading = empty.database().begin().await.unwrap();
    let installations: Vec<String> = sqlx::query_scalar(
        "SELECT concat_ws(' ', org, app, installation, account, selection, member,
            extract(epoch FROM bound)::bigint) FROM installations",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    let consents: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT org::text, outcome, row_to_json(consents)::text FROM consents ORDER BY org, id",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap();
    drop(reading);
    empty.remove().await.unwrap();

    assert_eq!(met, [Ok(Route::New), Ok(Route::Ours), Ok(Route::Anothers)]);
    assert_eq!(
        installations,
        ["acme github 42 octo-org chosen 00000000-0000-0000-0000-000000000001 1797760801"]
    );
    let ended: Vec<_> = consents
        .iter()
        .map(|(org, outcome, row)| (org.as_str(), outcome.as_deref(), row.contains("code-")))
        .collect();
    assert_eq!(
        ended,
        [
            ("acme", Some("bound"), false),
            ("acme", Some("bound"), false),
            ("beta", Some("elsewhere"), false),
        ]
    );
}

/// The rows of a consent and of an installation are read, written and changed, by the database roles that the row rule binds, in their organisation's transactions alone: a transaction bound to another organisation, or to none, reaches none of them.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and a consent of each is kept; the platform's database role reads every consent by hand, in a transaction bound to `acme`, in one bound to `beta` and in one bound to none, and there ends each of `beta`'s; then, in one bound to `acme`, the callers' keeps a consent of `beta`, and the platform's an installation of `beta`.
///
/// Expected behavior:
/// - bound to an organisation, it reads that one's consent alone; bound to none, none;
/// - it ends one bound to `beta`, and none otherwise;
/// - each keeping is refused by the row rule, with the code of a right not held, `42501`.
#[tokio::test]
async fn a_consents_row_is_reached_in_its_organisations_transactions_alone() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    for organisation in ["acme", "beta"].map(id) {
        members(&empty, &organisation, &[actor(1)]).await;
        empty
            .consent_in(&organisation, &consent(1, 42), at(0, 0))
            .await;
    }
    let mut reached = Vec::new();
    for bound in [Some("acme"), Some("beta"), None] {
        let mut asking = match bound {
            Some(key) => empty.bound(&id(key)).begin().await.unwrap(),
            None => empty.served().begin().await.unwrap(),
        };
        let read: Vec<String> = sqlx::query_scalar("SELECT org::text FROM consents")
            .fetch_all(asking.connection())
            .await
            .unwrap();
        let ended = sqlx::query(
            "UPDATE consents SET code = NULL, outcome = 'lost', ended = now() WHERE org = 'beta'",
        )
        .execute(asking.connection())
        .await
        .unwrap();
        reached.push((read, ended.rows_affected()));
    }
    let kept = [
        met(
            &empty,
            DatabaseRole::Callers,
            "INSERT INTO consents (org, id, member, app, installation, code, kept)
            VALUES ('beta', '00000000-0000-0000-0000-000000000002',
                '00000000-0000-0000-0000-000000000001', 'github', '42', 'code-2', now())",
        )
        .await,
        met(
            &empty,
            DatabaseRole::Platform,
            "INSERT INTO installations (org, app, installation, account, selection, member, bound)
            VALUES ('beta', 'github', '42', 'octo-org', 'all',
                '00000000-0000-0000-0000-000000000001', now())",
        )
        .await,
    ];
    empty.remove().await.unwrap();

    assert_eq!(
        reached,
        [
            (vec!["acme".to_owned()], 0),
            (vec!["beta".to_owned()], 1),
            (vec![], 0),
        ]
    );
    let refused = Some("42501".to_owned());
    assert_eq!(kept, [refused.clone(), refused]);
}

/// A consent whose row does not read, as only a hand writes one, is `Corrupt`, with a sentence that holds nothing of the row.
///
/// Scenario: a consent is kept in `acme`, and its app is written over by hand with the word of no app of the program's; it is then locked.
///
/// Expected behavior:
/// - the locking is `Corrupt`, by a sentence that names the consent by its id, and says that it does not read.
#[tokio::test]
async fn a_consents_row_that_does_not_read_is_corrupt() {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    members(&empty, &id("acme"), &[actor(1)]).await;
    empty
        .consent_in(&id("acme"), &consent(1, 42), at(0, 0))
        .await;
    let mut writing = empty.database().begin().await.unwrap();
    sqlx::query("UPDATE consents SET app = 'no app of ours'")
        .execute(writing.connection())
        .await
        .unwrap();
    writing.finish().await.unwrap();

    let unit = empty.begin(at(1, 0)).await;
    let read = empty.store().lock_consent(unit, consent(1, 42).id).await;
    let read = read.map(|(_, found)| found).err();
    empty.remove().await.unwrap();

    assert_eq!(
        read,
        Some(Failure::Corrupt(
            "What is kept of the consent 00000000-0000-0000-0000-000000000001 reads as neither one that waits nor one that has ended.".to_owned()
        ))
    );
}

/// No `Debug` writes a consent's code, neither of the code nor of what holds it, and an empty text is no code.
///
/// Scenario: the consent 1, whose code is `code-1`, is written by its `Debug`, and so is its code; and an empty text is read as a code.
///
/// Expected behavior:
/// - the code is written as its type alone, and the consent with that in the code's place;
/// - the empty text is none.
#[test]
fn a_consents_code_is_written_by_no_debug() {
    let consent = consent(1, 42);

    let whole = format!("{consent:?}");

    assert_eq!(format!("{:?}", consent.code), "ConsentCode(…)");
    assert!(whole.contains("code: ConsentCode(…)"), "{whole}");
    assert!(!whole.contains("code-1"), "{whole}");
    assert_eq!(ConsentCode::read(""), None);
}
