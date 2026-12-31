// SPDX-License-Identifier: Apache-2.0
//! The looks for the offers (of an attempt) that no engine signed: once under each lease that the engine claims, in each organisation where an engine has a place, before the beat's portions; what fails of them, their most in a beat, and the renewal between two.

use firstorder_flow_processes::{LOOKS_A_BEAT, Rotation, Told, Unrenewed, beat, run};
use flow_application::Looking;
use wire::access::OrganisationId;

use crate::stand_in::{BUSY, Call, StandIn, Step, acme, card, held, lease, organisation};
use crate::ticking::Ticking;

impl StandIn {
    /// Returns the calls made, in order, but those of a portion and those that give a lease back: what each beat did before its portions.
    fn before_portions(&self) -> Vec<Call> {
        let before = |call: &Call| {
            matches!(
                call,
                Call::Hold(_) | Call::Renew(_) | Call::Places | Call::Look(_) | Call::Working
            )
        };
        self.calls().into_iter().filter(before).collect()
    }

    /// Returns the organisations in which the engine looked, in order.
    fn looked(&self) -> Vec<OrganisationId> {
        let calls = self.calls_within().into_iter();
        calls
            .filter(|(_, call)| matches!(call, Call::Look(_)))
            .map(|(organisation, _)| organisation)
            .collect()
    }
}

/// Has `engine` loop for `beats` beats, and returns what it told.
async fn told(engine: &StandIn, beats: usize) -> Vec<Told> {
    let mut ticks = Ticking::only(beats);
    let stop = ticks.stop();
    let mut told = Vec::new();
    run(engine, &mut ticks, stop, |said| told.push(said)).await;
    told
}

/// An engine looks for the offers (of an attempt) that no engine signed once under each lease that it claims, in each organisation where an engine has a place, before it reads which organisations have work, so that the same beat advances the cards that a look made due; and never again under a lease that it renews.
///
/// Scenario: an engine loops for four beats: it claims lease 1, renews it, and claims lease 2, which it renews; an engine has a place in `acme` and in `beta`, of which `acme` alone has work.
///
/// Expected behavior:
/// - the first and the third beat read where an engine has a place, look in both for the lease that the beat claimed, and then read which organisations have work; the second and the fourth read that alone;
/// - the loop tells nothing.
#[tokio::test]
async fn an_engine_looks_once_in_each_organisation_under_each_lease_that_it_claims() {
    let holds = [1, 1, 2, 2].map(|n| Some(lease(n)));
    let places = [acme(), organisation("beta")];
    let engine = StandIn::new(&holds, &[], None).placed(&places, &[], 0);

    let told = told(&engine, 4).await;

    let [first, second] = [1, 2].map(|n| lease(n).number);
    let claims = |mine, number| {
        let look = Call::Look(number);
        [Call::Hold(mine), Call::Places, look, look, Call::Working]
    };
    let expected = [
        &claims(None, first)[..],
        &[Call::Hold(Some(first)), Call::Working],
        &claims(Some(first), second),
        &[Call::Hold(Some(second)), Call::Working],
    ];
    assert_eq!(engine.before_portions(), expected.concat());
    assert_eq!(engine.looked(), [&places[..], &places].concat());
    assert_eq!(told, []);
}

/// A look that fails stops no other, and none of the beat's portions, is told with its organisation, and comes again in the next beat, though the lease was renewed; and so does the read of where an engine has a place, which ends its beat.
///
/// Scenario: on the runtime's paused clock, an engine that holds lease 1 loops for three beats, with a place in `acme` and in `beta`, and `acme` alone has work. The read of the places fails in the first beat, and the look in `acme` in the second.
///
/// Expected behavior:
/// - the second beat looks in both, and the third in `acme` alone;
/// - `acme`'s log is followed in the second and in the third;
/// - the loop tells the first beat's failure, and then `acme`'s, and nothing more.
#[tokio::test(start_paused = true)]
async fn a_look_that_fails_stops_no_other_and_comes_again_in_the_next_beat() {
    let places = [acme(), organisation("beta")];
    let engine = StandIn::new(&[Some(lease(1))], &[], None)
        .placed(&places, &[Err(BUSY)], 0)
        .failing_in(&[Some(Step::Places)]);

    let told = told(&engine, 3).await;

    assert_eq!(engine.looked(), [acme(), organisation("beta"), acme()]);
    assert_eq!(engine.followed(), [acme(), acme()]);
    let not_looked = Told::NotWorked {
        organisation: acme(),
        failure: BUSY,
    };
    assert_eq!(told, [Told::Failed(BUSY), not_looked]);
}

/// A beat looks in no more organisations than its most, and the next goes on with the rest.
///
/// Scenario: an engine that holds lease 1 loops for three beats, with a place in one organisation more than [`LOOKS_A_BEAT`].
///
/// Expected behavior:
/// - the first beat looks in as many as the most, the second in the last one, and the third in none.
#[tokio::test]
async fn a_beat_looks_in_no_more_organisations_than_its_most_and_the_next_goes_on() {
    let most = usize::from(LOOKS_A_BEAT.get());
    let places: Vec<_> = (0..=most)
        .map(|n| organisation(&format!("place-{n:03}")))
        .collect();
    let engine = StandIn::new(&[Some(lease(1))], &[], None).placed(&places, &[], 0);

    told(&engine, 3).await;

    assert_eq!(engine.looked(), places);
    let calls = engine.before_portions();
    let looks = calls.split(|call| *call == Call::Working);
    let looks: Vec<_> = looks
        .map(|beat| {
            let looks = beat.iter().filter(|call| matches!(call, Call::Look(_)));
            looks.count()
        })
        .collect();
    assert_eq!(looks, [most, 1, 0, 0]);
}

/// A look that took long has the lease renewed before the next, and where the lease no longer stands the beat looks in no more organisations and works in none.
///
/// Scenario: on the runtime's paused clock, two engines each beat once, claim lease 1, and have a place in `acme` and in `beta`; a card is due in `acme`; the look in `acme` takes ten seconds. The renewal answers the lease to the first engine, and none to the second.
///
/// Expected behavior:
/// - the first renews the lease once, between its two looks, and then follows `acme`'s log;
/// - the second looks in `acme` alone and follows no log, and its beat answers that the lease is gone.
#[tokio::test(start_paused = true)]
async fn a_slow_look_has_the_lease_renewed_before_the_next() {
    let places = [acme(), organisation("beta")];
    let slow = || {
        StandIn::new(&[Some(lease(1))], &[card(1)], None).placed(
            &places,
            &[Ok(Looking::Looked)],
            10,
        )
    };
    let (renews, loses) = (slow(), slow().renewing(Ok(None)));

    let renewed = beat(&renews, &mut None, &mut None, &mut Rotation::default()).await;
    let mut mine = None;
    let lost = beat(&loses, &mut mine, &mut None, &mut Rotation::default()).await;

    let number = lease(1).number;
    let (look, renew) = (Call::Look(number), Call::Renew(number));
    let began = [Call::Hold(None), Call::Places, look, renew];
    let went_on = [&began[..], &[look, Call::Working]].concat();
    assert_eq!(renews.before_portions(), went_on);
    assert_eq!(renews.followed(), [acme()]);
    assert_eq!(held(renewed).2, None);
    let ended = [&began[..], &[Call::Working]].concat();
    assert_eq!(loses.before_portions(), ended);
    assert_eq!(loses.followed(), []);
    assert_eq!((held(lost).2, mine), (Some(Unrenewed::Gone), None));
}

/// A look that finds the lease another engine's ends the beat, for every organisation, and is not told.
///
/// Scenario: on the runtime's paused clock, an engine that holds lease 1 loops for one beat, with a place in `acme` and in `beta`, and `acme` has work; the look in `acme` finds the lease another's.
///
/// Expected behavior:
/// - the engine looks in `acme` alone, follows no log and gives no lease back, and the loop tells nothing.
#[tokio::test(start_paused = true)]
async fn a_look_that_finds_the_lease_anothers_ends_the_beat_for_every_organisation() {
    let places = [acme(), organisation("beta")];
    let engine =
        StandIn::new(&[Some(lease(1))], &[], None).placed(&places, &[Ok(Looking::Superseded)], 0);

    let told = told(&engine, 1).await;

    let look = Call::Look(lease(1).number);
    let beat = [Call::Hold(None), Call::Places, look, Call::Working];
    assert_eq!(engine.calls(), beat);
    assert_eq!(told, []);
}
