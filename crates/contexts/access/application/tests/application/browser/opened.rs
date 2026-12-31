// SPDX-License-Identifier: Apache-2.0
//! The person who runs `up`, signed in by the code of its opening: once, within its minute, in their own organisation, and with every other sign-in of theirs ended.

use access_infrastructure::testing::Empty;
use access_ports::suite::{Stores as _, at, bound, identity};
use firstorder_access_application::{
    Browsers as _, Failure, KeptSignIn, NotOpened, Once, OpeningCode, opened, opening,
};

use super::returning::Here;
use super::{begun, known, signs_in_from_a_browser};
use crate::given::{actor, organisation, ours};
use crate::people::{MAINTAINER, NOBODY, people};

/// An actor who is no member of the tests' organisation.
const STRANGER: u8 = 9;

/// Makes an opening for the actor numbered `n`, now, by the database's clock, and returns it with its code.
async fn made(empty: &Empty, n: u8) -> (Once, OpeningCode) {
    let (store, unit) = (empty.store_of(&ours()), begun(empty).await);
    let made = opening(&store, unit, ours(), actor(n), &[1; 32]).await;
    made.unwrap()
}

/// Takes the opening that `once` keeps by `code`, now, for a browser whose sign-in's secret is written from 32 bytes that are each `random`.
async fn taken(
    empty: &Empty,
    once: &Once,
    code: &OpeningCode,
    random: u8,
) -> Result<KeptSignIn, NotOpened> {
    let opened = Here(empty).opened(once, code, &[random; 32]).await;
    opened.unwrap()
}

/// An opening signs its member in once: whoever comes with the same code again is refused, and the browser that came first stays signed in.
///
/// Scenario: an opening is made for a member, who is bound to no identity; a browser shows its code; and another shows the same.
///
/// Expected behavior:
/// - the first is signed in as the member, and is known as them by the secret that it was answered, also after the second came;
/// - the second is refused as `Used`.
#[tokio::test]
async fn an_opening_signs_its_member_in_once() {
    let empty = people().await;
    let (once, code) = made(&empty, NOBODY).await;

    let first = taken(&empty, &once, &code, 5).await.unwrap();
    let second = taken(&empty, &once, &code, 6).await;
    let known = known(&empty, &[first.secret()]).await;
    empty.remove().await.unwrap();

    assert_eq!(first.member(), actor(NOBODY));
    assert_eq!(known, [Some(actor(NOBODY))]);
    assert_eq!(second, Err(NotOpened::Used));
}

/// An opening is taken for a minute from when it was made, both by the time of a unit; and one that has ended is not marked as used, since nobody took it.
///
/// Scenario: two openings are made at 0 s; the first is taken by its code at 59 s; the second at 60 s, and then again.
///
/// Expected behavior:
/// - each ends at 60 s;
/// - the first signs its member in;
/// - the second is refused as `Ended`, both times.
#[tokio::test]
async fn an_opening_is_taken_for_a_minute_by_the_units_time() {
    let empty = people().await;
    let store = empty.store_of(&ours());
    let mut met = Vec::new();
    for (seconds, times) in [(59, 1), (60, 2)] {
        let unit = empty.begin_in(ours(), at(0, 0)).await;
        let made = opening(&store, unit, ours(), actor(NOBODY), &[1; 32]).await;
        let (once, code) = made.unwrap();
        assert_eq!(once.ends(), at(60, 0));
        for _ in 0..times {
            let unit = empty.begin_in(ours(), at(seconds, 0)).await;
            let answer = opened(&store, unit, &once, &code, &[2; 32]).await;
            met.push(answer.unwrap().map(|(_, unkept)| unkept.owed().cloned()));
        }
    }
    empty.remove().await.unwrap();

    let ended = || Err(NotOpened::Ended);
    assert_eq!(met, [Ok(None), ended(), ended()]);
}

/// To take an opening ends every other sign-in of its member's, so that whoever took an earlier one in their place is thrown out; and it ends nobody else's, and none where the code is not its own.
///
/// Scenario: two members are signed in, the first from two browsers and the second from one; an opening is made for the first; a browser shows a code that is not its own, and the three are asked whom they are signed in as; then a browser shows its code, and the three and it are asked again.
///
/// Expected behavior:
/// - the code that is not its own is refused as `Code`, and each of the three is known as its member;
/// - then neither of the first member's two is known, the second member's is, and so is the new one, as the first member.
#[tokio::test]
async fn an_opening_that_is_taken_ends_its_members_other_sign_ins() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    bound(&empty, &ours(), actor(MAINTAINER), &identity("maintainer")).await;
    let first = signs_in_from_a_browser(&empty, NOBODY, "nobody", 11).await;
    let second = signs_in_from_a_browser(&empty, NOBODY, "nobody", 21).await;
    let other = signs_in_from_a_browser(&empty, MAINTAINER, "maintainer", 31).await;
    let (once, code) = made(&empty, NOBODY).await;
    let another = OpeningCode::read(&"s".repeat(43)).unwrap();

    let refused = taken(&empty, &once, &another, 5).await;
    let before = known(&empty, &[&first, &second, &other]).await;
    let new = taken(&empty, &once, &code, 6).await.unwrap();
    let after = known(&empty, &[&first, &second, &other, new.secret()]).await;
    empty.remove().await.unwrap();

    let (member, maintainer) = (Some(actor(NOBODY)), Some(actor(MAINTAINER)));
    assert_eq!(refused, Err(NotOpened::Code));
    assert_eq!(before, [member, member, maintainer]);
    assert_eq!(after, [None, None, maintainer, member]);
}

/// Of two browsers that show one opening's code at once, one is signed in and the other refused.
///
/// Scenario: an opening is made, and two browsers show its code at the same moment, each in a unit of its own.
///
/// Expected behavior:
/// - one of the two, whichever, is signed in as the member, and the other is refused as `Used`.
#[tokio::test]
async fn of_two_who_take_an_opening_at_once_one_is_signed_in() {
    let empty = people().await;
    let (once, code) = made(&empty, NOBODY).await;

    let (first, second) = tokio::join!(
        taken(&empty, &once, &code, 5),
        taken(&empty, &once, &code, 6),
    );
    empty.remove().await.unwrap();

    let met = [first, second].map(|taken| taken.map(|kept| kept.member()));
    let (signed_in, used) = (Ok(actor(NOBODY)), Err(NotOpened::Used));
    assert!(
        met == [signed_in, used] || met == [used, signed_in],
        "{met:?}"
    );
}

/// An opening opens its own organisation alone: another's store refuses its code, and leaves it to be taken in its own.
///
/// Scenario: an opening is made in `test`; a browser shows its code to the store of `beta`; and then one shows it to the store of `test`.
///
/// Expected behavior:
/// - the first is refused as `Code`, and the second signed in.
#[tokio::test]
async fn an_opening_is_not_taken_in_another_organisation() {
    let empty = people().await;
    let (once, code) = made(&empty, NOBODY).await;
    let beta = organisation("beta");

    let unit = empty.begin_in(beta.clone(), at(0, 0)).await;
    let elsewhere = opened(&empty.store_of(&beta), unit, &once, &code, &[5; 32]).await;
    let refused = elsewhere.unwrap().map(|_| "signed in");
    let own = taken(&empty, &once, &code, 6).await;
    empty.remove().await.unwrap();

    assert_eq!(refused, Err(NotOpened::Code));
    assert_eq!(own.map(|kept| kept.member()), Ok(actor(NOBODY)));
}

/// An opening is spent before its sign-in is kept, so that a failure after it was taken costs its person another run of `up`, and never signs two browsers in.
///
/// Scenario: an opening is made for an actor who is no member, whose sign-in the store so refuses to keep; a browser shows its code, and then another does.
///
/// Expected behavior:
/// - the first fails as `Corrupt`, and nobody is signed in;
/// - the second is refused as `Used`.
#[tokio::test]
async fn an_opening_whose_sign_in_is_not_kept_is_spent() {
    let empty = people().await;
    let (once, code) = made(&empty, STRANGER).await;

    let failed = Here(&empty).opened(&once, &code, &[5; 32]).await;
    let again = taken(&empty, &once, &code, 6).await;
    empty.remove().await.unwrap();

    assert!(matches!(failed, Err(Failure::Corrupt(_))), "{failed:?}");
    assert_eq!(again, Err(NotOpened::Used));
}
