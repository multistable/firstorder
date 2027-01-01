// SPDX-License-Identifier: Apache-2.0
//! What the loop waits on between two beats: the tick, an event handed to it, and the one that `serve` hands it, of the runtime's interval; or, before the tick, work that waits, which the loop asks for once a second where the last beat leaves it to.

use std::collections::BTreeSet;
use std::future::Future;
use std::num::NonZeroU16;
use std::time::Duration;

use flow_application::{Advanced, Engine, Failure, Following, Taking};
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};
use wire::Time;
use wire::access::OrganisationId;

use crate::beat::{Beat, CARDS_A_BEAT, FailedTaking, HandedOut, LINES_A_BEAT, NotAdvanced, Worked};

/// How often the loop asks, between two beats, which organisations have work.
pub(crate) const ASKS_EVERY: Duration = Duration::from_secs(1);

/// An event that the loop awaits before each beat, but one that work begins sooner: its next beat is due once it comes. The loop awaits the first whatever its stop, so a ticker's first tick comes at once. It drops a wait that a call which comes back cuts short, and then waits again, so a tick that had not come is still to come.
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
        Self::from(Instant::now(), period)
    }

    /// Returns the ticks a `period` apart, the first a period from now.
    pub(crate) fn after(period: Duration) -> Self {
        Self::from(Instant::now() + period, period)
    }

    /// Returns the ticks a `period` apart, the first at `first`.
    fn from(first: Instant, period: Duration) -> Self {
        let mut ticks = interval_at(first, period);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Self(ticks)
    }
}

impl Ticks for Every {
    async fn tick(&mut self) {
        self.0.tick().await;
    }
}

/// When the next beat begins, as the last one leaves it. Beside it the loop keeps the quiet organisations, those in which a beat since the last tick finished nothing, a call that came back from it among that: whatever is there, a beat would only meet it again, so none begins for them before the tick, which ends their quiet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// At once: the last beat was full.
    AtOnce,
    /// At the tick, with nothing asked before it: the engine has no lease, or its last beat failed.
    AtTheTick,
    /// At the tick, or once an organisation that is not quiet has work.
    OnceWorkWaits,
}

impl Next {
    /// Returns when the beat after the one that answered `beaten` begins, and adds to `quiet` each organisation in which that one finished nothing, but one that it came to for its effects alone, with no room for a call: there is room once any call comes back. It begins at once after one that was full, which took as many arrivals, lines or cards as one beat takes, in every organisation together, unless that finished nothing anywhere. As many effects as there is room for fill no beat, since the next would have room for none.
    pub(crate) fn after(
        beaten: &Result<Beat, Failure>,
        quiet: &mut BTreeSet<OrganisationId>,
    ) -> Self {
        let worked = match beaten {
            Ok(Beat::Held {
                lease: _,
                worked,
                unrenewed: None,
            }) => worked,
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
        let whole = || worked.iter().filter_map(|(_, did)| did.as_ref().ok());
        if whole().any(Worked::superseded) {
            return Self::AtTheTick;
        }
        // An organisation in which a look failed is there once for that, and once for its portion.
        let those = |of: fn(&Worked) -> bool| -> BTreeSet<_> {
            let each = worked.iter();
            each.filter(|(_, did)| did.as_ref().is_ok_and(of))
                .map(|(organisation, _)| organisation)
                .collect()
        };
        let (went_on, no_room) = (those(finished), those(no_room));
        let met = worked.iter().map(|(organisation, _)| organisation);
        let nothing = met.filter(|each| !went_on.contains(each) && !no_room.contains(each));
        quiet.extend(nothing.cloned());
        let took = |of: fn(&Worked) -> usize, most: NonZeroU16| {
            whole().map(of).sum::<usize>() >= most.get().into()
        };
        let full = took(|did| did.taken.len(), CARDS_A_BEAT)
            || took(lines, LINES_A_BEAT)
            || took(|did| did.advanced.len(), CARDS_A_BEAT);
        if full && !went_on.is_empty() {
            Self::AtOnce
        } else {
            Self::OnceWorkWaits
        }
    }

    /// Ends once the next beat of `engine` is to begin: at once, at the next of `ticks`, which empties `quiet`, or before it, as this says, once an asking, one each time that `asks` comes, finds work in an organisation that is not `quiet`, by the read that opens a beat, with the forge resting until `rest`, where it rests. The tick goes before an asking, and cuts one that is slow, so that the beat that renews the lease waits for none. Where the wait is dropped, `ticks` and `asks` go on as they were.
    pub(crate) async fn comes<E: Engine>(
        self,
        engine: &E,
        ticks: &mut impl Ticks,
        asks: &mut Every,
        rest: Option<Time>,
        quiet: &mut BTreeSet<OrganisationId>,
    ) {
        match self {
            Self::AtOnce => {}
            Self::AtTheTick => {
                ticks.tick().await;
                quiet.clear();
            }
            Self::OnceWorkWaits => tokio::select! {
                biased;
                () = ticks.tick() => quiet.clear(),
                () = work_waits(engine, asks, rest, quiet) => {}
            },
        }
    }
}

/// Asks each time that `asks` comes which organisations have work, and ends once one has that is not `quiet`; and once an asking fails, since the beat that then begins reads the same, and tells its failure as any beat's.
async fn work_waits<E: Engine>(
    engine: &E,
    asks: &mut Every,
    rest: Option<Time>,
    quiet: &BTreeSet<OrganisationId>,
) {
    loop {
        asks.tick().await;
        match engine.organisations_with_work(rest).await {
            Ok(working) if working.iter().all(|each| quiet.contains(each)) => {}
            Ok(_) | Err(_) => return,
        }
    }
}

/// Returns whether a beat finished anything in an organisation, where it did `did`: it followed a line there, an arrival or a card that it met waits no more, or it handed out an effect, whose call says what came of it once it is back.
pub(crate) fn finished(did: &Worked) -> bool {
    lines(did) > 0
        || did.taken.iter().any(is_taken)
        || did.advanced.iter().any(|(_, answer)| is_advanced(answer))
        || is_handed_out(&did.handed)
}

/// Returns whether a beat that did `did` in an organisation came to it for its effects alone, and had room for none.
fn no_room(did: &Worked) -> bool {
    did.handed == HandedOut::NoRoom
        && lines(did) == 0
        && did.taken.is_empty()
        && did.advanced.is_empty()
}

/// Returns how many lines a beat followed in an organisation, where it did `did`.
const fn lines(did: &Worked) -> usize {
    match &did.followed {
        Following::Followed {
            lines,
            more: _,
            unread: _,
        } => *lines,
        Following::Superseded => 0,
    }
}

/// Returns whether a beat handed out an effect, where `handed` is what it did about those due.
const fn is_handed_out(handed: &HandedOut) -> bool {
    match handed {
        HandedOut::To(effects) => !effects.is_empty(),
        HandedOut::NoRoom | HandedOut::NotRead(_) => false,
    }
}

/// Returns whether the arrival whose taking answered `took` waits no more.
const fn is_taken(took: &Result<Taking, FailedTaking>) -> bool {
    match took {
        Ok(Taking::Taken(_) | Taking::Dropped(_)) => true,
        Ok(
            Taking::Nothing
            | Taking::Unknown(_)
            | Taking::PassedOver(_)
            | Taking::Newer(_)
            | Taking::Superseded
            | Taking::Overtaken,
        )
        | Err(_) => false,
    }
}

/// Returns whether the card whose advance answered `answer` waits no more: one that failed is due later once that is kept, but one that found the head of its organisation's log busy brings nothing forward, since the cards behind it wait for the same head.
fn is_advanced(answer: &Result<Advanced, NotAdvanced>) -> bool {
    match answer {
        Ok(
            Advanced::Moved { to: _, why: _ }
            | Advanced::Waits { until: _ }
            | Advanced::Retired
            | Advanced::Turned(_)
            | Advanced::Left { step: _, why: _ }
            | Advanced::Newer { kind: _, v: _ }
            | Advanced::Unjudged,
        ) => true,
        Ok(Advanced::PassedOver | Advanced::Overtaken | Advanced::Superseded) => false,
        Err(NotAdvanced { failure, kept }) => kept.is_ok() && *failure != Failure::HeadBusy,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use flow_application::{Following, Lease, LeaseNumber};
    use serde_json::{from_value, json};

    use super::{Beat, HandedOut, Next, Worked};

    /// Returns when the beat begins after one that followed so many lines in each organisation of `followed`, and met nothing else there, and how many organisations are quiet then.
    fn after(followed: &[(&str, usize)]) -> (Next, usize) {
        let worked = followed.iter().map(|(organisation, lines)| {
            let did = Worked {
                taken: Vec::new(),
                set_aside: None,
                followed: Following::Followed {
                    lines: *lines,
                    more: false,
                    unread: Vec::new(),
                },
                advanced: Vec::new(),
                handed: HandedOut::To(Vec::new()),
            };
            (organisation.parse().unwrap(), Ok(did))
        });
        let beaten = Ok(Beat::Held {
            lease: Lease {
                number: LeaseNumber::FIRST,
                until: from_value(json!("2027-01-01T00:00:45Z")).unwrap(),
            },
            worked: worked.collect(),
            unrenewed: None,
        });
        let mut quiet = BTreeSet::new();
        (Next::after(&beaten, &mut quiet), quiet.len())
    }

    /// A beat is full by its lines too, and has finished something where it followed one. No caller of the crate shows it, since the log of the stand-in that its tests run the loop on holds no line.
    ///
    /// Scenario: a beat follows 250 lines in `acme` and 250 in `beta`; and one follows 500 less one, all in `acme`, and none in `beta`.
    ///
    /// Expected behavior:
    /// - the beat after the first begins at once, and no organisation is quiet;
    /// - after the second it begins at the tick, or once work waits, and one organisation is quiet.
    #[test]
    fn a_beat_is_full_by_its_lines_too() {
        let full = after(&[("acme", 250), ("beta", 250)]);
        let one_fewer = after(&[("acme", 499), ("beta", 0)]);

        assert_eq!(full, (Next::AtOnce, 0));
        assert_eq!(one_fewer, (Next::OnceWorkWaits, 1));
    }
}
