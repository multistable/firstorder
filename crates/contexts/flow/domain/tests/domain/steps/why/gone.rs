// SPDX-License-Identifier: Apache-2.0
//! What is told of a card that waits for an attempt of its to be gone: whether an admin has to look at the attempt's pool, or the program goes on by itself, and whether anybody has heard of the attempt since its claim lapsed.

use firstorder_flow_domain::{Attempt, KeptAttempt};
use wire::access::Kind;
use wire::board::{Role, Via};
use wire::flow::{Ending, Since, StateCode, WaitsOn};

use super::{Card, NOW, building, heard, line, over, time, took};
use crate::fixtures::{Log, at, sample, stopping};

/// What is told of a card that waits: its code, whom it waits on, and since when.
type Told = (StateCode, Option<WaitsOn>, Since);

/// Returns what is told of `card` an hour after noon.
fn told(card: &Card) -> Told {
    let why = card.why().unwrap();
    (why.state.code(), why.state.waits_on(), why.since)
}

/// Returns a card in working with the log `log`, of which the store keeps `attempt`.
fn working(log: Log, attempt: KeptAttempt) -> Card {
    Card::new(log, Role::Working).keeping(attempt)
}

/// Returns the first attempt of the first turn, leaving, last heard of `s` seconds after noon, and stopped at `stopped`, where it is.
fn leaving(s: u32, stopped: Option<u32>) -> KeptAttempt {
    KeptAttempt {
        is: Attempt::Leaving,
        stopped: stopped.map(at),
        ..heard(s)
    }
}

/// Returns `card` with its pool's active runner (of a pool) last heard of at `heard`, or with none active, and its last attempt offered 20 seconds after noon.
fn of_a_pool_heard(card: &Card, heard: Option<u32>) -> Card {
    let mut card = card.clone();
    card.unlogged.offered = Some(at(20));
    card.unlogged.pool.as_mut().unwrap().heard = heard.map(at);
    card
}

/// Returns `card`, whose last attempt's claim lapsed `s` seconds after noon.
fn lapsed(mut card: Card, s: u32) -> Card {
    card.unlogged.lapsed = Some(at(s));
    card
}

/// Returns the cards that an attempt of theirs holds up, each with its code and since when it is so while the attempt's pool calls.
fn held_up() -> Vec<(Card, StateCode, Since)> {
    let asked_to_stop = building().by(Via::Engine, 70, stopping(1, 1));
    let late = over(Kind::Build, Ending::OverDeadline)
        .by(Via::Engine, 31, sample("card.handed_on"))
        .person(60, sample("comment.added"));
    let taken = working(took(building()), heard(NOW - 130)).taken();
    let gone_quiet = StateCode::GoneQuiet;
    vec![
        (
            working(building(), heard(NOW - 900)),
            gone_quiet,
            time(NOW - 900),
        ),
        (
            lapsed(working(building(), leaving(1_000, None)), 1_900),
            gone_quiet,
            time(1_000),
        ),
        (
            lapsed(working(building(), leaving(NOW - 130, None)), 1_900),
            StateCode::Stopping,
            time(1_900),
        ),
        (
            working(building(), leaving(NOW - 130, Some(70))),
            StateCode::Stopping,
            time(70),
        ),
        (
            working(asked_to_stop, leaving(1_000, Some(70))),
            StateCode::Stopping,
            line(70, 4),
        ),
        (taken, StateCode::Stopping, line(70, 4)),
        (
            working(late, heard(NOW - 900)),
            StateCode::LastNotGone,
            line(60, 5),
        ),
    ]
}

/// A card that waits for an attempt of its to be gone waits on an admin once the attempt's pool is offline and nobody has heard of the attempt for as long: what shows it to be gone is a call of its pool that does not name it, a return by its runner (of a pool) or the word of what ran it, and none of them comes. While the pool calls, it waits on the program.
///
/// Scenario: an hour after noon. A build is claimed and was heard of fifteen minutes ago, so that its claim lapses as the engine next looks; one lapsed, and was heard of no more; one lapsed, and was heard of 130 seconds ago; one was asked to go by a stop that only the store has, and one by a stop that the log has too; one's card was taken by a person, so that the turn has to stop; and one, of a turn that ended at its limit, stands while a comment owes the next. Each is asked about where its pool called 119 seconds ago, where it called two minutes ago, and where it has no active runner (of a pool); and once more after two minutes while the organisation is paused.
///
/// Expected behavior:
/// - while the pool calls, the seven are told as gone quiet, twice, as having to stop, four times, and as an agent before that is not known to be gone, each waiting on the program since what is written beside it;
/// - after two minutes, each is told that the place where agents run is offline, since the pool last called, and waits on an admin, whether or not a pause stands; with no active runner (of a pool), since the attempt was offered.
#[test]
fn an_attempt_that_is_waited_out_waits_on_an_admin_once_its_pool_is_offline() {
    let offline = |since| (StateCode::Offline, Some(WaitsOn::Admin), since);

    for (card, code, since) in held_up() {
        let calls = of_a_pool_heard(&card, Some(NOW - 119));
        assert_eq!(told(&calls), (code, Some(WaitsOn::Program), since));
        let silent = of_a_pool_heard(&card, Some(NOW - 120));
        assert_eq!(told(&silent), offline(time(NOW - 120)), "{code:?}");
        let silent = silent.in_a_paused_organisation();
        assert_eq!(told(&silent), offline(time(NOW - 120)), "{code:?}");
        let never = of_a_pool_heard(&card, None);
        assert_eq!(told(&never), offline(time(20)), "{code:?}");
    }
}

/// An attempt that somebody heard of within the last two minutes is never told as one whose pool is offline, whoever heard of it, since what runs it tells of it beside its pool and may be the one that says that it ended: its card waits on the program, as having to stop, or as one whose last agent is not known to be gone.
///
/// Scenario: an hour after noon. A build's claim lapsed, one was asked to go by a stop that only the store has, one's card was taken by a person, and one, of a turn that ended at its limit, stands while a comment owes the next. Each was heard of a minute ago, and then 119 seconds ago, while its pool last called two minutes ago, while it called an hour ago, and while it has no active runner (of a pool); the last is asked about once more in a paused organisation, and each where it was heard of two minutes ago.
///
/// Expected behavior:
/// - heard of within two minutes, the first three are told as having to stop, since the lapse, the stop and the taking, and the last as an agent before that is not known to be gone, since the comment; each waits on the program, whenever its pool called and whether or not a pause stands;
/// - heard of two minutes ago, each is told that the place where agents run is offline, and waits on an admin.
#[test]
fn an_attempt_just_heard_of_is_never_told_offline_whoever_heard_of_it() {
    let late = || {
        over(Kind::Build, Ending::OverDeadline)
            .by(Via::Engine, 31, sample("card.handed_on"))
            .person(60, sample("comment.added"))
    };
    let heard_of = |s| {
        [
            (
                lapsed(working(building(), leaving(s, None)), 1_900),
                StateCode::Stopping,
                time(1_900),
            ),
            (
                working(building(), leaving(s, Some(70))),
                StateCode::Stopping,
                time(70),
            ),
            (
                working(took(building()), heard(s)).taken(),
                StateCode::Stopping,
                line(70, 4),
            ),
            (
                working(late(), heard(s)),
                StateCode::LastNotGone,
                line(60, 5),
            ),
        ]
    };
    let silent = [Some(NOW - 120), Some(1), None];

    for (card, code, since) in [NOW - 60, NOW - 119].into_iter().flat_map(heard_of) {
        for called in silent {
            let card = of_a_pool_heard(&card, called);
            let expected = (code, Some(WaitsOn::Program), since);
            assert_eq!(told(&card), expected, "{called:?}");
        }
    }
    let (last, _, _) = heard_of(NOW - 60).into_iter().next_back().unwrap();
    let paused = of_a_pool_heard(&last, None).in_a_paused_organisation();
    let expected = (StateCode::LastNotGone, Some(WaitsOn::Program), line(60, 5));
    assert_eq!(told(&paused), expected);
    for (card, _, _) in heard_of(NOW - 120) {
        for called in silent {
            let (code, whom, _) = told(&of_a_pool_heard(&card, called));
            assert_eq!((code, whom), (StateCode::Offline, Some(WaitsOn::Admin)));
        }
    }
}

/// An offline pool is told of no card that waits for none of its attempts to be gone: neither of one whose agent is heard of, nor of one that owes no other turn.
///
/// Scenario: an hour after noon, each pool was last heard of two minutes ago. A build is claimed, and was heard of ten seconds ago; and a turn ended at its limit, was handed on, and its attempt was not heard of for fifteen minutes.
///
/// Expected behavior:
/// - the first is at work, since its claim, and waits on the program; the second was handed on, and waits on anyone.
#[test]
fn an_offline_pool_is_told_of_no_card_that_waits_for_none_of_its_attempts() {
    let handed_on =
        over(Kind::Build, Ending::OverDeadline).by(Via::Engine, 31, sample("card.handed_on"));
    let silent = |card: Card| told(&of_a_pool_heard(&card, Some(NOW - 120)));

    assert_eq!(
        silent(working(building(), heard(NOW - 10))),
        (StateCode::AtWork, Some(WaitsOn::Program), line(40, 3))
    );
    assert_eq!(
        silent(working(handed_on, heard(NOW - 900))),
        (StateCode::HandedOn, Some(WaitsOn::Anyone), line(31, 4))
    );
}

/// An attempt whose claim lapsed is told as gone quiet only while nobody has heard of it for as long as a claim lasts; once its pool names it again, or it reports, it is told as having to stop, since the lapse, which asked it to go.
///
/// Scenario: an hour after noon, a pool calls whose claimed build lapsed 1,900 seconds after noon, and is leaving with no stop. It was last heard of when the claim ran out; fifteen minutes ago; one second less than that ago; and five seconds ago. The last is asked about again with a stop at 3,000 seconds after noon.
///
/// Expected behavior:
/// - the first two are told as gone quiet, since the attempt was last heard of; the next two as having to stop, since the claim lapsed; and the last since the stop; each waits on the program.
#[test]
fn a_lapsed_attempt_is_told_quiet_only_while_nobody_has_heard_of_it() {
    let of = |s, stopped| told(&lapsed(working(building(), leaving(s, stopped)), 1_900));
    let by_the_program = |code, since| (code, Some(WaitsOn::Program), since);

    assert_eq!(
        [1_000, NOW - 900].map(|s| of(s, None)),
        [1_000, NOW - 900].map(|s| by_the_program(StateCode::GoneQuiet, time(s)))
    );
    assert_eq!(
        [NOW - 899, NOW - 5].map(|s| of(s, None)),
        [by_the_program(StateCode::Stopping, time(1_900)); 2]
    );
    assert_eq!(
        of(NOW - 5, Some(3_000)),
        by_the_program(StateCode::Stopping, time(3_000))
    );
}
