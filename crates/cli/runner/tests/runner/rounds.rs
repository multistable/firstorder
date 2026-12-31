// SPDX-License-Identifier: Apache-2.0
//! The loop: a runner registers, goes round until something ends it, and says to its caller how each round went.

use client::Stop;
use firstorder_runner::testing::{Act, Call, Fault, LauncherInMemory, Play, ProgramOfAPool};
use firstorder_runner::{Finished, Launcher as _, ProgramCalls as _, Unanswered, Went, Word};
use wire::Code;
use wire::flow::{RegisterCall, RetireCall, ReturnCall, ReturnedLoss};

use crate::answers::holding_two;
use crate::calls::saying;
use crate::made::{attempt, claim, last_time, lists, returns, runner};

/// Runs the tests' runner until it has asked `asks` times what to do next, when it is had to retire, or until something else ends it. Returns what ended it, and how each call or round before an ask went.
fn run(
    program: &ProgramOfAPool,
    launcher: &LauncherInMemory,
    asks: usize,
) -> (Finished, Vec<Went>) {
    let mut all = Vec::new();
    let ended = runner().run(program, launcher, last_time, |went| {
        all.push(went);
        if all.len() < asks {
            Word::GoOn
        } else {
            Word::Retire
        }
    });
    (ended, all)
}

/// Returns the call `register` of the tests' runner.
fn register() -> Call {
    Call::Register(RegisterCall {
        runner: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
    })
}

/// Returns the call `retire` of the tests' runner.
fn retire() -> Call {
    Call::Retire(RetireCall {
        runner: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
    })
}

/// A runner registers before its other calls, goes round until its caller has it retire, and retires last; every call names its runner, its version and its build.
///
/// Scenario: the program's active runner is `runner-2`, and the pool holds card 1's attempt, which was preempted; `runner-1` runs, and is had to retire after two rounds.
///
/// Expected behavior:
/// - its calls are `register`, the `return` of card 1's attempt as preempted, a `claim` that says that the pool holds nothing, another, and `retire`, each with its runner, its version and its build;
/// - the call that registered it and both rounds went well;
/// - it ended as retired.
#[test]
fn a_runner_registers_goes_round_and_retires_as_its_caller_says() {
    let program = ProgramOfAPool::new("runner-2".parse().unwrap());
    let launcher = LauncherInMemory::holding(vec![attempt(1)]);
    launcher.lose(attempt(1), ReturnedLoss::Preempted);

    let (ended, went) = run(&program, &launcher, 3);

    assert_eq!(ended, Finished::Retired);
    assert_eq!(went, [Went::Well; 3]);
    let returned = Call::HandBack(ReturnCall {
        runner: "runner-1".parse().unwrap(),
        version: "1.2.3".parse().unwrap(),
        build: "1a2b3c4".parse().unwrap(),
        card: attempt(1).card,
        turn: attempt(1).turn,
        attempt: attempt(1).attempt,
        how: ReturnedLoss::Preempted,
        why: None,
    });
    assert_eq!(
        program.calls(),
        [
            register(),
            returned,
            saying(Some(Vec::new())),
            saying(Some(Vec::new())),
            retire(),
        ]
    );
}

/// An answer to retire ends the rounds of a runner that is not its pool's active one any more, whichever call it answers, and what runs is left to the pool's next active runner.
///
/// Scenario: a pool holds card 1's and card 2's attempts, and card 3's is offered; the runner registers, and then another registers in its place; the runner goes round, once with both attempts running, so that its `claim` is so answered, and once where card 1's was lost, so that its `return` is.
///
/// Expected behavior:
/// - each time, it ended as replaced, after one round that no ask followed;
/// - it made one call in that round, the one that was so answered: the `claim`, or the `return`;
/// - nothing was started and nothing removed.
#[test]
fn an_answer_of_retire_ends_the_rounds_and_starts_nothing() {
    for lost in [None, Some(ReturnedLoss::Crashed)] {
        let (program, launcher) = holding_two();
        program.offer(claim(3));
        if let Some(how) = lost {
            launcher.lose(attempt(1), how);
        }
        let before = lists(&program).len();
        let mut asks = 0;

        let ended = runner().run(&program, &launcher, last_time, |_| {
            asks += 1;
            program
                .register(&RegisterCall {
                    runner: "runner-2".parse().unwrap(),
                    version: "1.2.3".parse().unwrap(),
                    build: "1a2b3c4".parse().unwrap(),
                })
                .unwrap();
            Word::GoOn
        });

        assert_eq!((ended, asks), (Finished::Replaced, 1), "{lost:?}");
        let calls = (lists(&program).len(), returns(&program));
        let expected = match lost {
            None => (before + 1, Vec::new()),
            Some(how) => (before, vec![(attempt(1), how)]),
        };
        assert_eq!(calls, expected, "{lost:?}");
        assert_eq!(launcher.acts()[2..], [], "{lost:?}");
    }
}

/// A call that nothing answers is tried again, from the call that registers to the rounds, and a rest is asked for before each.
///
/// Scenario: card 1's attempt is offered to a runner whose first two `register` are lost, the call and then its answer; its third is answered; and then its first `claim` is lost.
///
/// Expected behavior:
/// - it registers three times, goes round twice, and retires;
/// - the two calls and the round that nothing answered went amiss, and the others well;
/// - card 1's attempt is started, by the second round.
#[test]
fn a_call_that_nothing_answers_is_tried_again_after_a_rest() {
    let program = ProgramOfAPool::new(runner().id);
    let launcher = LauncherInMemory::default();
    program.offer(claim(1));
    let lost = Play::Return(Err(Unanswered::Away));
    program.play(vec![lost.clone(), Play::LoseTheAnswer, Play::Answer, lost]);

    let (ended, went) = run(&program, &launcher, 5);

    assert_eq!(ended, Finished::Retired);
    assert_eq!(
        went,
        [
            Went::Amiss,
            Went::Amiss,
            Went::Well,
            Went::Amiss,
            Went::Well
        ]
    );
    assert_eq!(
        program.calls(),
        [
            register(),
            register(),
            register(),
            saying(Some(Vec::new())),
            saying(Some(Vec::new())),
            retire(),
        ]
    );
    assert_eq!(launcher.acts(), [Act::Started(claim(1))]);
}

/// A round that could not do all that it was to do went amiss, so that the next waits for a rest.
///
/// Scenario: a pool holds card 1's and card 2's attempts, card 1's is stopped, and card 3's is offered; the runner runs for two rounds, three times, each in a pool of its own: where what the pool holds cannot be read, where card 1's attempt cannot be removed, and where card 3's cannot be started.
///
/// Expected behavior:
/// - each time, the first round went amiss, after the call that registered it, which went well.
#[test]
fn a_round_that_could_not_do_all_went_amiss() {
    for fault in [
        Fault::Reading,
        Fault::Removing(attempt(1)),
        Fault::Starting(attempt(3)),
    ] {
        let (program, launcher) = holding_two();
        program.stop(attempt(1));
        program.offer(claim(3));
        launcher.fail_at(vec![fault]);

        let (_, went) = run(&program, &launcher, 2);

        assert_eq!(went, [Went::Well, Went::Amiss], "{fault:?}");
    }
}

/// A refusal that would be given again ends a runner, whichever call was refused, and is handed on whole, with what to do about it.
///
/// Scenario: a runner is had to retire after its first round; the program refuses as invalid, each time in a pool of its own, its `register`, its `claim`, its `retire`, and, where the pool holds card 1's attempt, which crashed, the `return` of it.
///
/// Expected behavior:
/// - each time, it ended with the refusal and its fix as the program gave them, and that call was its last.
#[test]
fn a_refusal_ends_a_runner_and_is_handed_on() {
    let refusal = Stop::new(
        Code::Invalid,
        "The program does not take this release.",
        "Run a later release.",
    );

    for (before, crashed) in [(0, false), (1, false), (2, false), (1, true)] {
        let program = ProgramOfAPool::new(runner().id);
        let launcher = LauncherInMemory::default();
        if crashed {
            launcher.start(&claim(1)).unwrap();
            launcher.lose(attempt(1), ReturnedLoss::Crashed);
        }
        let mut plays = vec![Play::Answer; before];
        plays.push(Play::Return(Err(Unanswered::Refused(Box::new(
            refusal.clone(),
        )))));
        program.play(plays);

        let (ended, _) = run(&program, &launcher, 2);

        assert_eq!(
            ended,
            Finished::Refused(Box::new(refusal.clone())),
            "{before} {crashed}"
        );
        assert_eq!(program.calls().len(), before + 1);
        assert_eq!(returns(&program).len(), usize::from(crashed));
    }
}

/// A refusal that may be tried again ends no runner, and neither does a `bug`, though it says that it may not be: the call that it answers is made again after a rest, but a `retire`, which is made once.
///
/// Scenario: card 1's attempt is offered to a runner whose first `register`, first `claim` and `retire` the program refuses, each as `busy`, and in a pool of its own each as a `bug`; it is had to retire after its second round.
///
/// Expected behavior:
/// - each time, it registers twice, goes round twice and retires once;
/// - the call and the round that were refused went amiss, and the others well;
/// - card 1's attempt is started, by the second round;
/// - it ended as retired and unheard.
#[test]
fn a_refusal_that_may_be_tried_again_ends_no_runner() {
    for code in [Code::Busy, Code::Bug] {
        let program = ProgramOfAPool::new(runner().id);
        let launcher = LauncherInMemory::default();
        program.offer(claim(1));
        let refused = Play::Return(Err(Unanswered::Refused(Box::new(Stop::new(
            code,
            "The call was not answered.",
            "Make the call again.",
        )))));
        program.play(vec![
            refused.clone(),
            Play::Answer,
            refused.clone(),
            Play::Answer,
            refused,
        ]);

        let (ended, went) = run(&program, &launcher, 4);

        assert_eq!(ended, Finished::RetiredUnheard, "{code:?}");
        assert_eq!(
            went,
            [Went::Amiss, Went::Well, Went::Amiss, Went::Well],
            "{code:?}"
        );
        assert_eq!(
            program.calls(),
            [
                register(),
                register(),
                saying(Some(Vec::new())),
                saying(Some(Vec::new())),
                retire(),
            ],
            "{code:?}"
        );
        assert_eq!(launcher.acts(), [Act::Started(claim(1))], "{code:?}");
    }
}

/// A runner that is had to retire calls once more and no more, though nothing answers.
///
/// Scenario: a runner is had to retire once it registered, and its `retire` is lost.
///
/// Expected behavior:
/// - it ended as retired and unheard, and made that call once.
#[test]
fn a_retire_that_nothing_answers_is_not_made_again() {
    let program = ProgramOfAPool::new(runner().id);
    program.play(vec![Play::Answer, Play::Return(Err(Unanswered::Away))]);

    let (ended, _) = run(&program, &LauncherInMemory::default(), 1);

    assert_eq!(ended, Finished::RetiredUnheard);
    assert_eq!(program.calls(), [register(), retire()]);
}
