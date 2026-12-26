// SPDX-License-Identifier: Apache-2.0
//! Landing's rules, as pure functions: the cards that a pull is for; whose a pull is of one card, its own, its claim (of a pull request) or neither; what an open pull touches, of its files; what keeps an open pull from merging, of what the forge reports of it; what keeps the pulls of a card from being one change that may merge; the order in which a change's repositories land; the verdict on a change; the state of a pull that its card's log is owed; what landing refuses in a policy; and whether a push to a branch starts a repository's workflow.
//!
//! Nothing here reads a clock, the network, a file or randomness: a pull's text, its files as the forge lists them, the pulls as read or as found, what one card's log and the forge give of a pull, the state that the log's last line of a pull holds, the policy, the program's own login, the checks that the board gives, the branches that a workflow names and the time come as values. Each rule is a law of `docs/spec/landing.md`.
//!
//! Beside the rules stand the values of a delivery (of the forge), its heading, its envelope and what it says, which no rule judges yet.

mod account;
mod cards;
mod delivery;
mod flaws;
mod order;
mod owed;
pub mod policy;
mod pulls;
mod statuses;
mod touches;
mod verdict;
mod who_acts;
mod whose;
pub mod workflows;

pub use cards::cards;
pub use delivery::{
    DeliveryId, Envelope, EnvironmentName, EventName, Heading, InstallationAct, InstallationId,
    PullAct, PushAct, PushedTo, ReviewAct, Said, ThreadAct,
};
pub use flaws::{Flaw, flaws};
pub use order::Apply;
pub use owed::owed;
pub use pulls::{NamedTwice, Pulls};
pub use statuses::{BEHIND_MOST, Status, statuses};
pub use touches::{
    Does, HIDDEN, KNOWN_PATHS, KnownPath, PathPattern, TEST_LINES, TestLine, Touch, Touched, hides,
    touches,
};
pub use verdict::{
    Change, Ended, Kept, Protected, SignOff, Unrequired, Verdict, WAITS_AT_MOST_SECONDS, verdict,
};
pub use who_acts::WhoActs;
pub use whose::{ClaimState, Footing, Linking, Pointer, Stray, Way, Whose, whose};
