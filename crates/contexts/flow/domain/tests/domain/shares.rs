// SPDX-License-Identifier: Apache-2.0
//! Laws 23 and 24: a turn's share of every budget above it, which budget holds a turn back, and the allowance of a lost attempt.

use std::num::NonZeroU64;

use firstorder_flow_domain::{Balance, Balances, Budget, Share, allowance, share};
use proptest::prelude::*;
use wire::flow::UsdMicros;

/// Returns `n` millionths of a US dollar.
fn micros(n: u64) -> UsdMicros {
    UsdMicros::new(n).unwrap()
}

/// Returns `n` US dollars.
fn dollars(n: u64) -> UsdMicros {
    micros(n * 1_000_000)
}

/// The least that a turn may start with in these tests: $1, the policy's default.
fn least() -> UsdMicros {
    dollars(1)
}

/// Returns a budget's figures: its limit, what was spent and what is promised, in dollars, and its turns under way.
fn balance(limit: u64, spent: u64, promised: u64, under_way: u32) -> Balance {
    Balance {
        limit: dollars(limit),
        spent: dollars(spent),
        promised: dollars(promised),
        under_way,
    }
}

/// Returns the figures of a turn's budgets where only its card's has a limit, as `card` says.
fn only_the_card(card: Balance) -> Balances {
    Balances {
        organisation: None,
        board: None,
        channel: None,
        project: None,
        card,
    }
}

/// Returns `budget`'s figures in `balances`, read from its field, or none where it has no limit.
fn figures_of(balances: &Balances, budget: Budget) -> Option<&Balance> {
    match budget {
        Budget::Organisation => balances.organisation.as_ref(),
        Budget::Board => balances.board.as_ref(),
        Budget::Channel => balances.channel.as_ref(),
        Budget::Project => balances.project.as_ref(),
        Budget::Card => Some(&balances.card),
    }
}

/// Returns `balances` with `budget`'s figures set to `to`; the card's stays where `to` is none, since a card's budget always has a limit.
fn with(balances: Balances, budget: Budget, to: Option<Balance>) -> Balances {
    let mut changed = balances;
    match budget {
        Budget::Organisation => changed.organisation = to,
        Budget::Board => changed.board = to,
        Budget::Channel => changed.channel = to,
        Budget::Project => changed.project = to,
        Budget::Card => {
            if let Some(card) = to {
                changed.card = card;
            }
        }
    }
    changed
}

/// Returns `balances` after a turn given `amount` begins under every budget: each budget that has a limit counts it as promised and as one more turn under way.
fn promised(balances: Balances, amount: UsdMicros) -> Balances {
    Budget::ALL.into_iter().fold(balances, |sum, budget| {
        let grown = figures_of(&sum, budget).map(|balance| Balance {
            promised: balance.promised.saturating_add(amount),
            under_way: balance.under_way + 1,
            ..*balance
        });
        with(sum, budget, grown)
    })
}

/// Returns what is left of a budget, as the page states it: its limit less what was spent, or nothing.
fn left_of(balance: &Balance) -> UsdMicros {
    balance.limit.saturating_sub(balance.spent)
}

/// Returns one more turn's part of a budget, as the page states it: what is left less what is promised, divided by the turns under way and one, rounded down.
fn part_of(balance: &Balance) -> UsdMicros {
    let turns = NonZeroU64::new(u64::from(balance.under_way) + 1).unwrap();
    left_of(balance)
        .saturating_sub(balance.promised)
        .scaled(1, turns)
}

/// A budget's figures: amounts up to $2,000, in millionths, and up to 20 turns under way; nothing promised and no turn under way, each half of the time.
fn figures() -> impl Strategy<Value = Balance> {
    (
        0..=2_000_000_000_u64,
        0..=2_000_000_000_u64,
        prop_oneof![Just(0), 0..=2_000_000_000_u64],
        prop_oneof![Just(0), 0..=20_u32],
    )
        .prop_map(|(limit, spent, promised, under_way)| Balance {
            limit: micros(limit),
            spent: micros(spent),
            promised: micros(promised),
            under_way,
        })
}

/// The figures of the five budgets above a turn, each but the card's with no limit a time in three.
fn balances() -> impl Strategy<Value = Balances> {
    let maybe = || prop::option::weighted(2.0 / 3.0, figures());
    (maybe(), maybe(), maybe(), maybe(), figures()).prop_map(
        |(organisation, board, channel, project, card)| Balances {
            organisation,
            board,
            channel,
            project,
            card,
        },
    )
}

/// Any of the five budgets.
fn budget() -> impl Strategy<Value = Budget> {
    prop::sample::select(Budget::ALL.to_vec())
}

/// A turn's share is what is left of each budget less what is promised there, divided by its turns under way and one, at the smallest budget.
///
/// Scenario: a card's budget of $150 has $30 spent and $20 promised to one turn; its board's month of $3,000 has $2,990 spent; then the board's limit is raised to $4,000.
///
/// Expected behavior:
/// - the card alone gives a share of $50, ($150 − $30 − $20) ÷ 2;
/// - with the board, whose $10 left is the smaller part, the share is $10;
/// - with the board raised, the card's $50 is the smaller part again.
#[test]
fn a_share_is_the_smallest_part_of_what_is_left_less_what_is_promised() {
    let card = balance(150, 30, 20, 1);
    let board = |limit| Balances {
        board: Some(balance(limit, 2_990, 0, 0)),
        ..only_the_card(card)
    };

    assert_eq!(share(&only_the_card(card), least()), Share::Of(dollars(50)));
    assert_eq!(share(&board(3_000), least()), Share::Of(dollars(10)));
    assert_eq!(share(&board(4_000), least()), Share::Of(dollars(50)));
}

/// Where several budgets hold a turn back, at its budget is named before promised out, and within each the widest budget first.
///
/// Scenario: a turn's organisation and card are each at their budget; then its card at its budget and its board promised out; then its channel and project promised out; then its project alone promised out. A budget at its budget has less than $1 left; one promised out has $10 left, all promised to one turn.
///
/// Expected behavior:
/// - the organisation is named at its budget, before the card;
/// - the card is named at its budget, before the board promised out;
/// - the channel is named promised out, before the project;
/// - the project is named promised out, as the one budget that holds the turn back.
#[test]
fn at_its_budget_is_named_before_promised_out_and_the_widest_budget_first() {
    let at = Balance {
        limit: dollars(10),
        spent: micros(9_000_001),
        promised: dollars(0),
        under_way: 0,
    };
    let out = balance(10, 0, 10, 1);
    let free = balance(1_000, 0, 0, 0);

    let both = Balances {
        organisation: Some(at),
        ..only_the_card(at)
    };
    let card_and_board = Balances {
        board: Some(out),
        ..only_the_card(at)
    };
    let channel_and_project = Balances {
        channel: Some(out),
        project: Some(out),
        ..only_the_card(free)
    };
    let project = Balances {
        organisation: Some(free),
        project: Some(out),
        ..only_the_card(free)
    };

    assert_eq!(
        share(&both, least()),
        Share::AtItsBudget(Budget::Organisation)
    );
    assert_eq!(
        share(&card_and_board, least()),
        Share::AtItsBudget(Budget::Card)
    );
    assert_eq!(
        share(&channel_and_project, least()),
        Share::PromisedOut(Budget::Channel)
    );
    assert_eq!(
        share(&project, least()),
        Share::PromisedOut(Budget::Project)
    );
}

/// A budget with less than the least left is at its budget, and one with the least left is not.
///
/// Scenario: a card's budget of $150, with nothing promised, has $149.000001 spent, then $149 spent.
///
/// Expected behavior:
/// - with $0.999999 left, the card is at its budget;
/// - with $1 left, the turn's share is $1.
#[test]
fn a_budget_is_at_its_budget_where_less_than_the_least_is_left() {
    let card = |spent| Balance {
        limit: dollars(150),
        spent: micros(spent),
        promised: dollars(0),
        under_way: 0,
    };

    assert_eq!(
        share(&only_the_card(card(149_000_001)), least()),
        Share::AtItsBudget(Budget::Card)
    );
    assert_eq!(
        share(&only_the_card(card(149_000_000)), least()),
        Share::Of(dollars(1))
    );
}

/// A lost attempt's allowance is its own rate of spend over the time since its last report, and no more than what was left of its share.
///
/// Scenario: an attempt had spent $3 over 600 seconds at its last report, with $10 of its share left, and is lost 300 seconds later; then 3,000 seconds later; then one that never reported, spent nothing over no time, is lost 300 seconds after its start; then one that reported $2 spent over no time, 300 seconds later.
///
/// Expected behavior:
/// - 300 seconds later its allowance is $1.50, $3 ÷ 600 × 300;
/// - 3,000 seconds later it is $10, what was left of its share, not $15;
/// - the one that never reported has an allowance of nothing, and so has one that reported $2 spent over no time.
#[test]
fn a_lost_attempts_allowance_is_its_rate_over_the_time_unheard_up_to_its_share() {
    assert_eq!(
        allowance(dollars(3), 600, 300, dollars(10)),
        micros(1_500_000)
    );
    assert_eq!(allowance(dollars(3), 600, 3_000, dollars(10)), dollars(10));
    assert_eq!(allowance(dollars(0), 0, 300, dollars(10)), dollars(0));
    assert_eq!(allowance(dollars(2), 0, 300, dollars(10)), dollars(0));
}

proptest! {
    /// Money is never promised twice.
    ///
    /// Scenario: under any figures of a turn's budgets, up to 12 turns are offered one after another, each given its share and counted as promised and under way at every budget before the next is judged, until one is held back.
    ///
    /// Expected behavior:
    /// - at each budget that has a limit, the shares given never sum past what was left there less what was promised there at the start.
    #[test]
    fn money_is_never_promised_twice(start in balances(), turns in 1..=12_usize) {
        let mut now = start;
        let mut given = UsdMicros::default();
        for _ in 0..turns {
            let Share::Of(amount) = share(&now, least()) else { break };
            given = given.saturating_add(amount);
            now = promised(now, amount);
        }
        for budget in Budget::ALL {
            if let Some(balance) = figures_of(&start, budget) {
                let free = left_of(balance).saturating_sub(balance.promised);
                prop_assert!(given <= free, "{given:?} given past {free:?} free at {budget:?}");
            }
        }
    }

    /// A share never passes what is left at any budget above the turn.
    ///
    /// Scenario: a turn is given a share under any figures of its budgets.
    ///
    /// Expected behavior:
    /// - where it is given a share, the share is no more than what is left at each budget that has a limit.
    #[test]
    fn a_share_never_passes_what_is_left_at_any_budget(balances in balances()) {
        if let Share::Of(amount) = share(&balances, least()) {
            for budget in Budget::ALL {
                if let Some(balance) = figures_of(&balances, budget) {
                    prop_assert!(amount <= left_of(balance), "{amount:?} passes what is left at {budget:?}");
                }
            }
        }
    }

    /// A budget with no limit never holds a turn back and is never named.
    ///
    /// Scenario: a turn is judged under any figures of its budgets, some of which have no limit.
    ///
    /// Expected behavior:
    /// - a budget that the answer names has a limit;
    /// - where it is given a share, the share is the part of a budget that has a limit, and no such budget's part is smaller.
    #[test]
    fn a_budget_with_no_limit_never_binds_and_is_never_named(balances in balances()) {
        let parts: Vec<UsdMicros> = Budget::ALL
            .into_iter()
            .filter_map(|budget| figures_of(&balances, budget).map(part_of))
            .collect();
        match share(&balances, least()) {
            Share::Of(amount) => {
                prop_assert!(parts.contains(&amount), "{amount:?} is no limited budget's part");
                prop_assert!(parts.iter().all(|part| amount <= *part), "{amount:?} passes a limited budget's part");
            }
            Share::AtItsBudget(budget) | Share::PromisedOut(budget) => {
                prop_assert!(figures_of(&balances, budget).is_some(), "{budget:?} has no limit and is named");
            }
        }
    }

    /// One more turn under way at any budget never raises a share.
    ///
    /// Scenario: a turn is judged under any figures of its budgets, then again with one more turn under way at any one budget that has a limit.
    ///
    /// Expected behavior:
    /// - where the first is held back, the second is too;
    /// - where the first is given a share, the second is given no more, or is held back.
    #[test]
    fn one_more_turn_under_way_never_raises_a_share(balances in balances(), at in budget()) {
        let more = figures_of(&balances, at).map(|balance| Balance { under_way: balance.under_way + 1, ..*balance });
        let after = share(&with(balances, at, more), least());
        match (share(&balances, least()), after) {
            (Share::Of(before), Share::Of(now)) => prop_assert!(now <= before, "{now:?} raised from {before:?} at {at:?}"),
            (
                Share::Of(_) | Share::AtItsBudget(_) | Share::PromisedOut(_),
                Share::AtItsBudget(_) | Share::PromisedOut(_),
            ) => {}
            (Share::AtItsBudget(_) | Share::PromisedOut(_), Share::Of(now)) => {
                prop_assert!(false, "a turn held back is given {now:?} with one more turn under way at {at:?}");
            }
        }
    }

    /// A budget is at its budget exactly where what is left of it is under the least that a turn may start with, whatever is promised.
    ///
    /// Scenario: a turn is judged under any figures of its budgets, then again with anything promised at any one budget that has a limit.
    ///
    /// Expected behavior:
    /// - the answer is at its budget where, and only where, some budget that has a limit has less than the least left, and it names the widest such;
    /// - what is promised does not change whether, or which, budget is at its budget.
    #[test]
    fn a_budget_is_at_its_budget_exactly_where_less_than_the_least_is_left(
        balances in balances(),
        at in budget(),
        promised in 0..=2_000_000_000_u64,
    ) {
        let short = Budget::ALL
            .into_iter()
            .find(|budget| figures_of(&balances, *budget).is_some_and(|balance| left_of(balance) < least()));
        let named = |answer| match answer {
            Share::AtItsBudget(budget) => Some(budget),
            Share::Of(_) | Share::PromisedOut(_) => None,
        };
        let other = figures_of(&balances, at).map(|balance| Balance { promised: micros(promised), ..*balance });
        prop_assert_eq!(named(share(&balances, least())), short);
        prop_assert_eq!(named(share(&with(balances, at, other), least())), short);
    }

    /// A lost attempt's allowance never passes what was left of its share.
    ///
    /// Scenario: an attempt had spent any amount over any time at its last report, with any amount of its share left, and is lost any time later.
    ///
    /// Expected behavior:
    /// - its allowance is no more than what was left of its share;
    /// - it is its rate over the time since, rounded down, wherever that is less.
    #[test]
    fn a_lost_attempts_allowance_never_passes_what_was_left_of_its_share(
        spent in 0..=2_000_000_000_u64,
        ran in 1..=86_400_u64,
        unheard in 0..=86_400_u64,
        left in 0..=2_000_000_000_u64,
    ) {
        let counted = allowance(micros(spent), ran, unheard, micros(left));
        let rate = micros(u64::try_from(u128::from(spent) * u128::from(unheard) / u128::from(ran)).unwrap_or(u64::MAX).min(9_007_199_254_740_991));
        prop_assert!(counted <= micros(left), "{counted:?} passes {left} left");
        prop_assert_eq!(counted, rate.min(micros(left)));
    }
}
