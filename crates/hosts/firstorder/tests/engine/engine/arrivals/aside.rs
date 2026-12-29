// SPDX-License-Identifier: Apache-2.0
//! An arrival that the engine keeps failing to take, set aside at its third failure, and what is counted as one.

use flow_application::{ArrivalNumber, Failure, LeaseNumber, keep_untaken};

use super::taken;
use crate::engine::Both;
use crate::policy::policy;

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
