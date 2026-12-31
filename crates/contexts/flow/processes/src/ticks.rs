// SPDX-License-Identifier: Apache-2.0
//! What the loop waits on between two beats: the tick, an event handed to it, and the one that `serve` hands it, of the runtime's interval; or, before the tick, work that waits, which the loop asks for once a second where the last beat leaves it to.

use std::collections::BTreeSet;
use std::future::Future;
use std::time::Duration;

use flow_application::{
    Advanced, Engine, Failing, Failure, Following, LEASE_SECONDS, Performed, RENEW_SECONDS, Taking,
};
use tokio::time::{Interval, MissedTickBehavior, interval};
use wire::Time;
use wire::access::OrganisationId;

use crate::beat::{
    Beat, CARDS_A_BEAT, FailedTaking, FailedTry, LINES_A_BEAT, NotAdvanced, READS_A_BEAT, Tried,
    Worked,
};

/// How often the loop asks, between two beats, which organisations have work.
const ASKS_EVERY: Duration = Duration::from_secs(1);

/// An event that the loop awaits before each beat, but one that work begins sooner: its next beat is due once it comes. The loop awaits the first whatever its stop, so a ticker's first tick comes at once.
pub trait Ticks: Send {
    /// Comes once the next beat is due.
    fn tick(&mut self) -> impl Future<Output = ()> + Send;
}

/// The ticks of the runtime's interval of a period: the first at once, then each a period after the one before, counted from when it came, and so from when the beat that it began began. A tick that falls due while a beat runs late comes at once once the beat ends, and the next a period after it: none is caught up in a burst.
pub struct Every(Interval);

impl Every {
    /// Returns the ticks a `period` apart, the first at once.
    #[must_use]
    pub fn new(period: Duration) -> Self {
        let mut ticks = interval(period);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Self(ticks)
    }
}

impl Ticks for Every {
    async fn tick(&mut self) {
        self.0.tick().await;
    }
}

/// When the next beat begins, as the last one leaves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// At once: the last beat was full.
    AtOnce,
    /// At the tick, with nothing asked before it: the engine has no lease, or its last beat failed.
    AtTheTick,
    /// At the tick, or once an organisation has work that is not among `left`, those in which the last beat left something as it was: that would be met as before, so it waits for the tick, and what is new there with it, since what the engine reads names organisations alone.
    OnceWorkWaits {
        /// The organisations whose work waits for the tick.
        left: BTreeSet<OrganisationId>,
    },
}

/// What became of something that waited for a beat, an arrival, a card or an effect, once the beat came to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Met {
    /// It waits no more: it was taken, or is due later, as what failed is, or at no time.
    Done,
    /// It was left as it was, and a beat that began now would meet it again.
    Left,
    /// It was left as it was, since the lease was found another's.
    Superseded,
}

impl Next {
    /// Returns when the beat after the one that answered `beaten` begins: at once after one that was full, which took as many arrivals, lines, cards or effects as one beat takes, in every organisation together, unless it left them all as they were, since the next would meet the same.
    pub(crate) fn after(beaten: &Result<Beat, Failure>) -> Self {
        let (until, worked) = match beaten {
            Ok(Beat::Held {
                lease,
                worked,
                unrenewed: None,
            }) => (lease.until, worked),
            Ok(
                Beat::StandsBy
                | Beat::Held {
                    lease: _,
                    worked: _,
                    unrenewed: Some(_),
                },
            )
            | Err(_) => return Self::AtTheTick,
        };
        let (mut left, mut done, mut took) = (BTreeSet::new(), false, [0; 4]);
        for (organisation, did) in worked {
            let Ok(did) = did else {
                left.insert(organisation.clone());
                continue;
            };
            let lines = match &did.followed {
                Following::Followed {
                    lines,
                    more: _,
                    unread: _,
                } => *lines,
                Following::Superseded => return Self::AtTheTick,
            };
            let met = met(did, until);
            if met.contains(&Met::Superseded) {
                return Self::AtTheTick;
            }
            if met.contains(&Met::Left) || did.performed.is_err() {
                left.insert(organisation.clone());
            }
            done |= lines > 0 || met.contains(&Met::Done);
            let effects = did.performed.as_ref().map_or(0, Vec::len);
            let here = [did.taken.len(), lines, did.advanced.len(), effects];
            for (all, here) in took.iter_mut().zip(here) {
                *all += here;
            }
        }
        let most = [CARDS_A_BEAT, LINES_A_BEAT, CARDS_A_BEAT, READS_A_BEAT];
        let mut each = took.into_iter().zip(most);
        if done && each.any(|(took, most)| took >= most.get().into()) {
            Self::AtOnce
        } else {
            Self::OnceWorkWaits { left }
        }
    }

    /// Ends once the next beat of `engine` is to begin: at once, at the next of `ticks`, or before it, as this says, once a second's asking finds work, by the read that opens a beat, with the forge resting until `rest`, where it rests. The tick goes before an asking, and cuts one that is slow, so that the beat that renews the lease waits for none.
    pub(crate) async fn comes<E: Engine>(
        self,
        engine: &E,
        ticks: &mut impl Ticks,
        rest: Option<Time>,
    ) {
        match self {
            Self::AtOnce => {}
            Self::AtTheTick => ticks.tick().await,
            Self::OnceWorkWaits { left } => tokio::select! {
                biased;
                () = ticks.tick() => {}
                () = work_waits(engine, rest, &left) => {}
            },
        }
    }
}

/// Asks once a second which organisations have work, and ends once one has that is not among `left`; and once an asking fails, since the beat that then begins reads the same, and tells its failure as any beat's.
async fn work_waits<E: Engine>(engine: &E, rest: Option<Time>, left: &BTreeSet<OrganisationId>) {
    let mut asks = Every::new(ASKS_EVERY);
    // The first comes at once, and the beat that has just ended asked already.
    asks.tick().await;
    loop {
        asks.tick().await;
        match engine.organisations_with_work(rest).await {
            Ok(working) if working.iter().all(|each| left.contains(each)) => {}
            Ok(_) | Err(_) => return,
        }
    }
}

/// Returns what became of each thing that a beat came to in an organisation, where it did `did`, and where its lease runs out at `until`.
fn met(did: &Worked, until: Time) -> Vec<Met> {
    let arrivals = did.taken.iter().map(of_arrival);
    let cards = did.advanced.iter().map(|(_, answer)| of_card(answer));
    let performed = did.performed.iter().flatten();
    let effects = performed.map(|tried| of_effect(tried, until));
    arrivals.chain(cards).chain(effects).collect()
}

/// Returns what became of the arrival whose taking answered `took`: one that was not taken is the organisation's next still, or the one behind it is, which no beat before the tick takes either.
const fn of_arrival(took: &Result<Taking, FailedTaking>) -> Met {
    match took {
        Ok(Taking::Taken(_) | Taking::Dropped(_) | Taking::Nothing) => Met::Done,
        Ok(Taking::Unknown(_) | Taking::PassedOver(_) | Taking::Newer(_) | Taking::Overtaken)
        | Err(_) => Met::Left,
        Ok(Taking::Superseded) => Met::Superseded,
    }
}

/// Returns what became of the card whose advance answered `answer`: one that failed is due later once that is kept, but a busy head of its organisation's log holds up all that is left there.
fn of_card(answer: &Result<Advanced, NotAdvanced>) -> Met {
    match answer {
        Ok(
            Advanced::Moved { to: _, why: _ }
            | Advanced::Waits { until: _ }
            | Advanced::Retired
            | Advanced::Turned(_)
            | Advanced::Left { step: _, why: _ }
            | Advanced::Newer { kind: _, v: _ }
            | Advanced::Unjudged,
        ) => Met::Done,
        Ok(Advanced::PassedOver | Advanced::Overtaken) => Met::Left,
        Ok(Advanced::Superseded) => Met::Superseded,
        Err(NotAdvanced { failure, kept }) => match kept {
            Ok(Failing::Superseded) => Met::Superseded,
            Ok(Failing::Since(_)) if *failure != Failure::HeadBusy => Met::Done,
            Ok(Failing::Since(_)) | Err(_) => Met::Left,
        },
    }
}

/// Returns what became of the effect that `tried` says, where the beat's lease runs out at `until`. One that is due again within [`RENEW_SECONDS`] of the lease's last renewal waits for the tick, as where another unit held its card's lock, so that no try of it began: what fails, and what comes round, is due later than that.
fn of_effect(tried: &Tried, until: Time) -> Met {
    let soon = |at: Time| at.plus_seconds(LEASE_SECONDS - RENEW_SECONDS) < until;
    match &tried.became {
        Ok(Performed::Again { at }) if soon(*at) => Met::Left,
        Ok(
            Performed::Settled
            | Performed::Again { at: _ }
            | Performed::Late
            | Performed::Overtaken,
        ) => Met::Done,
        Err(FailedTry { failure, unkept }) => {
            if unkept.is_some() || *failure == Failure::HeadBusy {
                Met::Left
            } else {
                Met::Done
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use flow_application::{Advanced, Following, Lease, LeaseNumber};
    use serde_json::{from_value, json};
    use wire::board::CardId;

    use super::{Beat, Next, Worked};

    /// Returns when the beat begins after one that followed so many lines in each organisation of `followed`, and advanced a card in each, as `advanced` answers.
    fn after(followed: &[(&str, usize)], advanced: &Advanced) -> Next {
        let worked = followed.iter().map(|(organisation, lines)| {
            let did = Worked {
                taken: Vec::new(),
                set_aside: None,
                followed: Following::Followed {
                    lines: *lines,
                    more: false,
                    unread: Vec::new(),
                },
                advanced: vec![(CardId::numbered(1), Ok(advanced.clone()))],
                performed: Ok(Vec::new()),
            };
            (organisation.parse().unwrap(), Ok(did))
        });
        Next::after(&Ok(Beat::Held {
            lease: Lease {
                number: LeaseNumber::FIRST,
                until: from_value(json!("2027-01-01T00:00:45Z")).unwrap(),
            },
            worked: worked.collect(),
            unrenewed: None,
        }))
    }

    /// A beat is full by its lines too, and an advance overtaken by a kept policy leaves its card's organisation to the tick, though it left nothing else. No caller of the crate shows either, since the log of the stand-in that its tests run the loop on holds no line, and no advance there is overtaken.
    ///
    /// Scenario: a beat follows 250 lines in `acme` and 250 in `beta`, and one follows a line fewer, each with a card retired in both; and one follows none, whose advance in `acme` is overtaken.
    ///
    /// Expected behavior:
    /// - the beat after the first begins at once;
    /// - after the second, it begins at the tick or once any organisation has work;
    /// - after the third, at the tick or once another organisation than `acme` has.
    #[test]
    fn a_beat_is_full_by_its_lines_too_and_an_overtaken_advance_waits_for_the_tick() {
        let full = after(&[("acme", 250), ("beta", 250)], &Advanced::Retired);
        let one_fewer = after(&[("acme", 250), ("beta", 249)], &Advanced::Retired);
        let overtaken = after(&[("acme", 0)], &Advanced::Overtaken);

        assert_eq!(full, Next::AtOnce);
        let left = BTreeSet::new();
        assert_eq!(one_fewer, Next::OnceWorkWaits { left });
        let left = BTreeSet::from(["acme".parse().unwrap()]);
        assert_eq!(overtaken, Next::OnceWorkWaits { left });
    }
}
