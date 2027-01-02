// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres, held to each clause of its port's suite, each on a fresh database of the flow's shape; those of the effects stand in `effects`, that of the cards that wait for a pool in `pool`, those of a pool's queue (of offers) in `queue`, and those of the cards that an organisation's pause concerns in `pause`.

mod effects;
mod pause;
mod pool;
mod queue;

use flow_ports::suite;

use crate::empty::{DatabaseRole, Empty};

/// A lease is claimed only once the last has run out, numbered past every number given before, until 45 seconds after the claim's time; it is renewed in the same way only by its engine, and only before it runs out.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lease_is_claimed_only_once_the_last_has_run_out_and_renewed_only_before() {
    let empty = Empty::create().await.unwrap();
    suite::a_lease_is_claimed_only_once_the_last_has_run_out_and_renewed_only_before(&empty).await;
    empty.remove().await.unwrap();
}

/// A lease is claimed only once the last has run out, and renewed only by its engine and before it runs out, by the cell's side as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lease_is_claimed_only_once_the_last_has_run_out_and_renewed_only_before_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_lease_is_claimed_only_once_the_last_has_run_out_and_renewed_only_before(&empty).await;
    empty.remove().await.unwrap();
}

/// A lease given back runs out at the time of the unit that gives it back, so that another engine claims one at once, under a greater number.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lease_given_back_is_claimed_at_once_under_a_greater_number() {
    let empty = Empty::create().await.unwrap();
    suite::a_lease_given_back_is_claimed_at_once_under_a_greater_number(&empty).await;
    empty.remove().await.unwrap();
}

/// A lease given back runs out at the time of the unit that gives it back, so that another engine claims one at once, under a greater number, by the cell's side as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_lease_given_back_is_claimed_at_once_under_a_greater_number_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_lease_given_back_is_claimed_at_once_under_a_greater_number(&empty).await;
    empty.remove().await.unwrap();
}

/// Giving back a lease changes nothing where another engine claimed one since, or where it ran out.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn giving_back_a_lease_that_another_claimed_since_or_that_ran_out_changes_nothing() {
    let empty = Empty::create().await.unwrap();
    suite::giving_back_a_lease_that_another_claimed_since_or_that_ran_out_changes_nothing(&empty)
        .await;
    empty.remove().await.unwrap();
}

/// Giving back a lease changes nothing where another engine claimed one since, or where it ran out, by the cell's side as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn giving_back_a_lease_that_another_claimed_since_or_that_ran_out_changes_nothing_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::giving_back_a_lease_that_another_claimed_since_or_that_ran_out_changes_nothing(&empty)
        .await;
    empty.remove().await.unwrap();
}

/// A lease's number is never given twice: a claim that is not kept gives its number to no one, and supersedes no one.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_leases_number_is_never_given_twice() {
    let empty = Empty::create().await.unwrap();
    suite::a_leases_number_is_never_given_twice(&empty).await;
    empty.remove().await.unwrap();
}

/// A lease's number is never given twice, by the cell's side as the migrations' database role runs it, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_leases_number_is_never_given_twice_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_leases_number_is_never_given_twice(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two claims at once of a lease that ran out, the second waits for the first's lock, and then finds the lease claimed.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed() {
    let empty = Empty::create().await.unwrap();
    suite::of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed(&empty).await;
    empty.remove().await.unwrap();
}

/// Of two claims at once of a lease that ran out, the second waits for the first's lock, and then finds the lease claimed, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit is fenced for the lease that was claimed last and kept, whether or not it ran out since; a unit of an engine whose lease another claimed, or that has none, is `Superseded`, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_an_engine_whose_lease_another_claimed_keeps_nothing() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_of_an_engine_whose_lease_another_claimed_keeps_nothing(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit is fenced for the lease that the cell's side claimed last, and a unit of an engine whose lease another claimed keeps nothing, as the migrations' database role runs them, which no row rule binds.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_an_engine_whose_lease_another_claimed_keeps_nothing_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_of_an_engine_whose_lease_another_claimed_keeps_nothing(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side reads the engine's place in every organisation where it has followed a line, and each organisation that holds a card due by its call's time, once and by id, of what units kept alone; each organisation's own store reads its own alone.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the platform's database role, which the row rule binds.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_place_and_which_hold_cards_due() {
    let empty = Empty::create().await.unwrap();
    suite::the_cells_side_reads_every_organisations_place_and_which_hold_cards_due(&empty).await;
    empty.remove().await.unwrap();
}

/// The cell's side reads every organisation's place and which hold cards due, and each organisation's own store its own alone, by the store's own statements, as the migrations' database role runs them, which no row rule binds. The cell's reads go across organisations by design, so they return the same as the platform's database role reads; what this run holds is what they still must not return, and that no organisation's store returns another's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cells_side_reads_every_organisations_place_and_which_hold_cards_due_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_cells_side_reads_every_organisations_place_and_which_hold_cards_due(&empty).await;
    empty.remove().await.unwrap();
}

/// A card made due keeps its earliest due time, so that one due later is made due earlier, a due time kept replaces it whatever it was, and the engine's place moves on in the same unit; a unit dropped keeps neither.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_card_made_due_keeps_its_earliest_due_time_and_the_place_moves_with_it() {
    let empty = Empty::create().await.unwrap();
    suite::a_card_made_due_keeps_its_earliest_due_time_and_the_place_moves_with_it(&empty).await;
    empty.remove().await.unwrap();
}

/// A due time is kept to the microsecond, what is finer dropped, up to the greatest time that a time holds, and the cards due by a time are read by it to the microsecond.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_due_time_is_kept_to_the_microsecond_up_to_the_greatest_time() {
    let empty = Empty::create().await.unwrap();
    suite::a_due_time_is_kept_to_the_microsecond_up_to_the_greatest_time(&empty).await;
    empty.remove().await.unwrap();
}

/// A card keeps since when its step has failed, to the microsecond, beside when it is due: a card made due again keeps it, another organisation's card of the same id has none, and a unit dropped keeps nothing of it.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_card_keeps_since_when_it_failed_beside_when_it_is_due() {
    let empty = Empty::create().await.unwrap();
    suite::a_card_keeps_since_when_it_failed_beside_when_it_is_due(&empty).await;
    empty.remove().await.unwrap();
}

/// A card keeps since when its step has failed, and another organisation's card of the same id has none, by the store's own statements, as the migrations' database role reads them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_card_keeps_since_when_it_failed_beside_when_it_is_due_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_card_keeps_since_when_it_failed_beside_when_it_is_due(&empty).await;
    empty.remove().await.unwrap();
}

/// A due time kept for a card clears since when it has failed, whether the card is then due at a time or at none, and leaves every other card's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_due_time_kept_clears_since_when_the_card_failed() {
    let empty = Empty::create().await.unwrap();
    suite::a_due_time_kept_clears_since_when_the_card_failed(&empty).await;
    empty.remove().await.unwrap();
}

/// The cards due by a time are those whose due time is that time or earlier, the earliest first and, among those due at one time, by ascending id, as many as the limit allows; a card due at no time is among them only where it waited for the pool that its organisation has now.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_cards_due_by_a_time_are_read_earliest_first_within_the_limit() {
    let empty = Empty::create().await.unwrap();
    suite::the_cards_due_by_a_time_are_read_earliest_first_within_the_limit(&empty).await;
    empty.remove().await.unwrap();
}

/// A call out of the unit's order is `Misused`, and the order that the port states is not.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_call_out_of_the_units_order_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_call_out_of_the_units_order_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit fenced while another is fenced waits until the other ends, then reads what the other kept.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_second_fence_waits_for_the_first_and_reads_what_it_kept() {
    let empty = Empty::create().await.unwrap();
    suite::a_second_fence_waits_for_the_first_and_reads_what_it_kept(&empty).await;
    empty.remove().await.unwrap();
}

/// A place that stands at none holds no lock: another writer may make it while a unit holds it read, and the unit's move then goes only past where that writer left it, or is misused and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_place_at_none_holds_no_lock_and_a_later_move_goes_only_past_another_writers() {
    let empty = Empty::create().await.unwrap();
    suite::a_place_at_none_holds_no_lock_and_a_later_move_goes_only_past_another_writers(&empty)
        .await;
    empty.remove().await.unwrap();
}

/// One card's id is due in each of two organisations at its own time: each organisation's store keeps, reads and reads by a time its own due times alone, and a due time kept in one leaves the other's as it was.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_cards_id_is_due_in_each_of_two_organisations_at_its_own_time() {
    let empty = Empty::create().await.unwrap();
    suite::one_cards_id_is_due_in_each_of_two_organisations_at_its_own_time(&empty).await;
    empty.remove().await.unwrap();
}

/// One card's id is due in each of two organisations at its own time, by the store's own statements, as the migrations' database role reads them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn one_cards_id_is_due_in_each_of_two_organisations_at_its_own_time_as_the_migrations_database_role()
 {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::one_cards_id_is_due_in_each_of_two_organisations_at_its_own_time(&empty).await;
    empty.remove().await.unwrap();
}

/// The engine has a place of its own in each organisation's log: each stands at none until its own first move, and each moves only forward, whatever the other's.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_engine_has_a_place_of_its_own_in_each_organisation() {
    let empty = Empty::create().await.unwrap();
    suite::the_engine_has_a_place_of_its_own_in_each_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// The engine's place in an organisation that a unit makes is there before any line, and is none until its first move.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role, as which an organisation is made.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_place_made_before_any_line_is_none_until_its_first_move() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_place_made_before_any_line_is_none_until_its_first_move(&empty).await;
    empty.remove().await.unwrap();
}

/// The engine has a place of its own in each organisation's log, by the store's own statements, as the migrations' database role reads them, which no row rule binds, so that the store's own filters are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn the_engine_has_a_place_of_its_own_in_each_organisation_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::the_engine_has_a_place_of_its_own_in_each_organisation(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of a unit, and keeps nothing.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_or_of_none_is_misused() {
    let empty = Empty::create().await.unwrap();
    suite::a_unit_of_another_organisation_or_of_none_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit bound to another organisation than the store's, or to none, is misused by each call of a unit, and keeps nothing, by the store's own statements, as the migrations' database role reads them, which no row rule binds, so that the store's own refusals are what keeps the organisations apart.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape, with the store run as the migrations' database role.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_unit_of_another_organisation_or_of_none_is_misused_as_the_migrations_database_role() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    suite::a_unit_of_another_organisation_or_of_none_is_misused(&empty).await;
    empty.remove().await.unwrap();
}

/// A unit that waits for the fleet's lock past the time that the store gives a wait meets `Busy`.
///
/// Scenario: the suite's clause of that name, on a fresh database of the flow's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_wait_for_the_fleet_past_its_time_is_busy() {
    let empty = Empty::create().await.unwrap();
    suite::a_wait_for_the_fleet_past_its_time_is_busy(&empty).await;
    empty.remove().await.unwrap();
}
