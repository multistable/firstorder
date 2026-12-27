// SPDX-License-Identifier: Apache-2.0
//! The launcher for a machine, held to each clause of the launchers' suite, and to what it alone says: over processes of the tests' own, each of which runs the program `stand-in/turn` under the built program as its supervisor. `supervised` holds what is said of the supervisor alone. They stand here, and not with the launcher, since a test of a row below the hosts starts no process.

mod pool;
mod supervised;

use std::collections::BTreeMap;
use std::fs::{self, File, Permissions};
use std::io::{BufRead as _, BufReader, Read as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use runner::suite::{self, PoolUnderTest as _, attempt, claim};
use runner::{Ending, Launcher as _, Process, Program};

use self::pool::{BRIEF, GIVEN, NEVER, OnThisMachine};

/// An attempt is started from its claim's work order as it came, and from its claim's token.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_is_started_from_its_order_as_it_came_and_its_token() {
    suite::an_attempt_is_started_from_its_order_as_it_came_and_its_token(&OnThisMachine::staying(
        "an_attempt_is_started_from_its_order_as_it_came_and_its_token",
    ));
}

/// A claim whose attempt the pool holds already is left as it is, however often it is handed.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_claim_handed_again_is_started_once() {
    suite::a_claim_handed_again_is_started_once(&OnThisMachine::staying(
        "a_claim_handed_again_is_started_once",
    ));
}

/// An attempt that ended by itself is held until it is removed.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_that_ended_is_held_until_its_removal() {
    suite::an_attempt_that_ended_is_held_until_its_removal(&OnThisMachine::staying(
        "an_attempt_that_ended_is_held_until_its_removal",
    ));
}

/// Of an attempt that it did not hold, the pool holds nothing once its start failed, and the same claim can be started afterwards.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_start_that_failed_holds_nothing_and_can_be_made_again() {
    suite::a_start_that_failed_holds_nothing_and_can_be_made_again(&OnThisMachine::staying(
        "a_start_that_failed_holds_nothing_and_can_be_made_again",
    ));
}

/// The list of what the pool holds is every attempt that it holds, or a failure.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn the_list_is_every_attempt_held_or_a_failure() {
    suite::the_list_is_every_attempt_held_or_a_failure(&OnThisMachine::staying(
        "the_list_is_every_attempt_held_or_a_failure",
    ));
}

/// A pool that cannot be read is never taken for one that holds nothing.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one() {
    suite::a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one(&OnThisMachine::staying(
        "a_pool_that_cannot_be_read_is_not_taken_for_an_empty_one",
    ));
}

/// A removal takes its attempt off the list, and an attempt that is not held is removed already.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already() {
    suite::a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already(
        &OnThisMachine::staying(
            "a_removal_takes_an_attempt_off_the_list_and_one_not_held_is_removed_already",
        ),
    );
}

/// An attempt whose removal failed is held still.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_removal_that_failed_leaves_the_attempt_held() {
    suite::a_removal_that_failed_leaves_the_attempt_held(&OnThisMachine::staying(
        "a_removal_that_failed_leaves_the_attempt_held",
    ));
}

/// Once a removal returned, nothing of its attempt runs.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn nothing_of_an_attempt_runs_once_its_removal_returned() {
    suite::nothing_of_an_attempt_runs_once_its_removal_returned(&OnThisMachine::staying(
        "nothing_of_an_attempt_runs_once_its_removal_returned",
    ));
}

/// What the pool holds is known from the pool alone.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn a_launcher_made_anew_knows_what_the_pool_holds() {
    suite::a_launcher_made_anew_knows_what_the_pool_holds(&OnThisMachine::staying(
        "a_launcher_made_anew_knows_what_the_pool_holds",
    ));
}

/// An attempt that the pool holds is held still once a start of it failed.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed() {
    suite::an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed(
        &OnThisMachine::staying("an_attempt_that_is_held_is_held_still_once_a_start_of_it_failed"),
    );
}

/// A program that ends when it is asked to is not ended before it did.
///
/// Scenario: an attempt's program writes down that it was asked to end, and ends; its removal would wait an hour for it.
///
/// Expected behavior:
/// - the removal succeeds, and does not wait that long;
/// - the program was asked.
#[test]
fn a_program_that_ends_when_it_is_asked_to_is_given_the_time() {
    let pool = OnThisMachine::new("asked", "asked", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let removal = pool.launcher().remove(attempt(1));

    assert_eq!(removal, Ok(()));
    assert!(pool.kept(attempt(1), "asked").exists());
}

/// What a program leaves behind in its group of processes is ended with it, though it holds the attempt's output no more.
///
/// Scenario: an attempt's program ends when it is asked to, and leaves a process that takes no request to end, and whose output is a queue that the test reads; the attempt is removed.
///
/// Expected behavior:
/// - the removal succeeds;
/// - the queue comes to its end, which it does once no process holds it.
#[test]
fn what_a_program_leaves_in_its_group_is_ended_with_it() {
    let pool = OnThisMachine::new("leaves", "leaves", NEVER);
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));
    let mut child = BufReader::new(File::open(pool.kept(attempt(1), "child")).unwrap());
    let mut said = String::new();
    child.read_line(&mut said).unwrap();

    let removal = pool.launcher().remove(attempt(1));

    assert_eq!(said, "here\n");
    assert_eq!(removal, Ok(()));
    assert_eq!(child.read_to_string(&mut said).unwrap(), 0, "{said}");
}

/// What a program starts while it is being ended is ended too.
///
/// Scenario: four attempts, whose programs start one process after another and do not end when they are asked to, are each removed as they do so.
///
/// Expected behavior:
/// - each removal succeeds;
/// - nothing of the attempt runs then.
#[test]
fn what_a_program_starts_as_it_is_ended_is_ended_too() {
    let pool = OnThisMachine::new("starts", "starts", BRIEF);
    for card in 1..=4 {
        pool.launcher().start(&claim(attempt(card))).unwrap();
        pool.settled(attempt(card));

        let removal = pool.launcher().remove(attempt(card));

        assert_eq!(removal, Ok(()), "card {card}");
        assert!(!pool.runs(attempt(card)), "card {card}");
    }
}

/// The launcher says what became of each process that it started, and a launcher made anew says the same.
///
/// Scenario: a program runs; one exits with 0, one with 7, and one with 137, the number that a shell gives to an end by the signal 9; and one is ended by that signal.
///
/// Expected behavior:
/// - the first runs;
/// - the next three exited, each with its number;
/// - the last was ended by the signal 9, and did not exit with 137;
/// - of an attempt that was never started there is no process.
#[test]
fn the_launcher_says_what_became_of_each_process() {
    let became = |ends: &str| {
        let pool = OnThisMachine::new(&format!("became-{ends}"), ends, NEVER);
        pool.launcher().start(&claim(attempt(1))).unwrap();
        pool.gone(attempt(1));
        let [one, other] =
            [pool.launcher(), &pool.made_anew()].map(|launcher| launcher.process(attempt(1)));
        assert_eq!(one, other, "{ends}");
        one.unwrap()
    };
    let pool = OnThisMachine::staying("became");
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let runs = pool.made_anew().process(attempt(1));

    assert_eq!(runs, Ok(Some(Process::Runs)));
    assert_eq!(became("0"), Some(Process::Ended(Ending::Exited(0))));
    assert_eq!(became("7"), Some(Process::Ended(Ending::Exited(7))));
    assert_eq!(became("137"), Some(Process::Ended(Ending::Exited(137))));
    assert_eq!(became("killed"), Some(Process::Ended(Ending::Signalled(9))));
    assert_eq!(pool.launcher().process(attempt(2)), Ok(None));
}

/// An attempt whose start was cut short before its program began is not held, and can be started.
///
/// Scenario: an attempt's folder stands in the pool's place with all that a start puts there, but that no program ever began in it, as where the runner went between the two; its claim is started.
///
/// Expected behavior:
/// - before the start, its process never began, and the pool holds nothing;
/// - after it, the pool holds the attempt, whose program was started once.
#[test]
fn an_attempt_whose_start_was_cut_short_is_started_again() {
    let pool = OnThisMachine::staying("cut-short");
    let folder = pool.folder(attempt(1));
    fs::create_dir(&folder).unwrap();
    for file in ["out", "words"] {
        fs::write(folder.join(file), "").unwrap();
    }

    let before = (pool.launcher().process(attempt(1)), pool.launcher().held());
    let start = pool.launcher().start(&claim(attempt(1)));

    assert_eq!(before, (Ok(Some(Process::NeverBegan)), Ok(Vec::new())));
    assert_eq!(start, Ok(()));
    assert_eq!(pool.launcher().held(), Ok(vec![attempt(1)]));
    assert_eq!(pool.started(attempt(1)), 1);
}

/// A program that the machine will not run fails the start, and the start leaves nothing of the attempt.
///
/// Scenario: a launcher starts a claim, once with a program that names no file, once with one that names a file which nobody may run, and once with a script whose interpreter is not there.
///
/// Expected behavior:
/// - each time, the start fails, and names the program;
/// - each time, the pool's place holds nothing then.
#[test]
fn a_program_that_the_machine_will_not_run_fails_the_start() {
    let pool = OnThisMachine::staying("no-program");
    let forbidden = pool.kept(attempt(1), "").with_file_name("forbidden");
    let astray = forbidden.with_file_name("astray");
    for (path, mode) in [(&forbidden, 0o600), (&astray, 0o700)] {
        fs::write(path, "#!/no/such/interpreter\n").unwrap();
        fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
    }

    for path in [PathBuf::from("/no/such/program"), forbidden, astray] {
        let launcher = pool.starting(Program {
            path: path.clone(),
            arguments: Vec::new(),
            environment: Vec::new(),
        });
        let failure = launcher.start(&claim(attempt(1))).unwrap_err().to_string();

        assert!(failure.contains(path.to_str().unwrap()), "{failure}");
        assert_eq!(fs::read_dir(pool.place()).unwrap().count(), 0);
    }
}

/// An attempt whose folder something shut is held still, since its name says which it is.
///
/// Scenario: of two attempts that run, the folder of the first is shut to everyone.
///
/// Expected behavior:
/// - what became of the first cannot be told;
/// - the pool holds the two.
#[test]
fn an_attempt_whose_folder_is_shut_is_held_still() {
    let pool = OnThisMachine::staying("shut");
    for card in [1, 2] {
        pool.launcher().start(&claim(attempt(card))).unwrap();
        pool.settled(attempt(card));
    }
    fs::set_permissions(pool.folder(attempt(1)), Permissions::from_mode(0o000)).unwrap();

    let process = pool.launcher().process(attempt(1));
    let mut held = pool.launcher().held().unwrap();

    assert!(process.is_err(), "{process:?}");
    held.sort_unstable();
    assert_eq!(held, [attempt(1), attempt(2)]);
}

/// A pool's place that holds what names no attempt is not read as holding none.
///
/// Scenario: the place holds a file whose name is no attempt's; then one whose name writes an attempt's numbers in another way; then a file under an attempt's own name, where a folder should be.
///
/// Expected behavior:
/// - each time, the launcher fails to say what the pool holds.
#[test]
fn what_names_no_attempt_in_the_place_is_a_failure() {
    let pool = OnThisMachine::staying("strangers");
    let own = pool.folder(attempt(1));
    let own = own.file_name().unwrap().to_str().unwrap();

    for stranger in ["notes", &own.replace(".1.1", ".01.1"), own] {
        let path = pool.place().join(stranger);
        fs::write(&path, "").unwrap();
        assert!(pool.launcher().held().is_err(), "{stranger}");
        fs::remove_file(path).unwrap();
    }

    assert_eq!(pool.launcher().held(), Ok(Vec::new()));
}

/// An attempt's program is given the environment that the launcher was told, and none of the runner's, and its token stands in no variable; its folder is open to its user alone.
///
/// Scenario: a launcher that was told of two variables starts an attempt from a test that has others.
///
/// Expected behavior:
/// - the program has the two, and beside them those alone that a shell sets for itself;
/// - no variable holds the token;
/// - the mode of the attempt's folder, and of the pool's place, is 0700.
#[test]
fn a_program_is_given_no_more_than_the_launcher_was_told() {
    let pool = OnThisMachine::staying("environment");
    pool.launcher().start(&claim(attempt(1))).unwrap();
    pool.settled(attempt(1));

    let environment = fs::read_to_string(pool.kept(attempt(1), "environment")).unwrap();
    let mut variables: BTreeMap<_, _> = environment
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect();
    let token = fs::read_to_string(pool.kept(attempt(1), "token")).unwrap();

    assert_ne!(token, "");
    assert!(!environment.contains(&token), "{environment}");
    assert_eq!(variables.remove("PATH"), Some("/usr/bin:/bin"));
    assert_eq!(variables.remove(GIVEN.0), Some(GIVEN.1));
    for of_the_shell in ["PWD", "OLDPWD", "SHLVL", "_"] {
        variables.remove(of_the_shell);
    }
    assert_eq!(variables, BTreeMap::new());
    for folder in [pool.place(), pool.folder(attempt(1))] {
        let mode = fs::metadata(folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
