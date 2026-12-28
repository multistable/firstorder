// SPDX-License-Identifier: Apache-2.0
//! What a start leaves where the attempt's supervisor did not say in time that the program runs: nothing that runs where the start failed, and an attempt that is held as one that runs where the start could not be undone.

use std::fs::{self, OpenOptions};
use std::io::{BufRead as _, Write as _};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use runner::suite::{PoolUnderTest as _, attempt, claim};
use runner::{Launcher as _, LauncherFailure, MachineLauncher, Process, Standing, Waits};
use wire::flow::ReturnedLoss;

use super::listed::held;
use super::pool::{BRIEF, NEVER, OnThisMachine, STAND_INS, SUPERVISOR};

/// How long a start that is to be undone waits for that: a machine at work takes far less, and a start that is not undone fails its test by the test's own words, within the test's limit.
const LONG: Duration = Duration::from_secs(10);

/// What one start came to.
struct Answered {
    /// What the start answered.
    start: Result<(), LauncherFailure>,
    /// The launcher that made it.
    launcher: MachineLauncher,
    /// The number of the program that it started, which is one process.
    program: Pid,
}

/// Starts the first attempt of `pool` under the stand-in `supervisor`, told `then`, by a launcher that waits `gone` for what it ends, and returns what came of the start that began the program.
///
/// The wait for the answer is a quarter of a second, in which a start is made many times over. Where a machine at work did not begin the program in that time, the start had nothing to undo and shows nothing, so it is made again with twice the wait: 16 seconds of waits together stay within the test's limit.
fn started_under(pool: &OnThisMachine, supervisor: &str, then: &str, gone: Duration) -> Answered {
    let supervisor = Path::new(STAND_INS).join(supervisor);
    let (mut program, mut numbers) = pool.lone(attempt(1));
    let found = pool.place().with_file_name("bin");
    fs::create_dir(&found).unwrap();
    symlink(SUPERVISOR, found.join(runner::SUPERVISOR)).unwrap();
    let path = format!("{}:/usr/bin:/bin", found.display());
    program.environment = vec![("PATH".into(), path.into()), ("THEN".into(), then.into())];

    let mut start = Duration::from_millis(250);
    loop {
        let waits = Waits {
            start,
            grace: NEVER,
            gone,
        };
        let launcher = pool.under(supervisor.to_str().unwrap(), program.clone(), waits);
        let start_answered = launcher.start(&claim(attempt(1)));
        // What runs still says its number. Where nothing does, it said it, or never will.
        if launcher.process(attempt(1)) != Ok(Some(Process::Runs)) {
            numbers.get_mut().write_all(b"none\n").unwrap();
        }
        let mut line = String::new();
        numbers.read_line(&mut line).unwrap();
        if let Some((program, _)) = line.split_once(' ') {
            return Answered {
                start: start_answered,
                launcher,
                program: Pid::from_raw(program.parse().unwrap()),
            };
        }
        start *= 2;
    }
}

/// Ends `program`, the one process of the first attempt of `pool`, where it runs, and returns once it is gone.
fn end(pool: &OnThisMachine, program: Pid) {
    // It alone holds the output then, so the number is its own.
    if pool.runs(attempt(1)) {
        kill(program, Signal::SIGKILL).unwrap();
    }
    pool.gone(attempt(1));
}

/// A start whose supervisor started the program and is late with its answer fails, and leaves nothing of the attempt running.
///
/// Scenario: a launcher that waits for a moment starts a claim under a supervisor that starts the attempt's program, hears each word, and whose answer does not come.
///
/// Expected behavior:
/// - the start fails, and says that no answer came;
/// - nothing of the attempt runs, and the pool holds nothing.
#[test]
fn a_start_whose_answer_is_late_leaves_nothing_running() {
    let pool = OnThisMachine::staying("late");

    let answered = started_under(&pool, "late", "", LONG);

    let runs = pool.runs(attempt(1));
    let listed = answered.launcher.held();
    end(&pool, answered.program);
    let failure = answered.start.unwrap_err().to_string();
    assert!(failure.contains("did not answer"), "{failure}");
    assert!(!runs, "nothing of it runs");
    assert_eq!(listed, Ok(Vec::new()));
}

/// A start that could not be undone does not fail: its attempt is held as one that runs, and is lost once its program ended.
///
/// Scenario: a launcher starts a claim under a supervisor that starts the attempt's program and does not answer, and that then ends, or stays and opens no words, or stays and reads none of the words that it holds open; then the test ends the program, and the attempt is removed.
///
/// Expected behavior:
/// - each time, the start succeeds, the program runs, and the pool holds the attempt as one that runs;
/// - each time, once the program ended, the attempt is lost, crashed, since nobody said how it ended;
/// - each time, the removal succeeds.
#[test]
fn a_start_that_could_not_be_undone_is_held_as_one_that_runs() {
    for then in ["goes", "stays", "deaf"] {
        let pool = OnThisMachine::staying(&format!("not-undone-{then}"));

        let answered = started_under(&pool, "careless", then, BRIEF);

        let runs = pool.runs(attempt(1));
        let listed = answered.launcher.held();
        end(&pool, answered.program);
        let ended = answered.launcher.held();
        let removal = answered.launcher.remove(attempt(1));
        assert_eq!(answered.start, Ok(()), "{then}");
        assert!(runs, "{then}: the program runs");
        let one = |standing| Ok(vec![held(attempt(1), standing)]);
        assert_eq!(listed, one(Standing::Runs), "{then}");
        let crashed = Standing::Lost(ReturnedLoss::Crashed);
        assert_eq!(ended, one(crashed), "{then}");
        assert_eq!(removal, Ok(()), "{then}");
    }
}

/// A supervisor that ends without an answer, and that started nothing, fails the start, and the start leaves nothing of the attempt.
///
/// Scenario: a launcher starts a claim under a program that exits at once, and says nothing.
///
/// Expected behavior:
/// - the start fails;
/// - the pool's place holds nothing.
#[test]
fn a_supervisor_that_goes_and_started_nothing_fails_the_start() {
    let pool = OnThisMachine::staying("started-nothing");
    let waits = Waits {
        start: NEVER,
        grace: NEVER,
        gone: NEVER,
    };

    let start = pool
        .waiting("/usr/bin/true", waits)
        .start(&claim(attempt(1)));

    assert!(start.is_err(), "a start that failed says so");
    assert_eq!(fs::read_dir(pool.place()).unwrap().count(), 0);
}

/// A start whose attempt put a queue in its output's place comes to its end, and does not say that it failed while the program runs.
///
/// Scenario: a launcher starts a claim under a supervisor that starts the attempt's program, puts a named pipe that nobody writes to in the place of the output, and ends without an answer; the test waits for the start for ten seconds at most, and then ends the program.
///
/// Expected behavior:
/// - the start is answered within that time, and succeeds;
/// - the program runs then, and the pool holds the attempt, as lost, crashed: its folder shows nothing that runs, nor how it ended.
#[test]
fn a_start_over_a_queue_in_the_outputs_place_is_answered_and_does_not_fail() {
    assert_held_over("queue");
}

/// A start whose attempt put another plain file in its output's place does not say that it failed while the program runs: that nobody holds that file says nothing of the output.
///
/// Scenario: as over a queue, with a plain file that nobody holds in the place of the output.
///
/// Expected behavior:
/// - the start succeeds;
/// - the program runs then, and the pool holds the attempt, as lost, crashed.
#[test]
fn a_start_over_another_file_in_the_outputs_place_does_not_fail() {
    assert_held_over("file");
}

/// Holds that a start whose supervisor puts `other`, a `queue` or a `file`, in the place of the output, and then ends without an answer, is answered in time and does not fail, while the attempt's program runs, and that the attempt is held then, as lost.
fn assert_held_over(other: &str) {
    let pool = OnThisMachine::staying(other);
    let (mut program, mut numbers) = pool.lone(attempt(1));
    program.environment.push(("THEN".into(), other.into()));
    let supervisor = Path::new(STAND_INS).join("careless");
    let waits = Waits {
        start: NEVER,
        grace: NEVER,
        gone: BRIEF,
    };
    let launcher = pool.under(supervisor.to_str().unwrap(), program, waits);
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        let start = launcher.start(&claim(attempt(1)));
        let _ = tell.send((start, launcher.held()));
    });
    let mut line = String::new();
    numbers.read_line(&mut line).unwrap();
    let (program, _) = line.split_once(' ').unwrap();

    let answered = told.recv_timeout(LONG);

    if answered.is_err() {
        // What reads the queue is freed by one that opens it to be written, and closes it.
        let out = pool.folder(attempt(1)).join("out");
        drop(OpenOptions::new().read(true).write(true).open(out));
        let _ = told.recv_timeout(LONG);
    }
    let runs = pool.runs(attempt(1));
    end(&pool, Pid::from_raw(program.parse().unwrap()));
    let (start, listed) = answered.expect("the start is answered in time");
    assert_eq!(start, Ok(()));
    assert!(runs, "the program runs");
    let crashed = Standing::Lost(ReturnedLoss::Crashed);
    assert_eq!(listed, Ok(vec![held(attempt(1), crashed)]));
}

/// A start that failed waits for the moment that the output is held once its supervisor ended, and leaves nothing of the attempt.
///
/// Scenario: a launcher starts a claim under a supervisor that ends without an answer, and that leaves a process which holds the output until the launcher collected the supervisor, and for a tenth of a second then.
///
/// Expected behavior:
/// - the start fails;
/// - the pool's place holds nothing.
#[test]
fn a_failed_start_waits_for_an_output_that_is_held_a_moment_longer() {
    let pool = OnThisMachine::staying("lingers");
    let supervisor = Path::new(STAND_INS).join("lingers");
    let waits = Waits {
        start: NEVER,
        grace: NEVER,
        gone: LONG,
    };

    let start = pool
        .waiting(supervisor.to_str().unwrap(), waits)
        .start(&claim(attempt(1)));

    assert!(start.is_err(), "nothing of it runs, so the start failed");
    assert_eq!(fs::read_dir(pool.place()).unwrap().count(), 0);
}
