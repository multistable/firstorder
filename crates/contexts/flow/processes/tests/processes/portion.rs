// SPDX-License-Identifier: Apache-2.0
//! How a beat is divided among the organisations that have work: each one's portion of its lines, cards and effects, the order in which they take them, and what of one organisation's portion reaches the others'.

use std::num::NonZeroU16;

use firstorder_flow_processes::{Beat, NotWorked, Rotation, Tried, beat};
use flow_application::{Advanced, Failed, Failure, Following, Performed, Rest};
use wire::access::OrganisationId;
use wire::board::CardId;

use crate::stand_in::{
    BUSY, Call, StandIn, at, card, each, effect, lease, organisation, performed, settled,
};

/// Returns the id of the organisation numbered `n`, so that the ids of a greater number come later.
fn numbered(n: u32) -> OrganisationId {
    organisation(&format!("org-{n:02}"))
}

/// Returns the organisations numbered 1 to `many`, each with one card due, the card of its number.
fn each_with_a_card(many: u32) -> impl Iterator<Item = (OrganisationId, Vec<CardId>)> {
    (1..=many).map(|n| (numbered(n), vec![card(n)]))
}

/// Beats once for `engine`, with no lease and no rest before, and the organisations taking their portions in the order of `rotation`.
async fn once(engine: &StandIn, rotation: &mut Rotation) -> Result<Beat, Failure> {
    beat(engine, &mut None, &mut None, rotation).await
}

/// Each organisation that has work has an equal part of the beat's lines and of its cards, rounded down and at least one, and 50 organisations at most have one.
///
/// Scenario: for each number of organisations that have work, 0, 1, 2, 3, 7, 50 and 51, an engine beats once.
///
/// Expected behavior:
/// - none has no portion; one follows at most 500 lines and advances at most 50 cards; two, 250 and 25 each; three, 166 and 16; seven, 71 and 7; fifty, 10 and 1; of fifty-one, fifty have 10 and 1.
#[tokio::test]
async fn a_beat_is_divided_in_equal_parts_among_the_organisations_that_have_work() {
    let table = [
        (0, 0, 0, 0),
        (1, 1, 500, 50),
        (2, 2, 250, 25),
        (3, 3, 166, 16),
        (7, 7, 71, 7),
        (50, 50, 10, 1),
        (51, 50, 10, 1),
    ];

    for (working, taking, lines, cards) in table {
        let engine = StandIn::among(each_with_a_card(working));
        let beaten = once(&engine, &mut Rotation::default()).await;

        assert_eq!(each(beaten).len(), taking, "of {working}");
        let limits: Vec<Call> = engine
            .calls()
            .into_iter()
            .filter(|call| match call {
                Call::Follow(_, _) | Call::Due(_) => true,
                Call::Hold(_)
                | Call::Renew(_)
                | Call::Places
                | Call::Look(_)
                | Call::Working
                | Call::Take(_)
                | Call::Untaken(_)
                | Call::Advance(_, _)
                | Call::Keep(_, _)
                | Call::Owed(_)
                | Call::Perform(_, _)
                | Call::Untried(_)
                | Call::GiveBack(_) => false,
            })
            .collect();
        let most = |limit| NonZeroU16::new(limit).unwrap();
        let portion = || {
            [
                Call::Follow(lease(1).number, most(lines)),
                Call::Due(most(cards)),
            ]
        };
        let portions: Vec<Call> = (0..taking).flat_map(|_| portion()).collect();
        assert_eq!(limits, portions, "of {working}");
    }
}

/// One organisation with more work than a beat has cards does not starve another: each has its own part of the beat, and the first takes none of the second's.
///
/// Scenario: organisation 1 has 60 cards due, and organisation 2 has two; an engine beats once.
///
/// Expected behavior:
/// - 25 cards of organisation 1 are advanced, the first of them, and then both of organisation 2.
#[tokio::test]
async fn one_organisations_work_does_not_starve_anothers() {
    let engine = StandIn::among([
        (numbered(1), (1..=60).map(card).collect()),
        (numbered(2), vec![card(61), card(62)]),
    ]);

    let beaten = once(&engine, &mut Rotation::default()).await;

    let advanced: Vec<(OrganisationId, Vec<CardId>)> = each(beaten)
        .into_iter()
        .map(|(organisation, did)| {
            let cards = did.unwrap().advanced.into_iter();
            (organisation, cards.map(|(card, _)| card).collect())
        })
        .collect();
    assert_eq!(
        advanced,
        [
            (numbered(1), (1..=25).map(card).collect()),
            (numbered(2), vec![card(61), card(62)]),
        ]
    );
}

/// Where more organisations have work than a beat has cards, the rest come first in the next beat, and those that had the last beat's portions follow in their order.
///
/// Scenario: 51 organisations have work, each a card due; an engine beats twice.
///
/// Expected behavior:
/// - the first beat works in organisations 1 to 50, in order;
/// - the second works in organisation 51, then in 1 to 49.
#[tokio::test]
async fn the_organisations_past_a_beats_cards_come_first_in_the_next() {
    let engine = StandIn::among(each_with_a_card(51));
    let mut rotation = Rotation::default();

    let first = once(&engine, &mut rotation).await;
    let second = once(&engine, &mut rotation).await;

    let names = |beaten| -> Vec<_> { each(beaten).into_iter().map(|(name, _)| name).collect() };
    let one_to = |last| (1..=last).map(numbered);
    assert_eq!(names(first), one_to(50).collect::<Vec<_>>());
    let after: Vec<_> = [numbered(51)].into_iter().chain(one_to(49)).collect();
    assert_eq!(names(second), after);
}

/// An advance that finds the lease another's ends the beat for every organisation, and the organisation after the last that it worked in comes first in the next beat.
///
/// Scenario: organisations 1, 2 and 3 have work, each a card due, and every advance of organisation 2's finds the lease another's; an engine beats twice.
///
/// Expected behavior:
/// - the first beat works in organisations 1 and 2, and not in 3;
/// - the second works in organisation 3, then in 1 and 2.
#[tokio::test]
async fn after_a_beat_that_ends_early_the_organisation_after_comes_first() {
    let engine = StandIn::among(each_with_a_card(3)).superseded_at(card(2));
    let mut rotation = Rotation::default();

    let first = each(once(&engine, &mut rotation).await);
    let followed = engine.followed();
    let _ = once(&engine, &mut rotation).await;

    let answers: Vec<_> = first
        .into_iter()
        .flat_map(|(_, did)| did.unwrap().advanced)
        .collect();
    assert_eq!(
        answers,
        [
            (card(1), Ok(Advanced::Retired)),
            (card(2), Ok(Advanced::Superseded)),
        ]
    );
    assert_eq!(followed, [1, 2].map(numbered));
    assert_eq!(engine.followed(), [1, 2, 3, 1, 2].map(numbered));
}

/// A follow that finds the lease another's ends the beat for every organisation: the engine works in none after it.
///
/// Scenario: organisations 1, 2 and 3 have work, each a card due, and the follow in organisation 2 finds the lease another's; an engine beats once.
///
/// Expected behavior:
/// - organisation 1's card is advanced; organisation 2's follow is answered as superseded, and its card is not advanced;
/// - organisation 3 is not worked in.
#[tokio::test]
async fn a_follow_that_finds_the_lease_anothers_ends_the_beat_for_every_organisation() {
    let engine = StandIn::among(each_with_a_card(3)).superseded_in(numbered(2));

    let beaten = once(&engine, &mut Rotation::default()).await;

    let answers: Vec<_> = each(beaten)
        .into_iter()
        .map(|(organisation, did)| (organisation, did.unwrap()))
        .map(|(organisation, worked)| (organisation, worked.followed, worked.advanced))
        .collect();
    let followed = Following::Followed {
        lines: 0,
        more: false,
        unread: Vec::new(),
    };
    assert_eq!(
        answers,
        [
            (
                numbered(1),
                followed,
                vec![(card(1), Ok(Advanced::Retired))]
            ),
            (numbered(2), Following::Superseded, Vec::new()),
        ]
    );
}

/// A beat's effects are divided as its cards are, and where more organisations have a portion than it has effects, those that had none come first in the next beat.
///
/// Scenario: two organisations each owe six effects, and an engine beats once; then twelve organisations each owe one, and another engine beats twice.
///
/// Expected behavior:
/// - of the two, the first five effects of each are performed, and the sixth of each is not;
/// - of the twelve, the first beat performs the effects of organisations 1 to 10, and the second those of 1 to 8, 11 and 12.
#[tokio::test]
async fn a_beats_effects_are_divided_and_those_that_had_none_come_first_in_the_next() {
    let two = [1, 2].map(|n| (numbered(n), Vec::new()));
    let two = (1..=12).fold(StandIn::among(two), |engine, n: u32| {
        engine.owing(&numbered(n.div_ceil(6)), n, Ok(Performed::Settled), 0)
    });
    let twelve = (1..=12).fold(StandIn::among(each_with_a_card(12)), |engine, n| {
        engine.owing(&numbered(n), n, Ok(Performed::Settled), 0)
    });
    let mut rotation = Rotation::default();

    let _ = once(&two, &mut Rotation::default()).await;
    let _ = once(&twelve, &mut rotation).await;
    let first = twelve.tried();
    let _ = once(&twelve, &mut rotation).await;

    assert_eq!(
        two.tried(),
        [1, 2, 3, 4, 5, 7, 8, 9, 10, 11].map(card),
        "of two"
    );
    assert_eq!(first, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(card));
    assert_eq!(
        twelve.tried()[10..],
        [1, 2, 3, 4, 5, 6, 7, 8, 11, 12].map(card)
    );
}

/// The forge's rest is the cell's: an effect of one organisation's that the forge fails leaves every other's due until the rest ends.
///
/// Scenario: organisations 1 and 2 have work, each a card due and an effect; the forge fails the first's, unreachable, and rests until 60 s after the tests' first instant; an engine beats once.
///
/// Expected behavior:
/// - the first's effect alone is performed, and answered with the rest that it began; both cards are advanced.
#[tokio::test]
async fn a_forge_that_fails_one_organisations_effect_rests_for_every_other() {
    let rest = Rest {
        failed: Failed::Unreachable,
        until: at(60),
    };
    let again = Performed::Again { at: at(60) };
    let engine = StandIn::among(each_with_a_card(2))
        .owing(&numbered(1), 1, Ok(again), 0)
        .owing(&numbered(2), 2, Ok(Performed::Settled), 0)
        .resting(1, rest);

    let beaten = once(&engine, &mut Rotation::default()).await;

    assert_eq!(engine.tried(), [card(1)]);
    let tried = Tried {
        effect: effect(1).key,
        became: Ok(again),
        rest: Some(rest),
    };
    assert_eq!(performed(beaten), [tried]);
    let advances = engine.calls().into_iter().filter(|call| call.is_advance());
    assert_eq!(advances.count(), 2);
}

/// While the forge rests, an organisation that owes effects alone has no work, and takes no part of a beat from those that have: its effects would wait in it for the rest's end.
///
/// Scenario: organisation 1 has 60 cards due, and organisation 2 owes an effect and has no card due; the forge rests until 60 s after the tests' first instant. An engine beats at that instant, and again 60 s after it.
///
/// Expected behavior:
/// - the first beat works in organisation 1 alone, and advances 50 of its cards, as many as a beat has;
/// - the second works in both, first in organisation 2, which has had no portion yet: it performs the effect, and advances 25 cards of organisation 1.
#[tokio::test]
async fn an_organisation_that_owes_effects_alone_has_no_work_while_the_forge_rests() {
    let cards = (1..=60).map(card).collect();
    let engine = StandIn::among([(numbered(1), cards), (numbered(2), Vec::new())]);
    let engine = engine.owing(&numbered(2), 61, Ok(Performed::Settled), 0);
    let (mut rest, mut rotation) = (Some(at(60)), Rotation::default());

    let mut worked = Vec::new();
    for seconds in [0, 60] {
        engine.at(seconds);
        let beaten = beat(&engine, &mut None, &mut rest, &mut rotation).await;
        let did = each(beaten).into_iter().map(|(organisation, did)| {
            let did = did.unwrap();
            (organisation, did.advanced.len(), did.performed.unwrap())
        });
        worked.push(did.collect::<Vec<_>>());
    }

    let first = vec![(numbered(1), 50, vec![])];
    let second = vec![
        (numbered(2), 0, vec![settled(61)]),
        (numbered(1), 25, vec![]),
    ];
    assert_eq!(worked, [first, second]);
}

/// A failure that ends one organisation's portion stops no other's, and is answered with its organisation.
///
/// Scenario: organisations 1, 2 and 3 have work, each a card due; the engine's parts in organisation 2 are not given, the flow's store busy; an engine beats once.
///
/// Expected behavior:
/// - organisation 2's failure is answered, between the others', whose cards are advanced.
#[tokio::test]
async fn a_portion_that_fails_stops_no_other_organisations() {
    let engine = StandIn::among(each_with_a_card(3)).shut_in(numbered(2));

    let beaten = once(&engine, &mut Rotation::default()).await;

    let answers: Vec<_> = each(beaten)
        .into_iter()
        .map(|(organisation, did)| (organisation, did.map(|worked| worked.advanced)))
        .collect();
    let failed = NotWorked {
        taken: Vec::new(),
        set_aside: None,
        unread: Vec::new(),
        failure: BUSY,
    };
    assert_eq!(
        answers,
        [
            (numbered(1), Ok(vec![(card(1), Ok(Advanced::Retired))])),
            (numbered(2), Err(failed)),
            (numbered(3), Ok(vec![(card(3), Ok(Advanced::Retired))])),
        ]
    );
}
