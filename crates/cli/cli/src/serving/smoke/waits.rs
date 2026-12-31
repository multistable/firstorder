// SPDX-License-Identifier: Apache-2.0
//! How long `smoke` waits at the most for each step of a card's walk, and what it says of one that does not come: the one place that holds both. No wait passes a step: a wait says only that the step did not come.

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

/// How long the engine may take to begin a card's turn: an engine that stopped keeps its lease for 45 seconds, and the next one looks for work every 10.
const BEGUN: Duration = Duration::from_mins(1);

/// How long a pool may take to claim the turn's attempt. The author's judgement, and no measure: another walk may hold the pool's one slot, or a runner of it may be starting again. The first walks of a real pool correct it.
const CLAIMED: Duration = Duration::from_mins(5);

/// How long an attempt may take from its claim until it is heard to run. The author's judgement, and no measure: a machine may have to be found for it, and its image fetched. The first walks of a real pool correct it.
const STARTED: Duration = Duration::from_mins(5);

/// How long a scripted turn may take from when it is heard to run until it ends. The author's judgement, and no measure: the script makes a few calls, and waits for nothing. The first walks of a real pool correct it.
const ENDED: Duration = Duration::from_mins(2);

/// What the walk knows of one step before it comes.
pub(super) struct Wait {
    /// How long it waits for the step at the most, from when the step before it came.
    pub(super) longest: Duration,
    /// Why such a step does not come, each likely cause, as the message says it after a colon.
    pub(super) because: &'static str,
    /// What to do about it.
    pub(super) fix: &'static str,
}

/// Returns what the walk knows of `step`. The six longest waits come to 14 minutes, and a claim lapses after 15 in which nothing is heard, so that no walk waits for an attempt that is given up.
pub(super) const fn of(step: Step) -> Wait {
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
            because: "each slot of the pool is taken, or none of its runners calls the server, or the organisation was paused since",
            fix: "Ask whoever runs the pool whether a runner of it calls this server and has a slot free, and an admin of the organisation whether it is paused.",
        },
        Step::Started => Wait {
            longest: STARTED,
            because: "the pool's runner could not start the attempt, or stopped",
            fix: "Ask whoever runs the pool what its runner logged of the attempt.",
        },
        Step::Ended => Wait {
            longest: ENDED,
            because: "the attempt runs on, or what runs it does not reach the server",
            fix: "Ask whoever runs the pool what the attempt itself logged: a scripted turn ends within seconds.",
        },
        Step::Closed => Wait {
            longest: CALL,
            because: "the server closed the card, and the feed does not show its line",
            fix: "Read the card's lines with `feed --card`, and report it where the close is among them.",
        },
    }
}
