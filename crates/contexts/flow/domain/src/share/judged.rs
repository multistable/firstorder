// SPDX-License-Identifier: Apache-2.0
//! The share that a turn is given, from what each budget above it stands at.

use std::num::NonZeroU64;

use wire::flow::UsdMicros;
use wire::policy::Limits;

use super::{Balance, Balances, Level, Share};

impl Balance {
    /// Returns what is left of the budget: its limit less what was spent, or nothing where the spend reached it.
    #[must_use]
    const fn left(&self) -> UsdMicros {
        self.limit.saturating_sub(self.spent)
    }

    /// Returns one more turn's part of the budget: what is left, less what is promised, divided by the turns under way and one, rounded down.
    #[must_use]
    fn part(&self) -> UsdMicros {
        let turns = NonZeroU64::MIN.saturating_add(u64::from(self.under_way));
        self.left().saturating_sub(self.promised).scaled(1, turns)
    }
}

/// Returns the share of a turn under `balances`, judged by the least that a turn may start with, which the policy's `limits` say.
///
/// A budget with no limit never holds the turn back, and its level is never named. Where some level is at its budget, what is left of its budget under the least whatever is promised, the widest such is named. Else, where some budget's part for one more turn is under the least, the widest such level is named, promised out. Else the turn's share is the smallest of the budgets' parts. So at its budget is named before promised out, and within each the widest level first, the order of [`Level::ALL`], so that one cause is named once for every card that it holds.
#[must_use]
pub fn share(balances: &Balances, limits: &Limits) -> Share {
    let least = limits.turn.least.get();
    let limited = || {
        Level::ALL
            .into_iter()
            .filter_map(|level| balances.of(level).map(|balance| (level, balance)))
    };
    if let Some((level, _)) = limited().find(|(_, balance)| balance.left() < least) {
        return Share::AtItsBudget(level);
    }
    if let Some((level, _)) = limited().find(|(_, balance)| balance.part() < least) {
        return Share::PromisedOut(level);
    }
    Share::Of(
        limited()
            .map(|(_, balance)| balance.part())
            .fold(balances.card.part(), UsdMicros::min),
    )
}
