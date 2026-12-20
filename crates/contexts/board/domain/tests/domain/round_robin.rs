// SPDX-License-Identifier: Apache-2.0
//! The round robin: which engineer a card is given, by its number, among the engineers present.

use std::num::NonZeroU32;

use firstorder_board_domain::{Engineer, Entering, Gate, Presence, engineer_for, pick, reassignee};
use wire::board::{ActorId, Assignment, Role};

use crate::fixtures::{ada, grace, id};

/// Returns the engineers `actors`, each present where `present` names them.
fn engineers(actors: &[ActorId], present: &[ActorId]) -> Vec<Engineer> {
    actors
        .iter()
        .map(|actor| Engineer {
            actor: *actor,
            presence: if present.contains(actor) {
                Presence::Present
            } else {
                Presence::Absent
            },
        })
        .collect()
}

/// Returns the number `n`.
fn number(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap()
}

/// The round robin picks by the card's number among the engineers present, and among all of them where none is.
///
/// Scenario: three engineers are listed; cards 1 to 4 are picked for while all are present, card 4 while only the first and the third are, card 4 while none is, and card 4 from an empty list.
///
/// Expected behavior:
/// - cards 1, 2, 3 and 4 go to the second, the third, the first and the second engineer;
/// - card 4 goes to the first of the two present;
/// - with none present, card 4 goes to the second of all three;
/// - an empty list gives no one.
#[test]
fn the_round_robin_picks_by_number_among_those_present() {
    let third = id(5);
    let all = [ada(), grace(), third];

    let picks: Vec<_> = (1..=4)
        .map(|n| pick(&engineers(&all, &all), number(n)))
        .collect();

    assert_eq!(
        picks,
        [Some(grace()), Some(third), Some(ada()), Some(grace())]
    );
    assert_eq!(
        pick(&engineers(&all, &[ada(), third]), number(4)),
        Some(ada())
    );
    assert_eq!(pick(&engineers(&all, &[]), number(4)), Some(grace()));
    assert_eq!(pick(&[], number(4)), None);
}

/// A card is given an engineer as it enters a role that waits on one, or as a card that waits for no yes is created or begun, and its mover where a person moves it straight from intake to waiting to start.
///
/// Scenario: two engineers, the first present; card 7 enters each role from intake, and is created, as a gated and as an ungated card; it is moved from intake to waiting to start by the absent engineer, by someone who is no engineer, and while it has an engineer.
///
/// Expected behavior:
/// - entering waiting for a yes, needs a person or awaiting sign-off gives the present engineer, by the round robin;
/// - an ungated card created or begun from intake is given the same, and a gated one nothing;
/// - the absent engineer who moves it is given it as its mover, and someone who is no engineer leaves it to the round robin;
/// - a card that has an engineer keeps it.
#[test]
fn a_card_is_given_an_engineer_as_it_enters_a_role_that_waits_on_one() {
    let roster = engineers(&[ada(), grace()], &[ada()]);
    let enter = |from, to, gate, mover| {
        let entering = Entering {
            from,
            to,
            gate,
            mover,
        };
        engineer_for(&entering, number(7), None, &roster)
    };
    let robin = Some((ada(), Assignment::RoundRobin));

    for to in [
        Role::WaitingForYes,
        Role::NeedsPerson,
        Role::AwaitingSignoff,
    ] {
        assert_eq!(
            enter(Some(Role::Intake), to, Gate::Gated, None),
            robin,
            "{to:?}"
        );
    }
    assert_eq!(enter(None, Role::Intake, Gate::Ungated, None), robin);
    assert_eq!(
        enter(Some(Role::Intake), Role::Working, Gate::Ungated, None),
        robin
    );
    assert_eq!(enter(None, Role::Intake, Gate::Gated, None), None);
    assert_eq!(
        enter(Some(Role::Intake), Role::Working, Gate::Gated, None),
        None
    );
    assert_eq!(
        enter(
            Some(Role::Intake),
            Role::WaitingToStart,
            Gate::Gated,
            Some(grace())
        ),
        Some((grace(), Assignment::Mover))
    );
    assert_eq!(
        enter(
            Some(Role::Intake),
            Role::WaitingToStart,
            Gate::Gated,
            Some(id(9))
        ),
        robin
    );
    assert_eq!(
        engineer_for(
            &Entering {
                from: Some(Role::Intake),
                to: Role::WaitingForYes,
                gate: Gate::Gated,
                mover: None,
            },
            number(7),
            Some(&grace()),
            &roster
        ),
        None
    );
}

/// A card reassigned from its engineer goes to another engineer who is present, and to no one where no other is.
///
/// Scenario: three engineers, all present; card 5 is reassigned from the first, and card 4, which has no engineer, is assigned; then only the first is present and card 4 is reassigned from them.
///
/// Expected behavior:
/// - card 5, from the first, goes to the third: the second of the two others;
/// - card 4, from no one, goes to the second of all three;
/// - with no one else present, it goes to no one.
#[test]
fn a_reassigned_card_goes_to_another_who_is_present() {
    let third = id(5);
    let all = [ada(), grace(), third];

    assert_eq!(
        reassignee(&engineers(&all, &all), number(5), Some(&ada())),
        Some(third)
    );
    assert_eq!(
        reassignee(&engineers(&all, &all), number(4), None),
        Some(grace())
    );
    assert_eq!(
        reassignee(&engineers(&all, &[ada()]), number(4), Some(&ada())),
        None
    );
}
