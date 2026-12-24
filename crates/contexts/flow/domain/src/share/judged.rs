// SPDX-License-Identifier: Apache-2.0
//! The share that a turn is given, from what each budget above it stands at.

use std::num::NonZeroU64;

use wire::flow::UsdMicros;

use super::{Balance, Balances, Budget, Share};

impl Balance {
    /// Returns what is left of the budget: its limit less what was spent, or nothing where the spend reached it.
    #[must_use]
    pub const fn left(&self) -> UsdMicros {
        self.limit.saturating_sub(self.spent)
    }

    /// Returns one more turn's part of the budget: what is left, less what is promised, divided by the turns under way and one, rounded down.
    #[must_use]
    pub fn part(&self) -> UsdMicros {
        let turns = NonZeroU64::MIN.saturating_add(u64::from(self.under_way));
        self.left().saturating_sub(self.promised).scaled(1, turns)
    }
}

/// Returns the share of a turn under `balances`, where `least` is the least that a turn may start with.
///
/// A budget with no limit never holds the turn back and is never named. Where some budget is at its budget, what is left of it under `least` whatever is promised, the widest such is named. Else, where some budget's part for one more turn is under `least`, the widest such is named, promised out. Else the turn's share is the smallest of the budgets' parts. So at its budget is named before promised out, and within each the widest budget first, the order of [`Budget::ALL`], so that one cause is named once for every card that it holds.
#[must_use]
pub fn share(balances: &Balances, least: UsdMicros) -> Share {
    let limited = || {
        Budget::ALL
            .into_iter()
            .filter_map(|budget| balances.of(budget).map(|balance| (budget, balance)))
    };
    if let Some((budget, _)) = limited().find(|(_, balance)| balance.left() < least) {
        return Share::AtItsBudget(budget);
    }
    if let Some((budget, _)) = limited().find(|(_, balance)| balance.part() < least) {
        return Share::PromisedOut(budget);
    }
    Share::Of(
        limited()
            .map(|(_, balance)| balance.part())
            .fold(balances.card.part(), UsdMicros::min),
    )
}
