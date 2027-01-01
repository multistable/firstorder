// SPDX-License-Identifier: Apache-2.0
//! How long `smoke` waits at the most for each step of a card's walk, how long the whole walk may last by those waits, and what it says of a step that does not come: the one place that holds them. No wait passes a step: a wait says only that the step did not come.

use std::time::Duration;

use client::CALL;
use wire::Step;

/// The steps that the log shows by themselves once the card is created, in the order that they are waited for: all but the close, which the command sends after them.
pub(super) const PLAYED: [Step; 5] = [
    Step::Created,
    Step::Begun,
    Step::Claimed,
    Step::Started,
    Step::Ended,
];

/// The two waits of the close, each as long as [`of`] says: for the server to answer it, and for its line.
const CLOSING: [Step; 2] = [Step::Closed; 2];

/// How long the engine may take to begin a card's turn: an engine that stopped keeps its lease for 45 seconds, and the next one looks for work every 10. That it is longer than the two together is held by a test of the host's, `a_walk_outwaits_the_engines_lease_and_ends_before_a_claim_lapses`, which reads both of flow.
const BEGUN: Duration = Duration::from_mins(1);

/// How long a pool may take to claim the turn's attempt. The author's judgement, and no measure: another walk may hold the pool's one slot, or a runner of it may be starting again. The first walks of a real pool correct it.
const CLAIMED: Duration = Duration::from_mins(5);

/// How long an attempt may take from its claim until it is heard to run. The author's judgement, and no measure: a machine may have to be found for it, and its image fetched. The first walks of a real pool correct it.
const STARTED: Duration = Duration::from_mins(5);

/// How long a scripted turn may take from when it is heard to run until it ends. The author's judgement, and no measure: the script makes a few calls, and waits for nothing. The first walks of a real pool correct it.
const ENDED: Duration = Duration::from_mins(2);

/// How long the server may take to answer the close, tried again while it is away, and then to show its line, which is written before the close is answered. It is short, and `--within` does not cut it: whoever runs the command may give it a limit, and a run that is killed at that limit leaves its card open and says nothing, where one that gave up offers to close it.
const CLOSED: Duration = Duration::from_secs(10);

/// What the walk knows of one step before it comes.
pub(crate) struct Wait {
    /// How long it waits for the step at the most, from when the step before it came.
    pub(crate) longest: Duration,
    /// Why such a step does not come, each likely cause, as the message says it after a colon.
    pub(super) because: &'static str,
    /// What to do about it.
    pub(super) fix: &'static str,
}

/// Returns what the walk knows of `step`. The six longest waits come to less than 14 minutes, and a claim lapses after 15 in which nothing is heard, so that no walk waits for an attempt that is given up, as the same test of the host holds. The engine alone writes the lines of a turn and of its attempt, so an engine that stopped keeps back each of the four.
pub(crate) const fn of(step: Step) -> Wait {
    match step {
        Step::Created => Wait {
            longest: CALL,
            because: "the server created the card, and the feed does not show its line to this token",
            fix: "Ask an admin of the organisation whether the token may read the board.",
        },
        Step::Begun => Wait {
            longest: BEGUN,
            because: "the organisation has no pool, or is paused, or its engine is stopped",
            fix: "Ask an admin of the organisation whether it has a pool and is not paused, and its operator whether the engine runs.",
        },
        Step::Claimed => Wait {
            longest: CLAIMED,
            because: "each slot of the pool is taken, or none of its runners calls the server, or the organisation was paused since, or its engine stopped, which writes this step's line",
            fix: "Ask whoever runs the pool whether a runner of it calls this server and has a slot free, an admin of the organisation whether it is paused, and its operator whether the engine runs.",
        },
        Step::Started => Wait {
            longest: STARTED,
            because: "a machine is still being found for the attempt, or its image fetched, or the pool's runner could not start it, or stopped, or the organisation's engine stopped, which writes this step's line",
            fix: "Ask whoever runs the pool what its runner logged of the attempt, and whether a machine and the image were there for it, and the organisation's operator whether the engine runs.",
        },
        Step::Ended => Wait {
            longest: ENDED,
            because: "the attempt runs on, as a real agent's does, or what runs it does not reach the server, or the organisation's engine stopped, which writes this step's line",
            fix: "Ask whoever runs the pool whether it plays scripted turns, each of which ends within seconds, and what the attempt itself logged, and the organisation's operator whether the engine runs. Where the pool runs real agents, walk no card in this organisation until it plays scripted turns.",
        },
        Step::Closed => Wait {
            longest: CLOSED,
            because: "the server closed the card, and the feed does not show its line",
            fix: "Read the card's lines with `feed --card`, and report it where the close is among them.",
        },
    }
}

/// Returns how long the walk may go on at the most once the time of `--within` is past: for the call that is under way, and then for the close.
pub(super) fn over() -> Duration {
    CALL.saturating_add(together(&CLOSING))
}

/// Returns how long the walk may last at the most with no `--within`: for the create to be answered, which may take as long as its line, then for each step that the log shows, and then for the close.
pub(super) fn longest() -> Duration {
    [&[Step::Created][..], &PLAYED, &CLOSING]
        .into_iter()
        .map(together)
        .sum()
}

/// Returns how long the waits for `steps` may take together: the longest of each, and one call, which may begin as that wait ends.
fn together(steps: &[Step]) -> Duration {
    steps
        .iter()
        .map(|step| of(*step).longest.saturating_add(CALL))
        .sum()
}

#[cfg(test)]
mod tests;
