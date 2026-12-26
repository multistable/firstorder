// SPDX-License-Identifier: Apache-2.0
//! Laws 23 and 24: a turn's share of every budget above it, which level holds a turn back, and the allowance of a lost attempt.

use std::num::NonZeroU64;

use firstorder_flow_domain::{Balance, Balances, Level, Share, allowance, share};
use proptest::prelude::*;
use wire::flow::UsdMicros;
use wire::policy::{LeastToStart, Limits, TurnLimits};

/// Returns `n` millionths of a US dollar.
fn micros(n: u64) -> UsdMicros {
    UsdMicros::new(n).unwrap()
}

/// Returns `n` US dollars.
fn dollars(n: u64) -> UsdMicros {
    micros(n * 1_000_000)
}

/// The least that a turn may start with in these tests: $2, which is not the policy's default, so that a share judged by any number but the policy's is found.
fn least() -> UsdMicros {
    dollars(2)
}

/// Returns the policy's limits in these tests, which say that least.
fn limits() -> Limits {
    Limits {
        turn: TurnLimits {
            least: LeastToStart::new(least()).unwrap(),
        },
    }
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

/// Returns `level`'s figures in `balances`, read from its field, or none where it has no limit.
fn figures_of(balances: &Balances, level: Level) -> Option<&Balance> {
    match level {
        Level::Organisation => balances.organisation.as_ref(),
        Level::Board => balances.board.as_ref(),
        Level::Channel => balances.channel.as_ref(),
        Level::Project => balances.project.as_ref(),
        Level::Card => Some(&balances.card),
    }
}

/// Returns `balances` with `level`'s figures set to `to`; the card's stays where `to` is none, since a card's budget always has a limit.
fn with(balances: Balances, level: Level, to: Option<Balance>) -> Balances {
    let mut changed = balances;
    match level {
        Level::Organisation => changed.organisation = to,
        Level::Board => changed.board = to,
        Level::Channel => changed.channel = to,
        Level::Project => changed.project = to,
        Level::Card => {
            if let Some(card) = to {
                changed.card = card;
            }
        }
    }
    changed
}

/// Returns `balances` after a turn given `amount` begins under every budget: each budget that has a limit counts it as promised and as one more turn under way.
fn promised(balances: Balances, amount: UsdMicros) -> Balances {
    Level::ALL.into_iter().fold(balances, |sum, level| {
        let grown = figures_of(&sum, level).map(|balance| Balance {
            promised: balance.promised.saturating_add(amount),
            under_way: balance.under_way + 1,
            ..*balance
        });
        with(sum, level, grown)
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

/// Any of the five levels.
fn level() -> impl Strategy<Value = Level> {
    prop::sample::select(Level::ALL.to_vec())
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

    assert_eq!(
        share(&only_the_card(card), &limits()),
        Share::Of(dollars(50))
    );
    assert_eq!(share(&board(3_000), &limits()), Share::Of(dollars(10)));
    assert_eq!(share(&board(4_000), &limits()), Share::Of(dollars(50)));
}

/// Where several levels hold a turn back, at its budget is named before promised out, and within each the widest level first.
///
/// Scenario: a turn's organisation and card are each at their budget; then its card at its budget and its board promised out; then its channel and project promised out; then its project alone promised out. A level at its budget has less than $2 left of its budget; one promised out has $10 left, all promised to one turn.
///
/// Expected behavior:
/// - the organisation is named at its budget, before the card;
/// - the card is named at its budget, before the board promised out;
/// - the channel is named promised out, before the project;
/// - the project is named promised out, as the one level that holds the turn back.
#[test]
fn at_its_budget_is_named_before_promised_out_and_the_widest_level_first() {
    let at = Balance {
        limit: dollars(10),
        spent: micros(8_000_001),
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
        share(&both, &limits()),
        Share::AtItsBudget(Level::Organisation)
    );
    assert_eq!(
        share(&card_and_board, &limits()),
        Share::AtItsBudget(Level::Card)
    );
    assert_eq!(
        share(&channel_and_project, &limits()),
        Share::PromisedOut(Level::Channel)
    );
    assert_eq!(
        share(&project, &limits()),
        Share::PromisedOut(Level::Project)
    );
}

/// Of any two levels that hold a turn back in the same way, the wider is named: the organisation's, then the board's, the channel's, the project's and the card's, as the page orders them.
///
/// Scenario: for each pair of the five levels, in the page's order, the two are at their budget, every other level's budget being free; then the two are promised out, every other being free. A level at its budget has less than $2 left of its budget; one promised out has $10 left, all promised to one turn; a free one has $1,000 left and nothing promised.
///
/// Expected behavior:
/// - for each of the ten pairs, the wider level of the two is named at its budget;
/// - for each of the ten pairs, the wider level of the two is named promised out.
#[test]
fn of_two_levels_that_hold_a_turn_back_the_wider_is_named() {
    let widest_first = [
        Level::Organisation,
        Level::Board,
        Level::Channel,
        Level::Project,
        Level::Card,
    ];
    let at = Balance {
        limit: dollars(10),
        spent: micros(8_000_001),
        promised: dollars(0),
        under_way: 0,
    };
    let out = balance(10, 0, 10, 1);
    let free = balance(1_000, 0, 0, 0);
    let both = |wider, narrower, holding| {
        let one = with(only_the_card(free), wider, Some(holding));
        with(one, narrower, Some(holding))
    };

    for (i, wider) in widest_first.iter().enumerate() {
        for narrower in widest_first.iter().skip(i + 1) {
            assert_eq!(
                share(&both(*wider, *narrower, at), &limits()),
                Share::AtItsBudget(*wider),
                "{wider:?} and {narrower:?} at their budget"
            );
            assert_eq!(
                share(&both(*wider, *narrower, out), &limits()),
                Share::PromisedOut(*wider),
                "{wider:?} and {narrower:?} promised out"
            );
        }
    }
}

/// A level whose budget has less left than the least that the policy says is at its budget, and one whose budget has the least left is not.
///
/// Scenario: under a policy whose least is $2, a card's budget of $150, with nothing promised, has $148.000001 spent, then $148 spent.
///
/// Expected behavior:
/// - with $1.999999 left, the card is at its budget;
/// - with $2 left, the turn's share is $2.
#[test]
fn a_level_is_at_its_budget_where_less_than_the_least_is_left() {
    let card = |spent| Balance {
        limit: dollars(150),
        spent: micros(spent),
        promised: dollars(0),
        under_way: 0,
    };

    assert_eq!(
        share(&only_the_card(card(148_000_001)), &limits()),
        Share::AtItsBudget(Level::Card)
    );
    assert_eq!(
        share(&only_the_card(card(148_000_000)), &limits()),
        Share::Of(dollars(2))
    );
}

/// A level whose part for one more turn is under the least that the policy says is promised out, and one whose part is the least gives that part as the share.
///
/// Scenario: under a policy whose least is $2, a card's budget of $10, with nothing spent, has $6 promised to one turn under way; then $6.000002 promised.
///
/// Expected behavior:
/// - with $6 promised, the part is ($10 − $6) ÷ 2, $2, and the turn's share is $2;
/// - with $6.000002 promised, the part is $1.999999, and the card is promised out, not at its budget, since $10 is left.
#[test]
fn a_level_is_promised_out_where_its_part_is_less_than_the_least() {
    let card = |promised| Balance {
        limit: dollars(10),
        spent: dollars(0),
        promised: micros(promised),
        under_way: 1,
    };

    assert_eq!(
        share(&only_the_card(card(6_000_000)), &limits()),
        Share::Of(dollars(2))
    );
    assert_eq!(
        share(&only_the_card(card(6_000_002)), &limits()),
        Share::PromisedOut(Level::Card)
    );
}

/// A turn whose part is just over the least that the policy says starts, and its share is that part, not the least.
///
/// Scenario: under a policy whose least is $2, a card's budget of $150, with nothing promised, has $147.999999 spent; then one of $10, with nothing spent, has $5.999998 promised to one turn under way.
///
/// Expected behavior:
/// - with $2.000001 left, the turn's share is $2.000001;
/// - with a part of ($10 − $5.999998) ÷ 2, the turn's share is $2.000001.
#[test]
fn a_part_just_over_the_least_is_given_as_the_share() {
    let left = Balance {
        limit: dollars(150),
        spent: micros(147_999_999),
        promised: dollars(0),
        under_way: 0,
    };
    let part = Balance {
        limit: dollars(10),
        spent: dollars(0),
        promised: micros(5_999_998),
        under_way: 1,
    };

    assert_eq!(
        share(&only_the_card(left), &limits()),
        Share::Of(micros(2_000_001))
    );
    assert_eq!(
        share(&only_the_card(part), &limits()),
        Share::Of(micros(2_000_001))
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
            let Share::Of(amount) = share(&now, &limits()) else { break };
            given = given.saturating_add(amount);
            now = promised(now, amount);
        }
        for level in Level::ALL {
            if let Some(balance) = figures_of(&start, level) {
                let free = left_of(balance).saturating_sub(balance.promised);
                prop_assert!(given <= free, "{given:?} given past {free:?} free at {level:?}");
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
        if let Share::Of(amount) = share(&balances, &limits()) {
            for level in Level::ALL {
                if let Some(balance) = figures_of(&balances, level) {
                    prop_assert!(amount <= left_of(balance), "{amount:?} passes what is left at {level:?}");
                }
            }
        }
    }

    /// A budget with no limit never holds a turn back, and its level is never named.
    ///
    /// Scenario: a turn is judged under any figures of its budgets, some of which have no limit.
    ///
    /// Expected behavior:
    /// - a level that the answer names has a budget with a limit;
    /// - where it is given a share, the share is the part of a budget that has a limit, and no such budget's part is smaller.
    #[test]
    fn a_budget_with_no_limit_never_binds_and_is_never_named(balances in balances()) {
        let parts: Vec<UsdMicros> = Level::ALL
            .into_iter()
            .filter_map(|level| figures_of(&balances, level).map(part_of))
            .collect();
        match share(&balances, &limits()) {
            Share::Of(amount) => {
                prop_assert!(parts.contains(&amount), "{amount:?} is no limited budget's part");
                prop_assert!(parts.iter().all(|part| amount <= *part), "{amount:?} passes a limited budget's part");
            }
            Share::AtItsBudget(level) | Share::PromisedOut(level) => {
                prop_assert!(figures_of(&balances, level).is_some(), "{level:?} has no limit and is named");
            }
        }
    }

    /// One more turn under way at any level never raises a share.
    ///
    /// Scenario: a turn is judged under any figures of its budgets, then again with one more turn under way at any one level whose budget has a limit.
    ///
    /// Expected behavior:
    /// - where the first is held back, the second is too;
    /// - where the first is given a share, the second is given no more, or is held back.
    #[test]
    fn one_more_turn_under_way_never_raises_a_share(balances in balances(), at in level()) {
        let more = figures_of(&balances, at).map(|balance| Balance { under_way: balance.under_way + 1, ..*balance });
        let after = share(&with(balances, at, more), &limits());
        match (share(&balances, &limits()), after) {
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

    /// A level is at its budget exactly where what is left of its budget is under the least that a turn may start with, whatever is promised.
    ///
    /// Scenario: a turn is judged under any figures of its budgets, then again with anything promised at any one level whose budget has a limit.
    ///
    /// Expected behavior:
    /// - the answer is at its budget where, and only where, some level whose budget has a limit has less than the least left, and it names the widest such;
    /// - what is promised does not change whether, or which, level is at its budget.
    #[test]
    fn a_level_is_at_its_budget_exactly_where_less_than_the_least_is_left(
        balances in balances(),
        at in level(),
        promised in 0..=2_000_000_000_u64,
    ) {
        let short = Level::ALL
            .into_iter()
            .find(|level| figures_of(&balances, *level).is_some_and(|balance| left_of(balance) < least()));
        let named = |answer| match answer {
            Share::AtItsBudget(level) => Some(level),
            Share::Of(_) | Share::PromisedOut(_) => None,
        };
        let other = figures_of(&balances, at).map(|balance| Balance { promised: micros(promised), ..*balance });
        prop_assert_eq!(named(share(&balances, &limits())), short);
        prop_assert_eq!(named(share(&with(balances, at, other), &limits())), short);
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
