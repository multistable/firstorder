// SPDX-License-Identifier: Apache-2.0
//! What a scripted turn does where a call brings no answer, and which token it shows.

use firstorder_turn::{Script, play};
use wire::Code;
use wire::flow::ToldEnding;

use crate::made::{
    FIRST, InMemory, Met, end, given, goes_on, played, renews, report, stop, taken, token, waiting,
};

/// The script of no step.
const NOTHING: Script = Script { steps: Vec::new() };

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
        [report(None), told.clone(), told.clone(), told.clone(), told]
    );
    assert_eq!(outside.waits(), [1, 2, 4]);
}

/// A turn that the server leaves unanswered for ten minutes gives up, whichever call it is at, and tells nothing more.
///
/// Scenario: a turn is played twice of a server that is away: from its first report on, and from its end on.
///
/// Expected behavior:
/// - it is heard no more, for the last refusal, `away`;
/// - it made that one call again after rests of 1, 2, 4, 8 and 16 seconds, and then of 30, until ten minutes were over: 24 rests, and 25 calls;
/// - it made no other call after it.
#[test]
fn a_turn_gives_up_once_no_answer_came_for_ten_minutes() {
    let away = || (0..40).map(|_| Met::Refusal(Code::Away));
    let reports = InMemory::meeting(away());
    let ends = InMemory::meeting([goes_on()].into_iter().chain(away()));

    let unheard = [&reports, &ends]
        .map(|outside| play(&given(), Ok(NOTHING), outside, &mut Vec::new()).unwrap_err());

    assert_eq!(
        unheard.map(|why| *why),
        [stop(Code::Away), stop(Code::Away)]
    );
    let mut rests = vec![1, 2, 4, 8, 16];
    rests.extend([30; 19]);
    assert_eq!((reports.waits(), ends.waits()), (rests.clone(), rests));
    assert_eq!(reports.calls(), vec![report(None); 25]);
    let mut told = vec![report(None)];
    told.extend(vec![end("completed"); 25]);
    assert_eq!(ends.calls(), told);
}

/// A refusal that the same call would meet again ends the turn's calls at once.
///
/// Scenario: a turn is played four times, whose first report is refused each time by another code: its token has ended, nobody is signed in by it, there is no such turn, and its words are wrong.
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
        assert_eq!(outside.calls(), [report(None)], "{code:?}");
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
        let how = played(&given(), waiting(60), &outside);

        assert_eq!(how, ToldEnding::Completed);
        assert_eq!(outside.kept(), [token("second"), token("third")]);
        assert_eq!(outside.shown(), [FIRST, "second", "third"]);
    }
}
