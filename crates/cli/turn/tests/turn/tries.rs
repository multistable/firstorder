// SPDX-License-Identifier: Apache-2.0
//! What a scripted turn does where a call brings no answer, and which token it shows.

use std::iter::repeat_n;

use firstorder_turn::{Script, play};
use serde_json::json;
use wire::Code;
use wire::flow::ToldEnding;

use crate::made::{
    Comes, FIRST, InMemory, Met, end, given, goes_on, opening, played, renews, report, script,
    start, stop, taken, token, waiting,
};

/// The script of no step.
const NOTHING: Script = Script { steps: Vec::new() };

/// Returns what more calls meet than a turn makes in twice ten minutes, where none is answered.
fn away() -> impl Iterator<Item = Met> {
    repeat_n(Met::Refusal(Code::Away), 60)
}

/// Returns each rest, in seconds, of a turn that calls for ten minutes with no answer: 24 of them, between 25 calls.
fn ten_minutes() -> Vec<u64> {
    let mut rests = vec![1, 2, 4, 8, 16];
    rests.extend([30; 18]);
    // What is left of the 600 seconds.
    rests.push(29);
    rests
}

/// An end that brings no answer is told again, the same, until the server answers it.
///
/// Scenario: a turn of no step tells its end to a server of which three calls bring nothing: no answer, a refusal as busy, and one as a bug; the fourth is taken.
///
/// Expected behavior:
/// - the turn is told as completed;
/// - its calls after its report are the same end, four times;
/// - it rested for 1, 2 and 4 seconds between them.
#[test]
fn an_end_that_is_not_answered_is_told_again_until_it_is() {
    let outside = InMemory::meeting([
        goes_on(),
        Met::Refusal(Code::Away),
        Met::Refusal(Code::Busy),
        Met::Refusal(Code::Bug),
        taken(),
    ]);

    let how = played(&given(), NOTHING, &outside);

    assert_eq!(how, ToldEnding::Completed);
    let told = end("completed");
    assert_eq!(
        outside.calls(),
        [opening(), told.clone(), told.clone(), told.clone(), told]
    );
    assert_eq!(outside.waits(), [1, 2, 4]);
}

/// A turn that the server leaves unanswered for ten minutes gives up, whichever call it is at, and tells nothing more.
///
/// Scenario: a turn is played twice of a server that is away: from its first report on, and from its end on.
///
/// Expected behavior:
/// - it is heard no more, for the last refusal, `away`;
/// - it made that one call again after rests of 1, 2, 4, 8 and 16 seconds, and then of 30, the last of them cut to what was left of the ten minutes: 24 rests, and 25 calls;
/// - it made no other call after it.
#[test]
fn a_turn_gives_up_once_no_answer_came_for_ten_minutes() {
    let reports = InMemory::meeting(away());
    let ends = InMemory::meeting([goes_on()].into_iter().chain(away()));

    let unheard = [&reports, &ends]
        .map(|outside| play(&given(), Ok(NOTHING), outside, &mut Vec::new()).unwrap_err());

    assert_eq!(
        unheard.map(|why| *why),
        [stop(Code::Away), stop(Code::Away)]
    );
    assert_eq!(
        (reports.waits(), ends.waits()),
        (ten_minutes(), ten_minutes())
    );
    assert_eq!(reports.calls(), vec![opening(); 25]);
    let mut told = vec![opening()];
    told.extend(vec![end("completed"); 25]);
    assert_eq!(ends.calls(), told);
}

/// One patience holds for both calls of a turn, counted from the last call that the server answered: an end that comes after a report that was long unanswered has what is left of it, and not ten minutes of its own.
///
/// Scenario: a turn is played by a script of one report, of a server that answers its first report and nothing after it, and is asked to end in the last rest between that report's tries, 571 seconds after the first was answered.
///
/// Expected behavior:
/// - it is heard no more, for the last refusal, `away`;
/// - it made the report 24 times, and then its end, as stopped, six times;
/// - its rests between the ends are of 1, 2, 4 and 8 seconds, and then of 14, by which the 29 that were left are over.
#[test]
fn an_end_after_a_report_that_was_long_unanswered_has_what_is_left() {
    let outside = InMemory::meeting([goes_on()].into_iter().chain(away()))
        .where_there(Comes::AskedInWait(24));
    let steps = script(&json!([{"step": "report", "doing": "One."}]));

    let why = play(&given(), Ok(steps), &outside, &mut Vec::new()).unwrap_err();

    assert_eq!(*why, stop(Code::Away));
    let mut told = vec![opening()];
    told.extend(vec![report(Some("One.")); 24]);
    told.extend(vec![end("stopped"); 6]);
    assert_eq!(outside.calls(), told);
    let mut rests = ten_minutes();
    rests.extend([1, 2, 4, 8, 14]);
    assert_eq!(outside.waits(), rests);
}

/// The ten minutes are over once either clock of the machine says so: the one that can be set holds no call open where it is set back, and the one that stands still as the machine sleeps holds none open after a sleep.
///
/// Scenario: a turn is played twice of a server that is away from its first report on: the machine's clock is set back by an hour in the third rest; and the machine sleeps for an hour in the third rest, so that its clock says so and its other clock does not.
///
/// Expected behavior:
/// - both are heard no more, for the last refusal, `away`;
/// - the first gave up after the rests of ten minutes, by the clock that cannot be set;
/// - the second gave up at its first call after the sleep.
#[test]
fn the_ten_minutes_are_over_once_either_clock_says_so() {
    let hour = 3600;
    let set_back = InMemory::meeting(away())
        .starting_after(hour)
        .where_there(Comes::ClockAt(3, start()));
    let slept =
        InMemory::meeting(away()).where_there(Comes::ClockAt(3, start().plus_seconds(hour)));

    let unheard = [&set_back, &slept]
        .map(|outside| play(&given(), Ok(NOTHING), outside, &mut Vec::new()).unwrap_err());

    assert_eq!(
        unheard.map(|why| *why),
        [stop(Code::Away), stop(Code::Away)]
    );
    assert_eq!(set_back.waits(), ten_minutes());
    assert_eq!(set_back.calls(), vec![opening(); 25]);
    assert_eq!(slept.waits(), [1, 2, 4]);
    assert_eq!(slept.calls(), vec![opening(); 4]);
}

/// A refusal that the same call would meet again ends the turn's calls at once.
///
/// Scenario: a turn is played four times, whose first report is refused each time by another code: its token has ended, nobody is signed in by it, there is no such turn, and the command line is wrong.
///
/// Expected behavior:
/// - each is heard no more, for that refusal;
/// - each made one call, and rested for nothing.
#[test]
fn a_refusal_that_would_be_met_again_ends_the_calls_at_once() {
    for code in [
        Code::TokenEnded,
        Code::NotSignedIn,
        Code::NoTurn,
        Code::Usage,
    ] {
        let outside = InMemory::meeting([Met::Refusal(code), taken()]);

        let why = play(&given(), Ok(NOTHING), &outside, &mut Vec::new()).unwrap_err();

        assert_eq!(*why, stop(code));
        assert_eq!(outside.calls(), [opening()], "{code:?}");
        assert_eq!(outside.waits(), [0; 0], "{code:?}");
    }
}

/// A token that a report's answer gives is kept, and shown by each call after it, whether or not it could be kept.
///
/// Scenario: a turn that waits for a minute is given the tokens `second` and `third` by the answers to its two reports, once where a token can be kept and once where none can.
///
/// Expected behavior:
/// - it completes both times;
/// - it was given both tokens to keep, in order;
/// - its first call showed the token that it was started with, its second `second`, and its end `third`.
#[test]
fn a_renewed_token_is_kept_and_shown_from_then_on() {
    let met = [renews("second"), renews("third"), taken()];
    let keeps = InMemory::meeting(met.clone());
    let full = InMemory::meeting(met).full();

    for outside in [keeps, full] {
        let how = played(&given(), waiting(&[60]), &outside);

        assert_eq!(how, ToldEnding::Completed);
        assert_eq!(outside.kept(), [token("second"), token("third")]);
        assert_eq!(outside.shown(), [FIRST, "second", "third"]);
    }
}
