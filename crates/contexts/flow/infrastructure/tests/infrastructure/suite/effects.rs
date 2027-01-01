// SPDX-License-Identifier: Apache-2.0
//! The effects' side on Postgres, held to each of its clauses, on a fresh database of the flow's shape; and what only Postgres shows of it: the order of rows whose ids a test writes, a row that a newer program kept, or that does not read, a run of the migrations that makes its table untold, and one that lets a consent owe an effect in it.

use std::num::NonZeroU16;

use firstorder_flow_infrastructure::{HISTORY, migrate};
use flow_domain::{EffectId, EffectKey, KeptEffect};
use flow_ports::suite::{self, ORGANISATION, Stores, at, card};
use flow_ports::{Cell, Effects, Failure};
use pg::{Failure as Postgres, TestDatabase, Unmigrated};
use sqlx::migrate::Migrator;

use crate::empty::{DatabaseRole, Empty};

/// An effect is kept as its tries leave it, to the microsecond, until it is removed.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn an_effect_is_kept_as_its_tries_leave_it_until_it_is_removed() {
    let empty = Empty::create().await.unwrap();
    suite::an_effect_is_kept_as_its_tries_leave_it_until_it_is_removed(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two units on one effect, the second waits for the first, and reads what it kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_unit_waits_for_an_effect_and_reads_what_the_first_kept() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_unit_waits_for_an_effect_and_reads_what_the_first_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// Effects whose next try may begin at one time are read by ascending id, whether it is their due time or the end of a try that says so, and whatever the order in which they were owed.
///
/// Scenario: in a transaction of the suite's organisation, four effects are owed by hand, of the ids 3, 1, 4 and 2, in that order, by the cards 1 to 4: the next try of each may begin at 0 s, that of the ids 1 and 2 since they are due then, and that of 3 and 4 since a try of each ends then, though they were due a minute before. Those due by 0 s are read, with a limit of ten and with one of two.
///
/// Expected behavior:
/// - the four are read in the order 1, 2, 3, 4, and the first two of them where two are asked for.
#[tokio::test]
async fn the_effects_due_at_one_time_are_read_by_ascending_id() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept_in(
            ORGANISATION,
            "INSERT INTO effects (org, id, card, kind, due_at, try_ends_at) VALUES
            ('acme', '00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 1, timestamptz '2026-12-20 09:59:00+00', timestamptz '2026-12-20 10:00:00+00'),
            ('acme', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', 1, timestamptz '2026-12-20 10:00:00+00', NULL),
            ('acme', '00000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000003', 1, timestamptz '2026-12-20 09:59:00+00', timestamptz '2026-12-20 10:00:00+00'),
            ('acme', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000004', 1, timestamptz '2026-12-20 10:00:00+00', NULL)",
        )
        .await
        .unwrap();
    let effects = empty.effects_of(&ORGANISATION.parse().unwrap());
    let mut read = Vec::new();
    for limit in [10, 2] {
        let limit = NonZeroU16::new(limit).unwrap();
        let due = effects.due_effects(at(0, 0), None, limit).await.unwrap();
        read.push(due.iter().map(|kept| kept.id.number()).collect::<Vec<_>>());
    }
    empty.remove().await.unwrap();

    assert_eq!(read, [vec![1, 2, 3, 4], vec![1, 2]]);
}

/// The effects due by a time are those whose next try may begin by then, the earliest first, as many as the limit allows.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_effects_due_by_a_time_are_read_as_their_next_try_may_begin() {
    let empty = Empty::create().await.unwrap();
    suite::the_effects_due_by_a_time_are_read_as_their_next_try_may_begin(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side finds an organisation that owes an effect alone, beside those that hold a card due, each once.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role, which the row rule binds; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn the_cells_side_finds_an_organisation_that_owes_an_effect_alone() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::the_cells_side_finds_an_organisation_that_owes_an_effect_alone(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// One card's id owes an effect in each of two organisations apart, by the row rule, and by the store's own filters where none binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn one_card_owes_an_effect_in_each_of_two_organisations_apart() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::one_card_owes_an_effect_in_each_of_two_organisations_apart(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of the effects' side, whichever database role runs it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn a_unit_that_is_not_the_effects_organisations_is_misused() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_unit_that_is_not_the_effects_organisations_is_misused(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// A call of the effects' side out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_of_the_effects_out_of_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_call_of_the_effects_out_of_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// The binding that a consent owes is kept apart from the reading that a card of the same id owes.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_consents_effect_is_kept_apart_from_a_cards_of_the_same_id() {
    let empty = Empty::create().await.unwrap();
    suite::a_consents_effect_is_kept_apart_from_a_cards_of_the_same_id(&empty).await;
    empty.remove().await.unwrap();
}

/// The binding that a consent owes is read as due while the forge rests, by the organisation's side and by the cell's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role, which the row rule binds; and again on another, as the migrations' database role, which no row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists, on both.
#[tokio::test]
async fn a_consents_effect_is_due_while_the_forge_rests() {
    for role in [DatabaseRole::Platform, DatabaseRole::Migrations] {
        let empty = Empty::create_as(role).await.unwrap();
        suite::a_consents_effect_is_due_while_the_forge_rests(&empty).await;
        empty.remove().await.unwrap();
    }
}

/// An effect whose row says that it is owed by what owes none of its kind is `Corrupt`, and so nothing is done by it: a binding that a card would owe, and a reading that a consent would.
///
/// Scenario: in a transaction of the suite's organisation, the card 1 owes by hand an effect of the kind 2, in the row 1, due at 0 s, and those due are read at 1 s; then that row is removed, and the consent 1 owes one of the kind 1, in the row 2, which is read by its id.
///
/// Expected behavior:
/// - each read is `Corrupt`, and says the number of the kind.
#[tokio::test]
async fn an_effect_that_is_owed_by_what_owes_none_of_its_kind_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    let effects = empty.effects_of(&ORGANISATION.parse().unwrap());
    empty
        .kept_in(
            ORGANISATION,
            "INSERT INTO effects (org, id, card, kind, due_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 2, timestamptz '2026-12-20 10:00:00+00')",
        )
        .await
        .unwrap();
    let binding = effects.due_effects(at(1, 0), None, NonZeroU16::MIN).await;
    empty
        .kept_in(
            ORGANISATION,
            "DELETE FROM effects;
            INSERT INTO effects (org, id, consent, kind, due_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 1, timestamptz '2026-12-20 10:00:00+00')",
        )
        .await
        .unwrap();
    let unit = empty.begin(at(1, 0)).await;
    let reading = effects.effect(unit, EffectId::numbered(2)).await;
    empty.remove().await.unwrap();

    let corrupt = |kind| {
        Failure::Corrupt(format!(
            "An effect of the kind {kind} is kept as owed by what owes none of that kind."
        ))
    };
    assert_eq!(binding, Err(corrupt(2)));
    assert_eq!(reading.map(|(_, kept)| kept), Err(corrupt(1)));
}

/// The migration that lets a consent owe an effect leaves each that a card owes as it was, on a database that the release before it wrote; and from then on a row names one of the two that owe, and never neither nor both.
///
/// Scenario: an empty database runs the flow's migrations before the twenty-first, and the card 1 of `acme` owes by hand a reading, in the row 1, due at 0 s, with one try. Every migration is then run, and the effects due at 1 s are read; and a row that names no one, and one that names the card 2 and the consent 2, are each kept by hand.
///
/// Expected behavior:
/// - the card's reading is due, with its id, its try and its due time;
/// - each of the two rows is refused, with the code of a check that does not hold, `23514`.
#[tokio::test]
async fn a_cards_effect_stands_as_it_was_once_a_consent_may_owe_one() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(21).await.unwrap();
    empty
        .kept_in(
            ORGANISATION,
            "INSERT INTO effects (org, id, card, kind, tries, due_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 1, 1, timestamptz '2026-12-20 10:00:00+00')",
        )
        .await
        .unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let effects = empty.effects_of(&ORGANISATION.parse().unwrap());
    let due = effects.due_effects(at(1, 0), None, NonZeroU16::MIN).await;
    let mut refused = Vec::new();
    for keeping in [
        "INSERT INTO effects (org, kind, due_at) VALUES ('acme', 1, now())",
        "INSERT INTO effects (org, card, consent, kind, due_at)
        VALUES ('acme', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000002', 1, now())",
    ] {
        let kept = empty.kept_in(ORGANISATION, keeping).await;
        refused.push(kept.map_err(|failure| TestDatabase::code(&failure)));
    }
    empty.remove().await.unwrap();

    let reading = KeptEffect {
        id: EffectId::numbered(1),
        key: EffectKey::ReadPulls(card(1)),
        tries: 1,
        due: at(0, 0),
        ends: None,
        failing_since: None,
    };
    assert_eq!(due, Ok(vec![reading]));
    let not_one = Err("23514".to_owned());
    assert_eq!(refused, [not_one.clone(), not_one]);
}

/// An effect of a kind that a newer program gave is left alone, and one whose row does not read is `Corrupt`.
///
/// Scenario: in a transaction of the suite's organisation, the card 1 owes by hand an effect of the kind 9, in the row 9, due at 0 s. At 1 s the effect of the row 9 and those due are read, and which organisations hold what is due. Then the card 1 owes by hand, in the row 1, a read of its pulls whose tries are −1, and the card's is locked and those due are read.
///
/// Expected behavior:
/// - of the newer kind, each read finds none;
/// - of the other, each read is `Corrupt`, saying that −1 counts no tries.
#[tokio::test]
async fn an_effect_of_a_newer_kind_is_left_alone_and_one_that_does_not_read_is_corrupt() {
    let empty = Empty::create().await.unwrap();
    let effects = empty.effects_of(&ORGANISATION.parse().unwrap());
    empty
        .kept_in(
            ORGANISATION,
            "INSERT INTO effects (org, id, card, kind, due_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000009', '00000000-0000-0000-0000-000000000001', 9, timestamptz '2026-12-20 10:00:00+00')",
        )
        .await
        .unwrap();
    let unit = empty.begin(at(1, 0)).await;
    let (_, newer) = effects.effect(unit, EffectId::numbered(9)).await.unwrap();
    let due = effects.due_effects(at(1, 0), None, NonZeroU16::MIN).await;
    let organisations = empty.cell(at(1, 0)).organisations_due(None).await;
    empty
        .kept_in(
            ORGANISATION,
            "INSERT INTO effects (org, id, card, kind, tries, due_at)
            VALUES ('acme', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 1, -1, timestamptz '2026-12-20 10:00:00+00')",
        )
        .await
        .unwrap();
    let unit = empty.begin(at(1, 0)).await;
    let locked = effects.lock_effect(unit, EffectKey::ReadPulls(card(1)));
    let locked = locked.await.map(|(_, kept)| kept);
    let unread = effects.due_effects(at(1, 0), None, NonZeroU16::MIN).await;
    empty.remove().await.unwrap();

    assert_eq!(newer, None);
    assert_eq!((due, organisations), (Ok(vec![]), Ok(vec![])));
    let corrupt =
        Failure::Corrupt("An effect's tries are kept as -1, which counts none.".to_owned());
    assert_eq!((locked, unread), (Err(corrupt.clone()), Err(corrupt)));
}

/// The migration that makes the effects' table is refused, as the one that first granted is, on a database that ran those before it, where its run is not told both of the flow's database roles' names; and it keeps nothing, so that a later run told them makes the table.
///
/// Scenario: an empty database runs the flow's migrations before the eleventh, told both names; then every migration, told only the callers' name, and told only the platform's; then every migration, told both, after which the store of `acme`'s effects, as the platform's database role, reads those due.
///
/// Expected behavior:
/// - the second run and the third are refused, with the code of a raised exception, `P0001`, and the sentence that says what to tell it, and the history holds the first ten;
/// - the fourth runs, and the platform's database role finds no effect.
#[tokio::test]
async fn a_run_that_makes_the_effects_table_untold_is_refused_and_keeps_nothing() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();
    empty.migrated_below(11).await.unwrap();
    let told = TestDatabase::ROLES.told();
    let every: fn() -> Migrator = || sqlx::migrate!();
    let callers_alone = pg::migrate(empty.database(), HISTORY, every(), &told[..1]).await;
    let platform_alone = pg::migrate(empty.database(), HISTORY, every(), &told[1..]).await;
    let versions = empty.versions().await.unwrap();
    migrate(empty.database(), TestDatabase::ROLES)
        .await
        .unwrap();
    let effects = empty.effects_of(&ORGANISATION.parse().unwrap());
    let due = effects.due_effects(at(0, 0), None, NonZeroU16::MIN).await;
    empty.remove().await.unwrap();

    let refused = Err(Unmigrated::Failed(Postgres::Reported {
        code: Some("P0001".to_owned()),
        words: "The flow's migrations put a row rule on the table of the effects for the callers' database role and for the platform's, and grant to the platform's, and were not told both names: tell the run each, as the settings `firstorder.callers` and `firstorder.platform`, which the flow's `migrate` sets from its `DatabaseRoles`.".to_owned(),
    }));
    assert_eq!([callers_alone, platform_alone], [refused.clone(), refused]);
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(due, Ok(vec![]));
}
