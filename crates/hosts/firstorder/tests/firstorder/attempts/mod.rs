// SPDX-License-Identifier: Apache-2.0
//! The program that stands in for this one in a runner's tests, held to flow's table of an attempt: both are told the same of one attempt, and what a pool's calls are answered is compared.
//!
//! The stand-in has no move for an attempt that started or was returned. So five of the table's columns are played: a claim, of an offered attempt alone, by the call that hands it out; a stop; a lapse; and a call that names every attempt that the pool holds and not this one, where no call listed it before and where one did. The columns of a start and of a return, and the row of a started attempt, are not played.

use flow_domain::{Afterwards, Attempt, Listing, Phase};
use runner::PoolCalls;
use runner::suite::{attempt, claim};
use runner::testing::ProgramOfAPool;
use wire::Sample;
use wire::flow::{ClaimAnswer, ClaimCall, Claims};

/// What the two are told of the attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// Its turn is stopped.
    Stop,
    /// Its claim lapses.
    Lapse,
    /// Its pool calls, and names it as all that the pool holds.
    Named,
    /// Its pool calls, and says that the pool holds nothing.
    NotNamed,
    /// Its pool calls, and says that what it holds could not be read.
    NotRead,
}

/// What the answer to a call asks of the pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asks {
    /// Nothing.
    Nothing,
    /// To start the attempt, whose claim it hands out.
    Start,
    /// To remove the attempt, which was stopped.
    RemoveStopped,
    /// To remove the attempt, whose claim lapsed.
    RemoveLapsed,
}

impl Asks {
    /// Every one of them.
    const ALL: [Self; 4] = [
        Self::Nothing,
        Self::Start,
        Self::RemoveStopped,
        Self::RemoveLapsed,
    ];

    /// Returns the whole answer that asks this.
    fn answer(self) -> ClaimAnswer {
        let only = |asks| self == asks;
        ClaimAnswer::Claims(Claims {
            claims: only(Self::Start)
                .then(|| claim(attempt(1)))
                .into_iter()
                .collect(),
            stopped: only(Self::RemoveStopped)
                .then_some(attempt(1))
                .into_iter()
                .collect(),
            lapsed: only(Self::RemoveLapsed)
                .then_some(attempt(1))
                .into_iter()
                .collect(),
        })
    }
}

/// The attempt as flow's rules have it.
struct Flow {
    /// Where it is, or none once it is withdrawn (of an offer), or known to be gone.
    is: Option<Attempt>,
    /// Whether a call listed it.
    listing: Listing,
    /// Its turn's phase.
    phase: Phase,
}

impl Flow {
    /// Returns an attempt that was just offered.
    const fn offered() -> Self {
        Self {
            is: Some(Attempt::Offered),
            listing: Listing::Unlisted,
            phase: Phase::Going,
        }
    }

    /// Takes what flow makes of the attempt, and returns whether it is handed out again.
    const fn becomes(&mut self, afterwards: Afterwards) -> bool {
        match afterwards {
            Afterwards::Is(attempt) => self.is = Some(attempt),
            Afterwards::HandedAgain => return true,
            Afterwards::Withdrawn | Afterwards::Gone(_) | Afterwards::Stopped => self.is = None,
        }
        false
    }

    /// Takes `told`, and returns what its answer asks, where it is a call: an attempt that is offered is claimed by the call and handed out, and one that is leaving is to be removed.
    fn told(&mut self, told: Told) -> Option<Asks> {
        let Some(is) = self.is else {
            return match told {
                Told::Stop | Told::Lapse => None,
                Told::Named | Told::NotNamed | Told::NotRead => Some(Asks::Nothing),
            };
        };
        match told {
            Told::Stop => {
                self.phase = Phase::Stopping;
                self.becomes(is.stopped());
                return None;
            }
            Told::Lapse => {
                self.becomes(is.lapsed());
                return None;
            }
            Told::Named => self.listing = Listing::Listed,
            Told::NotNamed => {
                if self.becomes(is.not_named(self.listing, self.phase)) {
                    return Some(Asks::Start);
                }
            }
            Told::NotRead => {}
        }
        Some(match (self.is, self.phase) {
            (Some(Attempt::Offered), _) => {
                self.becomes(Attempt::Offered.claimed());
                Asks::Start
            }
            (Some(Attempt::Leaving), Phase::Going) => Asks::RemoveLapsed,
            (Some(Attempt::Leaving), Phase::Stopping) => Asks::RemoveStopped,
            (Some(Attempt::Claimed | Attempt::Started) | None, _) => Asks::Nothing,
        })
    }
}

/// Tells the stand-in `told`, and returns what its answer asks, where it is a call.
fn tell(program: &ProgramOfAPool, told: Told) -> Option<Asks> {
    let attempts = match told {
        Told::Stop => {
            program.stop(attempt(1));
            return None;
        }
        Told::Lapse => {
            program.lapse(attempt(1));
            return None;
        }
        Told::Named => Some(vec![attempt(1)]),
        Told::NotNamed => Some(Vec::new()),
        Told::NotRead => None,
    };
    let call = ClaimCall {
        attempts,
        ..ClaimCall::samples()[0].clone()
    };
    let answer = program.claim(&call).unwrap();
    let asks = Asks::ALL.into_iter().find(|asks| asks.answer() == answer);
    Some(asks.unwrap_or_else(|| panic!("no answer of one attempt: {answer:?}")))
}

/// A row of the table: where the attempt is, whether a call listed it, and its turn's phase.
type Row = (Attempt, Listing, Phase);

/// The rows that are played, each with what brings an attempt there from its offer. A claimed attempt and a leaving one stand twice, since the table's last two columns differ by whether a call listed it.
const ROWS: [(Row, &[Told]); 7] = {
    use Attempt::{Claimed, Leaving, Offered};
    use Listing::{Listed, Unlisted};
    use Phase::{Going, Stopping};
    use Told::{Lapse, Named, NotRead, Stop};
    [
        ((Offered, Unlisted, Going), &[]),
        ((Claimed, Unlisted, Going), &[NotRead]),
        ((Claimed, Listed, Going), &[NotRead, Named]),
        ((Leaving, Unlisted, Going), &[NotRead, Lapse]),
        ((Leaving, Listed, Going), &[NotRead, Named, Lapse]),
        ((Leaving, Unlisted, Stopping), &[NotRead, Stop]),
        ((Leaving, Listed, Stopping), &[NotRead, Named, Stop]),
    ]
};

/// What an attempt in each row is told: the table's columns that are played, a claim among them by any call on an offered attempt, and a call that could not read the pool, from which nothing is judged.
const COLUMNS: [Told; 4] = [Told::Stop, Told::Lapse, Told::NotNamed, Told::NotRead];

/// What is told after it, so that the answers alone show where the stand-in has the attempt then: no two of its places answer all three alike.
const NEXT: [&[Told]; 3] = [
    &[Told::NotRead],
    &[Told::NotNamed],
    &[Told::Stop, Told::NotRead],
];

/// Where the two answer otherwise.
#[derive(Debug, PartialEq, Eq)]
struct Difference {
    /// The attempt's row.
    row: Row,
    /// What it was told there.
    told: Told,
    /// What each call was answered from then on, by the stand-in and as flow says.
    answers: [Vec<Asks>; 2],
}

/// Plays every row against every column, and returns where the stand-in, which hears each column as `heard` says, answers otherwise than flow says.
fn differences(heard: impl Fn(Told) -> Told) -> Vec<Difference> {
    let mut found = Vec::new();
    for (row, way) in ROWS {
        for told in COLUMNS {
            for next in NEXT {
                let program = ProgramOfAPool::new(ClaimCall::samples()[0].runner.clone());
                program.offer(claim(attempt(1)));
                let mut flow = Flow::offered();
                for told in way {
                    assert_eq!(tell(&program, *told), flow.told(*told), "to {row:?}");
                }
                assert_eq!(
                    (flow.is, flow.listing, flow.phase),
                    (Some(row.0), row.1, row.2)
                );
                let after = |first| [first].into_iter().chain(next.iter().copied());
                let answers = [
                    after(heard(told))
                        .filter_map(|told| tell(&program, told))
                        .collect(),
                    after(told).filter_map(|told| flow.told(told)).collect(),
                ];
                if answers[0] != answers[1] {
                    found.push(Difference { row, told, answers });
                }
            }
        }
    }
    found
}

/// The program that stands in for this one in a runner's tests moves an attempt as flow's own table of an attempt does.
///
/// Scenario: an attempt is brought to each row of the table that the stand-in has, offered, claimed, and leaving while its turn goes on and while it is stopping, the last three both where no call listed it and where one did; there it is stopped, or its claim lapses, or a call does not name it, or a call could not read the pool; and then a call could not read the pool, or does not name it, or it is stopped and a call could not read the pool. Flow's own `Attempt` is told the same.
///
/// Expected behavior:
/// - on the way to its row, each call is answered as flow says;
/// - from there on, each call is answered as flow says, in every row and for each thing that it is told.
#[test]
fn a_runners_testing_program_follows_flows_table_of_an_attempt() {
    let found = differences(|told| told);

    assert_eq!(found, []);
}

/// A stand-in that differs from flow's table in every row and column that is played is found in each, at the cells where it differs and at no other.
///
/// Scenario: the same is played, and the stand-in hears amiss what an attempt is told in its row: a stop as a lapse, and a lapse as a stop; a call that does not name it as one that could not read the pool; and a call that could not read the pool as one that names it.
///
/// Expected behavior:
/// - it differs at a stop and at a lapse in each row but those of a stopping turn, where both leave the attempt as it is;
/// - it differs at a call that does not name the attempt in each row but the offered one, where either call claims it;
/// - it differs at a call that could not read the pool in the row of a claimed attempt that no call listed, and in no other, since a call that names an attempt changes nothing else.
#[test]
fn a_planted_stand_in_that_hears_amiss_differs_in_every_row_and_column() {
    use Attempt::{Claimed, Leaving, Offered};
    use Listing::{Listed, Unlisted};
    use Phase::{Going, Stopping};
    use Told::{Lapse, Named, NotNamed, NotRead, Stop};

    let found = differences(|told| match told {
        Stop => Lapse,
        Lapse => Stop,
        NotNamed => NotRead,
        NotRead | Named => Named,
    });

    let mut cells: Vec<_> = found
        .into_iter()
        .map(|found| (found.row, found.told))
        .collect();
    cells.dedup();
    // Written out, and not taken from the rows and the columns that are played, so that one of
    // either which goes is missed here.
    assert_eq!(
        cells,
        [
            ((Offered, Unlisted, Going), Stop),
            ((Offered, Unlisted, Going), Lapse),
            ((Claimed, Unlisted, Going), Stop),
            ((Claimed, Unlisted, Going), Lapse),
            ((Claimed, Unlisted, Going), NotNamed),
            ((Claimed, Unlisted, Going), NotRead),
            ((Claimed, Listed, Going), Stop),
            ((Claimed, Listed, Going), Lapse),
            ((Claimed, Listed, Going), NotNamed),
            ((Leaving, Unlisted, Going), Stop),
            ((Leaving, Unlisted, Going), Lapse),
            ((Leaving, Unlisted, Going), NotNamed),
            ((Leaving, Listed, Going), Stop),
            ((Leaving, Listed, Going), Lapse),
            ((Leaving, Listed, Going), NotNamed),
            ((Leaving, Unlisted, Stopping), NotNamed),
            ((Leaving, Listed, Stopping), NotNamed),
        ]
    );
}
