// SPDX-License-Identifier: Apache-2.0
//! What keeping a card's failure answers, in a beat and to the loop's caller: since when the card has failed, a lease that is another's, and a failure of its own; a step that panics, which is such a failure; and that a card passed over is no failure to keep.

use std::future::ready;

use firstorder_flow_processes::{NotAdvanced, Rotation, Told, beat, run};
use flow_application::{Advanced, Failed, Failing, Failure};
use wire::board::CardId;
use wire::landing::ForgeFailure;

use crate::stand_in::{
    BUSY, Call, Part, StandIn, acme, at, card, each, lease, not_advanced, organisation, worked,
};
use crate::ticking::Ticking;

/// The keeping of a failure that finds the lease another's ends the beat, for every organisation, whether the card's look failed or its advance: no card after it is advanced, and no organisation follows.
///
/// Scenario: an engine holding lease 1 beats once, with cards 1 and 2 due in `acme` and card 3 in `beta`; the advance of card 1 fails, and keeping that finds that another engine claimed the lease. Another such engine's look at card 1 fails instead.
///
/// Expected behavior:
/// - each engine follows in `acme` alone, and answers card 1 alone, with its failure and that the lease is another's;
/// - the last call of each is that keeping, for lease 1.
#[tokio::test]
async fn a_failure_whose_keeping_finds_the_lease_anothers_ends_the_beat_for_every_organisation() {
    let due = || {
        StandIn::among([
            (acme(), vec![card(1), card(2)]),
            (organisation("beta"), vec![card(3)]),
        ])
        .keeping(Ok(Failing::Superseded))
    };
    let engines = [
        (due().failing_at(card(1)), Failure::NoSuchCard(card(1))),
        (due().unlooked_at(card(1)), BUSY),
    ];

    for (engine, failure) in engines {
        let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

        let answered: Vec<_> = each(beaten)
            .into_iter()
            .map(|(organisation, did)| (organisation, did.unwrap().advanced))
            .collect();
        let why = NotAdvanced {
            failure,
            kept: Ok(Failing::Superseded),
        };
        assert_eq!(answered, [(acme(), vec![(card(1), Err(why))])]);
        assert_eq!(engine.followed(), [acme()]);
        assert_eq!(
            engine.calls().last(),
            Some(&Call::Keep(lease(1).number, card(1)))
        );
    }
}

/// A failure that the engine fails to keep is answered with why it was not kept, and stops no other card.
///
/// Scenario: an engine holding lease 1 beats once, with cards 1, 2 and 3 due; the advance of card 2 fails, and keeping that fails too, the flow's store busy.
///
/// Expected behavior:
/// - cards 1 and 3 are advanced, and card 2 is answered between them with its own failure and that of its keeping;
/// - the engine kept the failure of card 2 alone.
#[tokio::test]
async fn a_failure_that_is_not_kept_stops_no_other_card() {
    let engine = StandIn::new(
        &[Some(lease(1))],
        &[card(1), card(2), card(3)],
        Some(card(2)),
    )
    .keeping(Err(BUSY));

    let beaten = beat(&engine, &mut None, &mut None, &mut Rotation::default()).await;

    let why = NotAdvanced {
        failure: Failure::NoSuchCard(card(2)),
        kept: Err(BUSY),
    };
    assert_eq!(
        worked(beaten).advanced,
        [
            (card(1), Ok(Advanced::Retired)),
            (card(2), Err(why)),
            (card(3), Ok(Advanced::Retired)),
        ]
    );
    let kept = |of: CardId| Call::Keep(lease(1).number, of);
    let calls = engine.calls();
    assert!(calls.contains(&kept(card(2))), "{calls:?}");
    assert!(!calls.contains(&kept(card(1))), "{calls:?}");
    assert!(!calls.contains(&kept(card(3))), "{calls:?}");
}

/// A card passed over is no failure: the engine keeps none of it, goes on with the next card, and the loop tells nobody.
///
/// Scenario: an engine holding lease 1 beats once, with cards 1, 2 and 3 due; the advance of card 2 passes it over.
///
/// Expected behavior:
/// - the engine advances the three cards, in order, and is asked to keep no failure;
/// - the loop tells nothing.
#[tokio::test]
async fn a_card_passed_over_keeps_no_failure_and_is_told_to_nobody() {
    let due = [card(1), card(2), card(3)];
    let engine = StandIn::new(&[Some(lease(1))], &due, None).passing_over(card(2));
    let mut told = Vec::new();

    run(&engine, &mut Ticking::always(), ready(()), |said| {
        told.push(said);
    })
    .await;

    let number = lease(1).number;
    let advances = due.map(|card| Call::Advance(number, card));
    assert_eq!(engine.calls()[4..], advances);
    assert_eq!(told, []);
}

/// A step that panics is a failure of its card alone, `panicked`, whichever part of the step panics: it is kept as any other, and the next card is advanced; and what the reading before an advance that panics found of the forge stands.
///
/// Scenario: for each part of a card's step, the look, the reading and the advance, an engine holding lease 1 beats once, with cards 1, 2 and 3 due; card 2 holds a pull, which the forge answers unreachable; that part of card 2's step panics.
///
/// Expected behavior:
/// - cards 1 and 3 are advanced, and card 2 is answered between them as `panicked`, failing since the tests' first instant;
/// - the last two calls of the engine keep the failure of card 2, then advance card 3;
/// - where the advance panicked, the beat answers the forge's failure, and the forge rests until a minute after the asking; where the look or the reading did, neither.
#[tokio::test]
async fn a_step_that_panics_is_kept_as_a_failure_and_the_next_card_is_advanced() {
    let unreachable = Some((card(2), Failed::Unreachable));
    let table = [
        (Part::Look, None, None),
        (Part::Read, None, None),
        (Part::Advance, unreachable, Some(at(60))),
    ];

    for (part, rested, rests) in table {
        let engine = StandIn::new(&[Some(lease(1))], &[card(1), card(2), card(3)], None)
            .pull(card(2), 2, Err(ForgeFailure::Unreachable))
            .panicking_at(part, card(2));
        let mut rest = None;

        let beaten = beat(&engine, &mut None, &mut rest, &mut Rotation::default()).await;

        let worked = worked(beaten);
        assert_eq!(
            worked.advanced,
            [
                (card(1), Ok(Advanced::Retired)),
                (card(2), Err(not_advanced(Failure::Panicked))),
                (card(3), Ok(Advanced::Retired)),
            ],
            "{part:?}"
        );
        let number = lease(1).number;
        let last = [Call::Keep(number, card(2)), Call::Advance(number, card(3))];
        assert!(engine.calls().ends_with(&last), "{part:?}");
        assert_eq!((worked.rested, rest), (rested, rests), "{part:?}");
    }
    assert_eq!(Failure::Panicked.code(), "panicked");
}

/// The loop tells a card's failure with what keeping it answered, whichever that is: since when the card has failed, that the lease is another's, or why it was not kept.
///
/// Scenario: for each of the three answers, an engine holding lease 1 beats once, with card 1 due, whose advance fails, and keeping that answers so.
///
/// Expected behavior:
/// - the loop tells one thing: that card 1 of `acme` was not advanced, with its failure and that answer.
#[tokio::test]
async fn the_loop_tells_a_failure_with_what_its_keeping_answered() {
    let since = Failing::Since(crate::stand_in::at(30));

    for kept in [Ok(since), Ok(Failing::Superseded), Err(BUSY)] {
        let engine = StandIn::new(&[Some(lease(1))], &[card(1)], Some(card(1)));
        let engine = engine.keeping(kept.clone());
        let mut told = Vec::new();

        run(&engine, &mut Ticking::always(), ready(()), |said| {
            told.push(said);
        })
        .await;

        let why = NotAdvanced {
            failure: Failure::NoSuchCard(card(1)),
            kept,
        };
        let not_advanced = Told::NotAdvanced {
            organisation: acme(),
            card: card(1),
            why,
        };
        assert_eq!(told, [not_advanced]);
    }
}
