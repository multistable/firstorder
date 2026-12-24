// SPDX-License-Identifier: Apache-2.0
//! A turn's share of every budget above it: what it may spend, worked out from what each budget stands at, or the budget that holds it back; and the allowance that a lost attempt is counted to have spent beyond its last report.
//!
//! Nothing here reads a clock or a store: each budget's figures, the least that a turn may start with and the times come as values.

mod allowance;
mod judged;

use wire::flow::UsdMicros;

pub use allowance::allowance;
pub use judged::share;

/// Which of the five budgets above a turn: the widest first, which is the order in which one that holds a turn back is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Budget {
    /// The organisation's, for a month.
    Organisation,
    /// The card's board's, for a month.
    Board,
    /// The channel's that the card came through, for a month.
    Channel,
    /// The card's project's, for its life.
    Project,
    /// The card's own, for its life.
    Card,
}

impl Budget {
    /// Every budget, the widest first.
    pub const ALL: [Self; 5] = [
        Self::Organisation,
        Self::Board,
        Self::Channel,
        Self::Project,
        Self::Card,
    ];
}

/// What one budget stands at, for its life or its month, as the budget says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Balance {
    /// Its limit.
    pub limit: UsdMicros,
    /// What was spent under it.
    pub spent: UsdMicros,
    /// What is promised to its turns that began and have not ended, an offered one among them: the sum of their shares.
    pub promised: UsdMicros,
    /// How many such turns there are.
    pub under_way: u32,
}

/// What each budget above a turn stands at: none for a budget that has no limit, or that the turn has not, as a card with no project. A card's budget always has a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Balances {
    /// The organisation's.
    pub organisation: Option<Balance>,
    /// The board's.
    pub board: Option<Balance>,
    /// The channel's.
    pub channel: Option<Balance>,
    /// The project's.
    pub project: Option<Balance>,
    /// The card's.
    pub card: Balance,
}

impl Balances {
    /// Returns what `budget` stands at, or none where it has no limit.
    #[must_use]
    pub const fn of(&self, budget: Budget) -> Option<&Balance> {
        match budget {
            Budget::Organisation => self.organisation.as_ref(),
            Budget::Board => self.board.as_ref(),
            Budget::Channel => self.channel.as_ref(),
            Budget::Project => self.project.as_ref(),
            Budget::Card => Some(&self.card),
        }
    }
}

/// What a turn may spend, or why it may not begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Share {
    /// It may spend this much, promised to it until it ends.
    Of(UsdMicros),
    /// The budget is at its budget: what is left of it is under the least that a turn may start with. People are told or asked, and the turn begins once the limit is raised or the month turns.
    AtItsBudget(Budget),
    /// The budget's money is promised to turns under way, so that one more turn's part of it is under the least that a turn may start with. Nothing was overspent and nobody is asked: the turn waits, and is judged again.
    PromisedOut(Budget),
}
