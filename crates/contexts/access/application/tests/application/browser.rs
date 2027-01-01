// SPDX-License-Identifier: Apache-2.0
//! A browser signed in: a request asked, and returned once, whatever the return came to; and the sign-in of whoever was admitted for it, held to the organisation that is asked, and known until it is signed out of or its member is unbound. Each person signs in here through the use cases alone, by the database's clock where a sign-in is looked for, so that no test makes an answer that they did not give.

mod caller;
mod opened;
mod returning;

use access_domain::sign_in::Request;
use access_infrastructure::testing::Empty;
use access_ports::suite::{Stores, at, bound, identity};
use firstorder_access_application::{
    Asked, Browsers as _, Draws, Failure, NoSignIn, NotReturned, RequestState, Return, Secret,
    SignInSecret, SignIns as _, ask, returned, sign_in_at, signed_in_as,
};
use wire::Time;
use wire::board::ActorId;

use crate::given::{actor, organisation, ours};
use crate::people::{ADMIN, ENGINEER, MAINTAINER, NOBODY, people, person};
use crate::sign_in::{Unit, claims, unbinds};

use returning::{Here, Says, comes_back};

/// Returns the bytes from which a request's four values are written: 32 that are each `n` for the state, and 32 that are each one more for each of the three after it.
fn draws(n: u8) -> Draws {
    Draws {
        state: [n; 32],
        secret: [n + 1; 32],
        nonce: [n + 2; 32],
        verifier: [n + 3; 32],
    }
}

/// Asks to sign in to the tests' organisation at the suite's first instant, by the values that [`draws`] gives for `n`, and keeps the request; and returns what is answered.
async fn asks(empty: &Empty, n: u8) -> Asked {
    let unit = empty.begin_in(ours(), at(0, 0)).await;
    let answer = ask(&empty.store_of(&ours()), unit, &ours(), None, &draws(n)).await;
    let (unit, asked) = answer.unwrap();
    empty.finish(unit).await;
    asked
}

/// Returns the return of `asked`'s own browser.
fn own(asked: &Asked) -> Return {
    Return {
        state: asked.state.clone(),
        secret: Some(asked.secret.clone()),
    }
}

/// Returns what the return `back` comes to `seconds` after the suite's first instant: the request that it is the return of, or why it is refused.
async fn comes_to(empty: &Empty, back: &Return, seconds: i64) -> Result<Request, NotReturned> {
    let unit = empty.begin_in(ours(), at(seconds, 0)).await;
    let answer = returned(&empty.store_of(&ours()), unit, back).await;
    answer.unwrap().map(|returned| returned.request().clone())
}

/// A return uses its request whatever it comes to: once it was refused, and once it was taken and nobody was signed in, the same return is refused as one that was used.
///
/// Scenario: two requests are asked; the first's own return comes when the request has ended, 600 seconds after, and then again at 60; the second's comes at 60, nothing is made of it, and it comes again.
///
/// Expected behavior:
/// - the first's is refused as `Ended`, and then as `Used`;
/// - the second's is answered with the request as it was asked, and then refused as `Used`.
#[tokio::test]
async fn a_request_whose_return_is_refused_is_not_taken_again() {
    let empty = people().await;
    let (first, second) = (asks(&empty, 1).await, asks(&empty, 11).await);

    let mut met = Vec::new();
    for (asked, seconds) in [(&first, 600), (&first, 60), (&second, 60), (&second, 60)] {
        met.push(comes_to(&empty, &own(asked), seconds).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Err(NotReturned::Ended),
            Err(NotReturned::Used),
            Ok(second.request),
            Err(NotReturned::Used),
        ]
    );
}

/// A request is returned for ten minutes from when it was asked, by the unit's time, to the organisation that it names and by the browser that asked; and what is wrong with a return's address or its browser uses nobody's request.
///
/// Scenario: two requests are asked at 0 s; the first's return comes at 60 s with its state read as one of `beta`, then with a state that no request has, then from a browser that keeps no secret and from one that keeps another's, and then as its own at 599 s; the second's own return comes at 600 s.
///
/// Expected behavior:
/// - the four are refused as `Organisation`, `State`, and `Browser` twice;
/// - at 599 seconds the first is answered with its request, and at 600 the second is refused as `Ended`.
#[tokio::test]
async fn a_request_is_refused_after_ten_minutes_and_under_another_organisation() {
    let empty = people().await;
    let (first, second) = (asks(&empty, 1).await, asks(&empty, 11).await);
    let characters = first.state.written().strip_prefix("test_").unwrap();
    let elsewhere = Return {
        state: RequestState::read(&format!("beta_{characters}")).unwrap(),
        ..own(&first)
    };
    let unknown = Return {
        state: RequestState::read(&format!("test_{}", "s".repeat(43))).unwrap(),
        ..own(&first)
    };
    let [no_secret, another] =
        [None, Some(second.secret.clone())].map(|secret: Option<Secret>| Return {
            secret,
            ..own(&first)
        });

    let mut met = Vec::new();
    for (back, seconds) in [
        (elsewhere, 60),
        (unknown, 60),
        (no_secret, 60),
        (another, 60),
        (own(&first), 599),
        (own(&second), 600),
    ] {
        met.push(comes_to(&empty, &back, seconds).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Err(NotReturned::Organisation),
            Err(NotReturned::State),
            Err(NotReturned::Browser),
            Err(NotReturned::Browser),
            Ok(first.request),
            Err(NotReturned::Ended),
        ]
    );
}

/// Whoever asks to sign in is answered alike whether there is such an organisation, there is none, or it was removed, so that nobody learns which there are; but a request to one that is not there is kept nowhere, and its return is of no request. To ask it of another organisation's store is a caller's mistake.
///
/// Scenario: somebody asks to sign in to `test`, by the same values and at the same time, on a database that keeps `test` and its members, on one that keeps no organisation, and on one where `test` is marked removed; each comes back a minute later; then somebody asks the store of `test` to sign in to `beta`.
///
/// Expected behavior:
/// - the three are answered the same;
/// - the first's return is answered with its request, and each of the other two is refused as `State`;
/// - the last fails as `Misused`, in the place of an answer.
#[tokio::test]
async fn whoever_asks_to_sign_in_to_no_organisation_is_answered_alike() {
    let (there, none) = (people().await, Empty::create().await.unwrap());
    let gone = people().await;
    gone.removed(&ours()).await;

    let mut asked = Vec::new();
    let mut met = Vec::new();
    for empty in [&there, &none, &gone] {
        let one = asks(empty, 1).await;
        met.push(comes_to(empty, &own(&one), 60).await);
        asked.push(one);
    }
    let unit = none.begin_in(ours(), at(0, 0)).await;
    let beta = organisation("beta");
    let mistaken = ask(&none.store_of(&ours()), unit, &beta, None, &draws(1))
        .await
        .err();
    for empty in [there, none, gone] {
        empty.remove().await.unwrap();
    }

    assert_eq!(asked[1], asked[0]);
    assert_eq!(asked[2], asked[0]);
    let kept = asked[0].request.clone();
    assert_eq!(
        met,
        [Ok(kept), Err(NotReturned::State), Err(NotReturned::State)]
    );
    assert!(
        matches!(mistaken, Some(Failure::Misused(_))),
        "{mistaken:?}"
    );
}

/// Begins a unit of the tests' organisation that reads the database's clock.
async fn begun(empty: &Empty) -> Unit {
    empty.begin_by_clock(ours()).await
}

/// Returns the time that the database's clock reads.
async fn clock(empty: &Empty) -> Time {
    let read = empty.store_of(&ours()).now(begun(empty).await).await;
    read.unwrap().1
}

/// Signs in the member numbered `n`, who is bound to the subject `subject` of the suite's issuer, from one browser, by the use cases alone: asks to sign in, and comes back from the issuer; the request's values are those that [`draws`] gives for `random`, and the sign-in's secret is written from 32 bytes that are each `random`. It returns that secret.
async fn signs_in_from_a_browser(empty: &Empty, n: u8, subject: &str, random: u8) -> SignInSecret {
    let asked = Here(empty).ask(&ours(), None, &draws(random)).await;
    let asked = asked.unwrap();
    let says = claims(&asked.nonce, subject, n, clock(empty).await);
    let kept = comes_back(empty, &Says::new(Ok(says)), &own(&asked), random).await;
    kept.unwrap().secret().clone()
}

/// Returns whom the browser of each of `secrets` is signed in as.
async fn known(empty: &Empty, secrets: &[&SignInSecret]) -> Vec<Option<ActorId>> {
    let mut found = Vec::new();
    for secret in secrets {
        let answer = signed_in_as(&empty.store_of(&ours()), secret).await;
        found.push(answer.unwrap());
    }
    found
}

/// A person who asked, came back and was admitted is known by their browser, until it is signed out; their other browser is known on, and a browser that shows no sign-in's secret is known as nobody.
///
/// Scenario: a member who is bound to an identity signs in from two browsers; the two, and one that shows a secret that no sign-in has, are asked whom they are signed in as; the first is signed out, twice; and the three are asked again.
///
/// Expected behavior:
/// - each of the two is known as the member, and the third as nobody;
/// - then the second alone is known, as the member.
#[tokio::test]
async fn whoever_was_admitted_is_known_by_their_browser_until_it_is_signed_out() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    let first = signs_in_from_a_browser(&empty, NOBODY, "nobody", 1).await;
    let second = signs_in_from_a_browser(&empty, NOBODY, "nobody", 11).await;
    let none = SignInSecret::read(&"s".repeat(43)).unwrap();
    let browsers = [&first, &second, &none];

    let before = known(&empty, &browsers).await;
    for _ in 0..2 {
        Here(&empty).sign_out(&first).await.unwrap();
    }
    let after = known(&empty, &browsers).await;
    empty.remove().await.unwrap();

    let member = Some(actor(NOBODY));
    assert_eq!(before, [member, member, None]);
    assert_eq!(after, [None, member, None]);
}

/// What a browser shows is held to the organisation that the address names before any store is asked: one of ours is of that organisation or of another, whatever the address says, and what is none of ours is gone wherever it is shown.
///
/// Scenario: a sign-in of `acme`, as a browser holds it, is read at the address of `acme`, at that of `beta`, and at one whose name is no organisation's id; and at the address of `acme`, the same without its organisation, with a character fewer, and an empty text.
///
/// Expected behavior:
/// - the first is the organisation `acme` with the sign-in's secret;
/// - the two after it are `Elsewhere`, and the last three `Gone`.
#[test]
fn what_a_browser_shows_is_held_to_the_organisation_that_is_asked() {
    let secret = "s".repeat(43);
    let held = format!("acme_{secret}");
    let fewer = held.strip_suffix('s').unwrap();

    let (organisation, read) = sign_in_at("acme", &held).unwrap();
    let refused = [
        ("beta", held.as_str()),
        ("No Id", &held),
        ("acme", &secret),
        ("acme", fewer),
        ("acme", ""),
    ]
    .map(|(org, held)| sign_in_at(org, held).unwrap_err());

    assert_eq!(organisation, crate::given::organisation("acme"));
    assert_eq!(read.written(), secret);
    let (gone, elsewhere) = (NoSignIn::Gone, NoSignIn::Elsewhere);
    assert_eq!(refused, [elsewhere, elsewhere, gone, gone, gone]);
}

/// An unbinding ends each of the member's sign-ins, in the unit that unbinds them, so that whoever had their identity is signed in no more; and it ends nobody else's, and none where it is refused.
///
/// Scenario: two members who are bound to an identity each sign in, the first from two browsers and the second from one; the engineer, who may not, unbinds the first, and the browsers are asked whom they are signed in as; then the administrator does, and they are asked again.
///
/// Expected behavior:
/// - after the engineer's asking, which is refused, each browser is known as its member;
/// - after the administrator's, neither of the first member's is known, and the second member's is.
#[tokio::test]
async fn an_unbinding_ends_the_members_sign_ins() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    bound(&empty, &ours(), actor(MAINTAINER), &identity("maintainer")).await;
    let first = signs_in_from_a_browser(&empty, NOBODY, "nobody", 1).await;
    let second = signs_in_from_a_browser(&empty, NOBODY, "nobody", 11).await;
    let other = signs_in_from_a_browser(&empty, MAINTAINER, "maintainer", 21).await;
    let browsers = [&first, &second, &other];

    let refused = unbinds(&empty, &person(ENGINEER), NOBODY, 2).await.is_err();
    let before = known(&empty, &browsers).await;
    let unbound = unbinds(&empty, &person(ADMIN), NOBODY, 2).await.is_ok();
    let after = known(&empty, &browsers).await;
    empty.remove().await.unwrap();

    assert!(refused, "the engineer unbinds nobody");
    assert!(unbound, "the administrator unbinds the member");
    let (member, maintainer) = (Some(actor(NOBODY)), Some(actor(MAINTAINER)));
    assert_eq!(before, [member, member, maintainer]);
    assert_eq!(after, [None, None, maintainer]);
}
