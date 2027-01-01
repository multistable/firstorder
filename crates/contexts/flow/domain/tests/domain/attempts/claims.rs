// SPDX-License-Identifier: Apache-2.0
//! Law 44: what a `claim` of a pool makes of its attempts and of the offers (of an attempt) that it finds, each case by example here, and over any order of what happens in `any_order`.

mod any_order;

use firstorder_flow_domain::{
    Attempt, ClaimedAttempt, GoneAttempt, JudgedClaim, KeptAttempt, Listing, Pause, Slots,
    free_slots, judge_claim,
};
use wire::Open;
use wire::access::Kind;
use wire::board::{ActorId, CardId};
use wire::flow::{AttemptRef, Loss};

use crate::fixtures::{at, attempt, seq, turn};

/// Returns the attempt `a` of the turn `n` of the card numbered `card`.
fn named(card: u8, n: u32, a: u32) -> AttemptRef {
    AttemptRef {
        card: CardId::numbered(card.into()),
        turn: turn(n),
        attempt: attempt(a),
    }
}

/// Why a claimed attempt is to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    /// Nothing asked it to.
    No,
    /// Its turn was stopped.
    Stopped,
    /// Its claim lapsed.
    Lapsed,
}

/// Returns the claimed attempt `attempt` of a session of `kind`, asked to go as `asked` says and listed as `listing` says.
fn claimed(
    attempt: AttemptRef,
    kind: Open<Kind>,
    asked: Asked,
    listing: Listing,
) -> ClaimedAttempt {
    let (is, stopped) = match asked {
        Asked::No => (Attempt::Claimed, None),
        Asked::Stopped => (Attempt::Leaving, Some(at(0))),
        Asked::Lapsed => (Attempt::Leaving, None),
    };
    ClaimedAttempt {
        kept: KeptAttempt {
            attempt,
            is,
            heard: Some(at(0)),
            stopped,
            spent: None,
        },
        kind,
        listing,
    }
}

/// Returns a pause that stands since noon.
fn paused() -> Pause {
    Pause {
        since: at(0),
        by: ActorId::numbered(1),
        why: Some("The bill is being read.".to_owned()),
        line: seq(40),
    }
}

/// Returns the eight claimed attempts that a claim is judged with, one a card: of the cards 1 to 4, which nothing asked to go, the first two are not listed; of the cards 5 and 6, whose claims lapsed, and 7 and 8, whose turns were stopped, the second of each two is not.
fn eight() -> Vec<ClaimedAttempt> {
    use Asked::{Lapsed, No, Stopped};
    use Listing::{Listed, Unlisted};
    [
        (1, No, Unlisted),
        (2, No, Unlisted),
        (3, No, Listed),
        (4, No, Listed),
        (5, Lapsed, Listed),
        (6, Lapsed, Unlisted),
        (7, Stopped, Listed),
        (8, Stopped, Unlisted),
    ]
    .into_iter()
    .map(|(card, asked, listing)| claimed(named(card, 1, 1), Kind::Build.into(), asked, listing))
    .collect()
}

/// The slots that a claim finds free are, of each kind, those that no claimed attempt takes, whatever became of it; and none is free for a call that names nothing.
///
/// Scenario: a pool of 3 slots of a build and 2 of an investigation claimed one build that nothing asked to go, one that is leaving, one investigation, and one attempt of a kind that this program does not know. A call names one of them, one names none, since the pool holds none, and one names nothing, since the pool could not be read. Then a pool of 1 and 0, which holds the same, is asked.
///
/// Expected behavior:
/// - 1 slot of a build and 1 of an investigation are free for each of the first two calls;
/// - none is for the third;
/// - none is where more are claimed than the pool has slots.
#[test]
fn a_claim_finds_the_slots_that_no_claimed_attempt_takes() {
    let other = Open::Unknown("a-newer-kind".into());
    let held = [
        (1, Kind::Build.into(), Asked::No),
        (2, Kind::Build.into(), Asked::Stopped),
        (3, Kind::Investigate.into(), Asked::Lapsed),
        (4, other, Asked::No),
    ]
    .map(|(card, kind, asked)| claimed(named(card, 1, 1), kind, asked, Listing::Listed));
    let slots = |build, investigate| Slots { build, investigate };

    let one = [named(1, 1, 1)];
    let free =
        [Some(one.as_slice()), Some(&[]), None].map(|all| free_slots(slots(3, 2), &held, all));
    let full = free_slots(slots(1, 0), &held, Some(&one));

    assert_eq!(free, [slots(1, 1), slots(1, 1), slots(0, 0)]);
    assert_eq!(full, slots(0, 0));
}

/// A claim that names what its pool holds moves each claimed attempt as the table of an attempt says, asks for the removal of what is leaving and of what the pool has no longer, and claims each offer (of an attempt) that it finds; while a pause stands it hands nothing out, and is judged alike in all else.
///
/// Scenario: a pool claimed eight attempts, one a card, of which each of four pairs is as the other, but that one of the pair is named by the call: two that no call listed, two listed, two whose claims lapsed and two whose turns were stopped. The call names those of the cards 2, 4, 5 and 7, the attempt 2 of the card 1's turn, and one of the card 9, and finds the card 10's offered. It is judged with no pause, and with one.
///
/// Expected behavior:
/// - the card 10's is claimed, and the card 1's is handed out again, but neither while the pause stands;
/// - each of the four claimed attempts that are named is listed;
/// - the card 7's is to be removed as stopped, and after it the two that the pool did not claim; and the card 5's as lapsed;
/// - the card 3's is gone, vanished, the card 6's, lapsed, and the card 8's, stopped, with no loss.
#[test]
fn a_claim_that_names_what_its_pool_holds_moves_each_attempt_as_its_table_says() {
    let names = [
        named(9, 1, 1),
        named(7, 1, 1),
        named(5, 1, 1),
        named(4, 1, 1),
        named(2, 1, 1),
        named(1, 1, 2),
    ];
    let judged = |pause: Option<&Pause>| {
        let offered = vec![named(10, 1, 1)];
        judge_claim(&eight(), offered, Some(&names), pause)
    };

    let open = judged(None);
    let under_a_pause = judged(Some(&paused()));

    let gone = |card, how| GoneAttempt {
        attempt: named(card, 1, 1),
        how,
    };
    let expected = JudgedClaim {
        claimed: vec![named(10, 1, 1)],
        again: vec![named(1, 1, 1)],
        listed: [2, 4, 5, 7].map(|card| named(card, 1, 1)).to_vec(),
        stopped: vec![named(7, 1, 1), named(1, 1, 2), named(9, 1, 1)],
        lapsed: vec![named(5, 1, 1)],
        gone: vec![
            gone(3, Some(Loss::Vanished)),
            gone(6, Some(Loss::Lapsed)),
            gone(8, None),
        ],
    };
    assert_eq!(open, expected);
    assert_eq!(
        under_a_pause,
        JudgedClaim {
            claimed: vec![],
            again: vec![],
            ..expected
        }
    );
}

/// Of a claim whose runner (of a pool) could not read what its pool holds, no attempt moves and none is listed; what is leaving is to be removed all the same.
///
/// Scenario: the same pool's call names nothing, since the pool could not be read.
///
/// Expected behavior:
/// - the cards 7's and 8's attempts are to be removed as stopped, and the cards 5's and 6's as lapsed, listed or not;
/// - nothing is handed out, listed or gone.
#[test]
fn a_claim_that_could_not_read_its_pool_moves_nothing_and_answers_what_is_to_go() {
    let judged = judge_claim(&eight(), vec![], None, None);

    let both = |cards: [u8; 2]| cards.map(|card| named(card, 1, 1)).to_vec();
    assert_eq!(
        judged,
        JudgedClaim {
            stopped: both([7, 8]),
            lapsed: both([5, 6]),
            ..JudgedClaim::default()
        }
    );
}
