// SPDX-License-Identifier: Apache-2.0
//! A consent that binds its installation: to the organisation that keeps the consent, whole and once, whichever call an engine dies at, whoever brings another of the same installation, at once or later, and while the forge rests, by a rest that no binding begins, or the organisation is paused.

use std::num::NonZeroU32;

use access_application::ConsentOutcome;
use access_ports::suite::actor;
use board_ports::ArrivalKind;
use flow_application::{EffectKey, EngineParts, Performed, perform};
use flow_processes::{Calls, HandedOut, Rotation, beat};
use landing_application::testing::{found, pull};
use landing_application::{AppExchange, Failed, ForgeCode, InstallationId, Unowned};
use serde_json::json;
use wire::Open;
use wire::access::InstallationBound;
use wire::board::{PolicyNumber, Seq, Via};
use wire::landing::{ForgeFailure, PullState};
use wire::log::{Entry, Event};

use super::super::effects::{FAR, linked, scripted};
use super::super::organisations::Outside;
use super::super::stalled::Stop;
use super::super::{Both, at, back, each};
use super::{Stands, exchanging, theirs};
use crate::by_hand::told;
use crate::policy::policy;

/// Keeps an organisation that was removed, `gamma`, to which the installation that GitHub numbers 43 is bound.
const REMOVED: &str =
    "INSERT INTO organisations (id, made, removed) VALUES ('gamma', now(), now());
    INSERT INTO routes (app, installation, organisation) VALUES ('github', '43', 'gamma')";

/// A consent that a member brought back binds its installation to the organisation that keeps the consent, once: in one beat the engine takes what tells of it, asks the forge, and binds.
///
/// Scenario: a member who may manage the organisation's installations brings back at 5 s a consent of the installation 42, whose account the forge says is theirs. The engine beats at 10 s, and at 5 000 s.
///
/// Expected behavior:
/// - before the first beat, the inbox holds what tells of the consent, which names the consent and nothing else;
/// - the forge is asked once, with the consent's code and the installation's number;
/// - at 10 s the consent ends as bound, and the installation is the organisation's;
/// - the log holds one line of it, about no card, by the member, through the page, under the policy in force, which names the member and the installation;
/// - nothing is owed any more, and the inbox is empty.
#[tokio::test]
async fn a_consent_binds_its_installation_once_to_the_organisation_that_keeps_it() {
    let both = Both::create().await;
    both.admits(1).await;
    let consent = both.brings(5, 1, 42).await;
    let arrived = told(&both.bound()).await;
    let outside = exchanging([(1, vec![Ok(theirs())])]);

    both.works_over(None, &[10, 5_000], &outside).await;
    let stands = both.stands(consent, 42).await;
    let (lines, left) = (both.bound_lines().await, told(&both.bound()).await);
    let bound = Stands::bound(&both.organisation, 10);
    both.remove().await;

    let names_it = json!({ "consent": consent });
    assert_eq!(arrived, [(Open::Known(ArrivalKind::Consent), names_it)]);
    let asked = outside.exchange.unwrap().asked();
    let code = ForgeCode::read("code-1").unwrap();
    assert_eq!(asked, [(code, InstallationId::numbered(42))]);
    assert_eq!(stands, bound);
    let said = InstallationBound {
        member: actor(1),
        installation: "42".to_owned(),
    };
    let line = Entry {
        seq: Seq::new(1).unwrap(),
        spot: None,
        at: at(10),
        actor: actor(1),
        via: Open::Known(Via::Page),
        event: Event::InstallationBound(said.clone()),
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    };
    assert_eq!(lines, [(line, said)]);
    assert_eq!(left, []);
}

/// The route of an installation, the line that says that it is bound, the outcome of its consent and the end of what the consent owed are kept together, or none of them is, whichever call an engine dies at.
///
/// Scenario: for each call of an engine's, from the outside's answer on until the unit that binds is kept, another member brings back a consent of another installation, 1 000 s after the one before; an engine beats 10 s later, over a forge that says that each is the person's, and dies at that call. What it leaves owed is ended by another, 300 s after the consent came back, so that the next dies in the midst of no binding but its own.
///
/// Expected behavior:
/// - right after each death but the last, the consent waits and owes its binding still, its installation is nobody's, and the log says nothing of it;
/// - right after the last, which comes once the unit was kept, all four stand.
#[tokio::test]
async fn a_binding_is_kept_whole_or_not_at_all() {
    let both = Both::create().await;
    let outside = exchanging((1..=30).map(|n| (n, vec![Ok(theirs())])));

    let (mut deaths, mut kept) = (Vec::new(), Vec::new());
    while !deaths.ends_with(&["append", "remove_effect", "finish"]) {
        let n = u8::try_from(deaths.len() + 1).unwrap();
        let start = u32::from(n) * 1_000;
        both.admits(n).await;
        let consent = both.brings(start, n, n.into()).await;
        let stop = Stop::Since("keep_effect", 2 + deaths.len());
        let key = EffectKey::BindInstallation(consent);
        let Some(call) = both.killed_over(start + 10, key, stop, &outside).await else {
            panic!("a beat ended before {stop:?}, after {deaths:?}")
        };
        deaths.push(call);
        kept.push((start, both.stands(consent, n.into()).await));
        both.works_over(None, &[start + 300], &outside).await;
    }
    let organisation = both.organisation.clone();
    both.remove().await;

    let (start, last) = kept.pop().unwrap();
    assert_eq!(last, Stands::bound(&organisation, start + 10), "{deaths:?}");
    for (start, stands) in kept {
        // The try of the engine that died ends 180 s after it began, and the next may begin 10 s later.
        assert_eq!(stands, Stands::waits(start + 200), "{deaths:?}");
    }
}

/// Of two organisations whose members bring back a consent of one installation, and whose engines bind it at once, one has it: the other's consent ends as bound elsewhere, and no second route and no second line is kept.
///
/// Scenario: in each of `acme` and `beta` a member brings back at 5 s a consent of the installation 42, and the engine takes what tells of it at 8 s. The binding of each is performed at 10 s, the two at once, over a forge that says that the installation is the person's each time.
///
/// Expected behavior:
/// - both are settled, and neither organisation owes anything any more;
/// - one consent ends as bound, and its organisation's log holds the one line that says so; the other ends as bound elsewhere, and its organisation's log holds none;
/// - the installation belongs to the first of the two.
#[tokio::test]
async fn two_organisations_that_return_one_installation_at_once_leave_one_route() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let outside = exchanging([(1, vec![Ok(theirs()); 2])]);
    let mut brought = Vec::new();
    for name in ["acme", "beta"] {
        both.within(name);
        both.keep(&policy()).await;
        both.admits(1).await;
        let consent = both.brings(5, 1, 42).await;
        both.takes(8, lease).await.unwrap();
        let exchange = outside.exchange.clone().unwrap();
        let parts = EngineParts {
            exchange: Some(AppExchange::new(exchange).into()),
            ..both.parts(both.board(10))
        };
        brought.push((name, consent, both.owing().await.id, parts));
    }
    let [(_, _, acmes, acme), (_, _, betas, beta)] = &brought[..] else {
        panic!("two organisations")
    };

    let (one, other) = (&mut None, &mut None);
    let performed = tokio::join!(
        Box::pin(perform(acme, *acmes, one)),
        Box::pin(perform(beta, *betas, other))
    );
    let mut left = Vec::new();
    for (name, consent, _, _) in &brought {
        both.within(name);
        left.push((both.organisation.clone(), both.stands(*consent, 42).await));
    }
    both.remove().await;

    let settled = Ok(Performed::Settled);
    assert_eq!(performed, (settled.clone(), settled));
    let Some(winner) = left[0].1.bound_to.clone() else {
        panic!("nobody has the installation: {left:?}")
    };
    let lines: usize = left.iter().map(|(_, stands)| stands.lines).sum();
    assert_eq!(lines, 1, "{left:?}");
    for (organisation, stands) in left {
        let expected = if organisation == winner {
            Stands::bound(&winner, 10)
        } else {
            Stands {
                bound_to: Some(winner.clone()),
                ..Stands::ended(ConsentOutcome::Elsewhere, 10)
            }
        };
        assert_eq!(stands, expected, "{organisation}");
    }
}

/// Two consents of one installation that members of one organisation brought back, and that are bound at once, each end as bound, and leave one route and one line.
///
/// Scenario: two members each bring back at 5 s a consent of the installation 42. Both bindings are performed at 10 s, at once, over a forge that says that the installation is the person's.
///
/// Expected behavior:
/// - both are settled, and both consents end as bound, by the one line that the log holds.
#[tokio::test]
async fn two_members_who_return_one_installation_at_once_bind_it_once() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let mut brought = Vec::new();
    for n in [1, 2] {
        both.admits(n).await;
        brought.push(both.brings(5, n, 42).await);
        both.takes(8, lease).await.unwrap();
    }
    let exchange = exchanging([1, 2].map(|n| (n, vec![Ok(theirs())]))).exchange;
    let parts = EngineParts {
        exchange: exchange.map(|exchange| AppExchange::new(exchange).into()),
        ..both.parts(both.board(10))
    };
    let [one, other] = both.owed(FAR).await[..] else {
        panic!("two bindings")
    };

    let (ones, others) = (&mut None, &mut None);
    let performed = tokio::join!(
        Box::pin(perform(&parts, one.id, ones)),
        Box::pin(perform(&parts, other.id, others))
    );
    let (first, second) = (both.stands(brought[0], 42), both.stands(brought[1], 42));
    let stands = tokio::join!(first, second);
    let bound = Stands::bound(&both.organisation, 10);
    both.remove().await;

    let settled = Ok(Performed::Settled);
    assert_eq!(performed, (settled.clone(), settled));
    assert_eq!(stands, (bound.clone(), bound));
}

/// A consent of an installation that is bound already binds nothing: the organisation that has it is told so, with no second line, and any other is told that it is bound elsewhere, whether or not the organisation that has it was removed.
///
/// Scenario: a member of `acme` brings back at 5 s a consent of the installation 42, which the engine binds at 10 s; the installation 43 belongs to an organisation that was removed. At 55 s another member of `acme` brings back one of 42, and two members of `beta` one of 42 and one of 43. The engine beats at 60 s. The forge says of each that the installation is the person's.
///
/// Expected behavior:
/// - the second consent of `acme` ends as bound, and `acme`'s log holds one line of 42 still;
/// - both of `beta` end as bound elsewhere, and its log holds no line;
/// - 42 stays `acme`'s, and 43 is answered to belong to nobody.
#[tokio::test]
async fn an_installation_that_is_bound_already_is_bound_no_second_time() {
    let mut both = Both::create().await;
    both.empty.kept(REMOVED).await.unwrap();
    let outside = exchanging((1..=4).map(|n| (n, vec![Ok(theirs())])));
    for name in ["acme", "beta"] {
        both.within(name);
        both.keep(&policy()).await;
        for n in 1..=4 {
            both.admits(n).await;
        }
    }

    both.within("acme");
    let acme = both.organisation.clone();
    both.brings(5, 1, 42).await;
    both.works_over(None, &[10], &outside).await;
    let again = both.brings(55, 2, 42).await;
    both.within("beta");
    let (third, fourth) = (both.brings(55, 3, 42).await, both.brings(55, 4, 43).await);
    both.works_over(None, &[60], &outside).await;
    let betas = [both.stands(third, 42).await, both.stands(fourth, 43).await];
    both.within("acme");
    let acmes = both.stands(again, 42).await;
    both.remove().await;

    assert_eq!(acmes, Stands::bound(&acme, 60));
    let elsewhere = Stands::ended(ConsentOutcome::Elsewhere, 60);
    let bound_to = Some(acme);
    assert_eq!(
        betas,
        [
            Stands {
                bound_to,
                ..elsewhere.clone()
            },
            elsewhere
        ]
    );
}

/// A consent is bound while the forge rests, by the beat that takes what tells of it and by one that finds nothing else to do in the organisation: the forge answers the person who came back, and limits them as nobody else, and their code would be worth nothing once the rest was over.
///
/// Scenario: a card links pull 1, which the engine asks for at 10 s and which the forge answers that it is limited until 2 000 s. At 55 s a member brings back a consent. The same engine beats at 60 s, when the forge cannot be reached for the consent's code, and at 110 s, when it says that the installation is the person's.
///
/// Expected behavior:
/// - the forge rests until 2 000 s, from the first beat on;
/// - the consent is asked of at 60 s and at 110 s, when it ends as bound;
/// - the pull is asked for once.
#[tokio::test]
async fn a_consent_is_bound_while_the_forge_rests() {
    let mut both = Both::create().await;
    let until = at(2_000);
    let unreachable = Err(Unowned::Failed(Failed::Unreachable));
    let outside = Outside {
        forge: scripted(vec![(1, Err(ForgeFailure::Limited { until }))]),
        ..exchanging([(1, vec![unreachable, Ok(theirs())])])
    };
    both.admits(1).await;
    let [made] = both.created(5, 1).await[..] else {
        panic!("one card")
    };
    both.written(6, &[linked(made, 1)]).await;

    let mut calls = Calls::default();
    let (mine, rotation) = (&mut None, &mut Rotation::default());
    let first = both.engine(10, &outside);
    let beating = Box::pin(beat(&first, mine, &mut calls, rotation));
    drop(beating.await.unwrap());
    back(&mut calls).await;
    let mut resting = vec![calls.rest()];
    let consent = both.brings(55, 1, 42).await;
    let mut stands = Vec::new();
    for seconds in [60, 110] {
        let engine = both.engine(seconds, &outside);
        let beating = Box::pin(beat(&engine, mine, &mut calls, rotation));
        drop(beating.await.unwrap());
        back(&mut calls).await;
        resting.push(calls.rest());
        stands.push(both.stands(consent, 42).await);
    }
    let bound = Stands::bound(&both.organisation, 110);
    both.remove().await;

    assert_eq!(resting, [Some(until); 3]);
    assert_eq!(stands, [Stands::waits(70), bound]);
    assert_eq!(outside.forge.asked(), [vec![pull(1)]]);
}

/// A consent is bound while its organisation is paused: a binding begins no turn, so a pause holds none back.
///
/// Scenario: an organisation is paused at 4 s, and a member brings back at 5 s a consent of the installation 42, whose account the forge says is theirs. The engine beats at 10 s, and the organisation is resumed at 20 s, which fails where it is not paused.
///
/// Expected behavior:
/// - at 10 s the consent ends as bound, and the installation is the organisation's, by one line of its log.
#[tokio::test]
async fn a_consent_is_bound_while_its_organisation_is_paused() {
    let both = Both::create().await;
    both.admits(1).await;
    let outside = exchanging([(1, vec![Ok(theirs())])]);

    both.paused(4).await;
    let consent = both.brings(5, 1, 42).await;
    both.works_over(None, &[10], &outside).await;
    both.resumed(20).await;
    let stands = both.stands(consent, 42).await;
    let bound = Stands::bound(&both.organisation, 10);
    both.remove().await;

    assert_eq!(stands, bound);
}

/// A binding that the forge itself fails begins no rest: the forge failed the person who came back, and not the program's own asking, so that no organisation's reading waits for it.
///
/// Scenario: two members each bring back a consent at 5 s. The engine beats at 10 s, over a forge that takes no question of the first until 100 s, and that cannot be reached for the second. At 12 s a card is created in `beta`, and linked to pull 1. The same engine beats at 15 s.
///
/// Expected behavior:
/// - the forge was asked for both, and neither asking began a rest;
/// - the second beat works in `beta` alone, and hands out the reading of its card's pull.
#[tokio::test]
async fn a_binding_that_the_forge_fails_begins_no_rest() {
    let mut both = Both::create().await;
    let failures = [Failed::Limited { until: at(100) }, Failed::Unreachable];
    let answers = failures.map(|failed| vec![Err(Unowned::Failed(failed))]);
    let outside = Outside {
        forge: scripted(vec![(1, Ok(found(1, PullState::Open)))]),
        ..exchanging((1..).zip(answers))
    };
    for n in [1, 2] {
        both.admits(n).await;
        both.brings(5, n, n.into()).await;
    }

    let mut calls = Calls::default();
    let (mine, rotation) = (&mut None, &mut Rotation::default());
    let engine = both.engine(10, &outside);
    let beating = Box::pin(beat(&engine, mine, &mut calls, rotation));
    drop(beating.await.unwrap());
    let bindings = back(&mut calls).await.into_iter();
    let rests: Vec<_> = bindings.map(|tried| tried.rest).collect();
    let asked = outside.asked();
    both.within("beta");
    both.keep(&policy()).await;
    let [made] = both.created(12, 1).await[..] else {
        panic!("one card")
    };
    both.written(13, &[linked(made, 1)]).await;
    let engine = both.engine(15, &outside);
    let beaten = Box::pin(beat(&engine, mine, &mut calls, rotation)).await;
    back(&mut calls).await;
    let beta = both.organisation.clone();
    both.remove().await;

    assert_eq!((asked, rests), (2, vec![None, None]));
    let worked = each(beaten).into_iter();
    let handed: Vec<_> = worked.map(|(name, did)| (name, did.handed)).collect();
    let reading = HandedOut::To(vec![EffectKey::ReadPulls(made)]);
    assert_eq!(handed, [(beta, reading)]);
}
