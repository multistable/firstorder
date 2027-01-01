// SPDX-License-Identifier: Apache-2.0
//! What a consent is kept with, and what it owes: the arrival that tells the engine of it, which is kept with it or not at all, and the binding of its installation, which the unit that takes the arrival leaves it owing.

use access_application::{App, Consent, ConsentOutcome, Installation, NewConsent};
use access_ports::Installations as _;
use access_ports::suite::{actor, consent};
use board_ports::{Failure, Store as _};
use flow_application::{EffectKey, KeptEffect, Taking};

use super::super::arrivals::taken;
use super::super::effects::FAR;
use super::super::{Both, at};
use crate::by_hand::told;

/// A consent and the arrival that tells the engine of it are kept both or neither: nothing else would find a consent that waits, and an arrival of none would hold back the ones after it.
///
/// Scenario: a member brings back at 5 s a consent of the installation 42. Then a consent is brought back for somebody who is no member of the organisation, and another under the first one's id.
///
/// Expected behavior:
/// - each of the last two is refused by the code of access's store, `access_corrupt`;
/// - the inbox holds one arrival, the first consent's;
/// - that consent waits as it was brought, kept at 5 s.
#[tokio::test]
async fn a_consent_and_what_tells_of_it_are_kept_both_or_neither() {
    let both = Both::create().await;
    both.admits(1).await;
    let strangers = NewConsent {
        member: actor(9),
        ..consent(2, 43)
    };

    let first = both.brings(5, 1, 42).await;
    let refused = [
        both.brought(6, &strangers).await,
        both.brought(7, &consent(1, 44)).await,
    ];
    let arrived = told(&both.bound()).await.len();
    let kept = both.consent(first).await;
    both.remove().await;

    for answer in refused {
        match answer {
            Err(Failure::AnotherStore {
                code: "access_corrupt",
                sentence: _,
            }) => {}
            Ok(())
            | Err(
                Failure::Busy(_)
                | Failure::Lost
                | Failure::Raced
                | Failure::Misused(_)
                | Failure::Unread(_)
                | Failure::Corrupt(_)
                | Failure::AnotherStore {
                    code: _,
                    sentence: _,
                },
            ) => panic!("the consent was kept, or refused as another: {answer:?}"),
        }
    }
    assert_eq!(arrived, 1);
    let waiting = Consent::Waiting {
        member: actor(1),
        installation: Installation::numbered(App::GitHub, 42),
        code: consent(1, 42).code,
        kept: at(5),
    };
    assert_eq!(kept, waiting);
}

/// The engine that holds the lease takes what tells of a consent once, and leaves the consent owing the binding of its installation, due at once; an engine whose lease is another's takes nothing and leaves nothing owed.
///
/// Scenario: an engine claims the lease at 0 s, a member brings back a consent at 5 s, and another engine claims the lease at 50 s. The first takes the organisation's next arrival at 51 s, and the second at 52 s and at 53 s.
///
/// Expected behavior:
/// - at 51 s the first is superseded, nothing is owed, and the inbox holds the arrival still;
/// - at 52 s the arrival is taken, and the consent owes its binding, due then, of which no try has begun;
/// - at 53 s the inbox is empty, and the consent owes the one binding as it did.
#[tokio::test]
async fn the_arrival_of_a_consent_is_taken_once_and_leaves_its_binding_owed() {
    let both = Both::create().await;
    both.admits(1).await;
    let first = both.hold(0, None).await.unwrap().number;
    let consent = both.brings(5, 1, 42).await;
    let second = both.hold(50, None).await.unwrap().number;

    let superseded = both.takes(51, first).await;
    let before = (both.owed(FAR).await, told(&both.bound()).await.len());
    let took = both.takes(52, second).await;
    let owed = both.owing().await;
    let again = both.takes(53, second).await;
    let after = both.owed(FAR).await;
    both.remove().await;

    assert_eq!(superseded, Ok(Taking::Superseded));
    assert_eq!(before, (vec![], 1));
    assert_eq!(took, Ok(taken(1)));
    let due = KeptEffect {
        id: owed.id,
        key: EffectKey::BindInstallation(consent),
        tries: 0,
        due: at(52),
        ends: None,
        failing_since: None,
    };
    assert_eq!(owed, due);
    assert_eq!(again, Ok(Taking::Nothing));
    assert_eq!(after, [due]);
}

/// What tells of a consent that has ended by then is taken as any, and leaves nothing owed.
///
/// Scenario: a member brings back a consent at 5 s, which is ended by hand as lost at 6 s. The engine takes the organisation's next arrival at 10 s.
///
/// Expected behavior:
/// - the arrival is taken, and nothing is owed.
#[tokio::test]
async fn the_arrival_of_a_consent_that_has_ended_leaves_nothing_owed() {
    let both = Both::create().await;
    both.admits(1).await;
    let lease = both.hold(0, None).await.unwrap().number;
    let consent = both.brings(5, 1, 42).await;
    let (board, access) = (both.board(6), both.access());
    let unit = board.begin().await.unwrap();
    let (unit, _) = access.lock_consent(unit, consent).await.unwrap();
    let ended = access
        .end_consent(unit, consent, ConsentOutcome::Lost)
        .await;
    board.finish(ended.unwrap()).await.unwrap();

    let took = both.takes(10, lease).await;
    let owed = both.owed(FAR).await;
    both.remove().await;

    assert_eq!(took, Ok(taken(1)));
    assert_eq!(owed, []);
}
