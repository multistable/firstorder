// SPDX-License-Identifier: Apache-2.0
//! An arrival that the engine keeps failing to take, set aside at its third failure: what is counted as one, what a claim that is set aside costs its turn, and how a person has an arrival taken again.

use flow_application::{
    Advanced, ArrivalNumber, Attempt, Failure, LeaseNumber, Turned, keep_untaken,
};

use super::{CLAIM, attempt, reference, taken};
use crate::engine::advance::accepted;
use crate::engine::claims::begun;
use crate::engine::{Both, MANY};
use crate::policy::policy;

/// A day, in seconds.
const DAY: u32 = 86_400;

impl Both {
    /// Fails to take the organisation's next arrival at `seconds` for the lease `lease`, and has the engine keep that it did; returns the number of the arrival that this set aside, or none.
    async fn fails(&self, seconds: u32, lease: LeaseNumber) -> Option<u64> {
        assert!(self.takes(seconds, lease).await.is_err());
        let aside = self.untaken(seconds, lease).await.unwrap();
        aside.map(|aside| aside.get().get())
    }

    /// Has the engine keep, at `seconds` for the lease `lease`, that the organisation's next arrival was not taken.
    async fn untaken(
        &self,
        seconds: u32,
        lease: LeaseNumber,
    ) -> Result<Option<ArrivalNumber>, Failure> {
        keep_untaken(&self.board(seconds), &self.flow(), &self.access(), lease).await
    }
}

/// An arrival that keeps failing is set aside at its third failure: the inbox holds it still, as one that was not taken, and the later ones of its organisation are taken.
///
/// Scenario: the attempts of two cards are told to be claimed, and the body of the first arrival is written by hand as `{}`. The engine fails to take it three times, and keeps each failure. It then takes twice.
///
/// Expected behavior:
/// - the first two failures set nothing aside, and the place stays at none; the third sets the arrival 1 aside, and the place is at 1;
/// - the engine then takes the arrival 2, whose claim is written, and finds nothing after it;
/// - the arrival 1 is the first that the inbox holds and none took, and no claim is written on its card.
#[tokio::test]
async fn an_arrival_that_keeps_failing_is_set_aside_at_its_third_failure() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.arrived(1, 1).await;
    both.arrived(2, 1).await;
    let unread = "UPDATE inbox SET body = '{}' WHERE number = 1";
    both.empty.kept(unread).await.unwrap();

    let mut failed = Vec::new();
    for seconds in [11, 12, 13] {
        let aside = both.fails(seconds, lease).await;
        failed.push((aside, both.last_taken().await));
    }
    let next = both.takes(14, lease).await;
    let after = both.takes(15, lease).await;
    let claims = [both.claims(1).await, both.claims(2).await];
    let left = both.next().await;
    both.remove().await;

    assert_eq!(failed, [(None, 0), (None, 0), (Some(1), 1)]);
    assert_eq!((next, after), (Ok(taken(2)), Ok(super::Taking::Nothing)));
    assert_eq!((claims, left), ([0, 1], Some(1)));
}

/// What is no failure of the next arrival's is not counted as one: that the lease is another's, or that the policy in force does not read, by which every arrival fails alike.
///
/// Scenario: the attempt of a card is told to be claimed, and the arrival's body is written by hand as `{}`. The engine fails to take it twice, and keeps each failure; it keeps one more for a lease that another engine's followed; then, for that later lease, one while the last policy kept, which is written by hand, does not read. One that reads is then kept, and the engine fails once more.
///
/// Expected behavior:
/// - neither of the two that are not the arrival's sets it aside, and the place stays at none;
/// - the last, which is its third, does.
#[tokio::test]
async fn a_failure_that_is_not_the_arrivals_own_is_not_counted() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    let unread = "UPDATE inbox SET body = '{}'";
    both.empty.kept(unread).await.unwrap();

    let mut aside = vec![both.fails(11, lease).await, both.fails(12, lease).await];
    let later = both.hold(60, None).await.unwrap().number;
    let superseded = both.untaken(61, lease).await;
    let torn = r#"INSERT INTO policies (org, number, files)
        SELECT org, max(number) + 1, '{"tags.toml": "= no policy"}' FROM policies GROUP BY org"#;
    both.empty.kept(torn).await.unwrap();
    aside.push(both.fails(62, later).await);
    let before = both.last_taken().await;
    both.keep(&policy()).await;
    let third = both.fails(63, later).await;
    both.remove().await;

    assert_eq!((aside, superseded), (vec![None; 3], Ok(None)));
    assert_eq!((before, third), (0, Some(1)));
}

/// A claim whose arrival is set aside leaves its turn without a limit, and its card is not due when the claim would lapse.
///
/// Scenario: the engine begins a card's turn, follows its log and advances the card, which no pool has claimed yet. The pool claims the attempt, and the body of the arrival that tells it is written by hand as `{}`: the engine fails to take it three times. The pool is not heard again, no other line is written, and the engine advances the card once, 900 s after the claim.
///
/// Expected behavior:
/// - before the claim, the card waits until no time;
/// - the third failure sets the arrival aside: no claim is written, and no card is due within a day, past the claim's lapse and a turn's limit;
/// - the advance lapses the claim and asks the attempt to go; no card is due within a day still, and the card's log holds its turn's start last, and no end.
#[tokio::test]
async fn a_claim_set_aside_leaves_its_turn_without_a_limit() {
    let (mut both, lease) = begun(1).await;
    let made = both.created(5, 1).await.remove(0);
    both.written(6, &[accepted(made)]).await;
    both.advance_unread(7, lease, made).await;
    both.advance_unread(8, lease, made).await;
    both.follow(9, lease, MANY).await;
    let waits = both.advance_unread(10, lease, made).await;

    both.empty.kept(CLAIM).await.unwrap();
    both.arrived(1, 1).await;
    let unread = "UPDATE inbox SET body = '{}'";
    both.empty.kept(unread).await.unwrap();
    let mut aside = Vec::new();
    for seconds in [11, 12, 13] {
        aside.push(both.fails(seconds, lease).await);
    }
    both.follow(14, lease, MANY).await;
    let due = both.due(DAY).await;

    // The claim was last heard of as the attempt was offered, at 8 s.
    let lapsed = both.advance_unread(8 + 900, lease, made).await;
    let (kept, after) = (both.kept_of(1).await, both.due(DAY).await);
    let entries = both.entries(made).await;
    let kinds: Vec<_> = entries.iter().map(|entry| entry.event.kind()).collect();
    both.remove().await;

    assert_eq!(waits, Advanced::Waits { until: None });
    assert_eq!((aside, due), (vec![None, None, Some(1)], vec![]));
    assert_eq!(lapsed, Advanced::Turned(Turned::Lapsed(reference(1, 1))));
    assert_eq!(
        (kept, after),
        (vec![(attempt(1), Attempt::Leaving)], vec![])
    );
    let lines = [
        "card.created",
        "card.accepted",
        "card.moved",
        "turn.started",
    ];
    assert_eq!(kinds, lines);
}

/// An arrival that was set aside is taken once a person moves what the engine has taken back to before it, and none that was taken is taken twice.
///
/// Scenario: the attempts of two cards are told to be claimed, and the body of the first arrival is written by hand as `{}`. The engine fails to take it three times, and then takes the second. By hand, as the migrations' database role, the first arrival's body is written as it came, and what the engine has taken is moved back to none. The engine takes twice.
///
/// Expected behavior:
/// - before the move, the claim is written on the second card alone;
/// - the engine then takes the arrival 1, and the claim is written on the first card;
/// - it passes over the arrival 2, which it had taken, and finds nothing: each card holds one claim, and the inbox none that was not taken.
#[tokio::test]
async fn an_arrival_set_aside_is_taken_once_a_person_moves_the_place_back() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.arrived(1, 1).await;
    both.arrived(2, 1).await;
    let unread = "ALTER TABLE inbox ADD COLUMN came text;
        UPDATE inbox SET came = body, body = '{}' WHERE number = 1";
    both.empty.kept(unread).await.unwrap();
    let mut aside = Vec::new();
    for seconds in [11, 12, 13] {
        aside.push(both.fails(seconds, lease).await);
    }
    let second = both.takes(14, lease).await;
    let before = [both.claims(1).await, both.claims(2).await];

    let back = "UPDATE inbox SET body = came WHERE number = 1;
        UPDATE places SET taken = 0 WHERE org = 'local'";
    both.empty.kept(back).await.unwrap();
    let again = both.takes(15, lease).await;
    let after = both.takes(16, lease).await;
    let claims = [both.claims(1).await, both.claims(2).await];
    let left = both.next().await;
    both.remove().await;

    assert_eq!(aside, [None, None, Some(1)]);
    assert_eq!((second, before), (Ok(taken(2)), [0, 1]));
    assert_eq!((again, after), (Ok(taken(1)), Ok(super::Taking::Nothing)));
    assert_eq!((claims, left), ([1, 1], None));
}
