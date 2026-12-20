// SPDX-License-Identifier: Apache-2.0
//! Landing's rules, as pure functions: what keeps an open pull from merging, of what the forge reports of it; what keeps the pulls of a card from being one change that may merge; and what landing refuses in a policy.
//!
//! Nothing here reads a clock, the network, a file or randomness: the pulls as read, the policy and the program's own login come as values. Each rule is a law of `docs/spec/landing.md`.

mod flaws;
pub mod policy;
mod pulls;
mod reviews;
mod statuses;
mod who_acts;

pub use flaws::{Flaw, flaws};
pub use pulls::{NamedTwice, Pulls};
pub use statuses::{BEHIND_MOST, Status, statuses};
pub use who_acts::WhoActs;
