// SPDX-License-Identifier: Apache-2.0
//! The launcher for a machine, held to each clause of the launchers' suite, and to what it alone says: over processes of the tests' own, each of which runs the program `stand-in/turn` under the built program as its supervisor. `called` holds a runner that starts attempts by it and calls a served program over HTTP, `clustered` a runner's calls of a cluster over a connection, `commanded` what keeps the built `pool run` from starting, `own_key` what the built program's own engine signs, `listed` holds what is said of each attempt that a pool holds, `scripted` holds the built program as a scripted turn that a launcher starts, `signing` what signs the work orders that attempts are started from, `signals` what signals do to one, `supervised` what is said of the supervisor alone, and `undone` what a start leaves where its supervisor did not answer. They stand here, and not with the launcher, since a test of a row below the hosts starts no process.

mod called;
mod clustered;
mod commanded;
mod listed;
mod own_key;
mod pool;
mod scripted;
mod signals;
pub(crate) mod signing;
mod supervised;
mod undone;

use std::collections::BTreeMap;
use std::fs::{self, File, Permissions};
use std::io::{BufRead as _, BufReader, Error, Read as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use runner::suite::{self, PoolUnderTest as _, attempt, claim};
use runner::{Launcher as _, Program};

use self::pool::{BRIEF, GIVEN, NEVER, OnThisMachine, STAND_INS};

pub(crate) use called::offered;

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

/// How each attempt stands is told with it.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn how_each_attempt_stands_is_told_with_it() {
    suite::how_each_attempt_stands_is_told_with_it(&OnThisMachine::staying(
        "how_each_attempt_stands_is_told_with_it",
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

/// Attempts that are removed together are each told as gone only where nothing of it runs.
///
/// Scenario: the suite's clause of that name, on the launcher for a machine.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[test]
fn attempts_removed_together_are_gone_only_where_nothing_of_them_runs() {
    suite::attempts_removed_together_are_gone_only_where_nothing_of_them_runs(
        &OnThisMachine::staying(
            "attempts_removed_together_are_gone_only_where_nothing_of_them_runs",
        ),
    );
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

/// A file that may be run, and whose form the machine does not know, never begins, and no shell runs it.
///
/// Scenario: a launcher starts a claim with such a file, once by its whole path and once by its name, which is looked for on the `PATH`; a shell that ran the file would write a file beside the pool's place.
///
/// Expected behavior:
/// - each time, the start fails, and says the program and the machine's reason;
/// - each time, the pool's place holds nothing then, and no shell wrote the file.
#[test]
fn a_file_of_no_known_form_never_begins_and_no_shell_runs_it() {
    let pool = OnThisMachine::staying("no-form");
    let written = pool.place().with_file_name("by-a-shell");
    let formless = Path::new(STAND_INS).join("no-form");
    let path = format!("/no/such/folder:{STAND_INS}:/usr/bin:/bin");
    for program in [formless.as_path(), Path::new("no-form")] {
        let launcher = pool.starting(Program {
            path: program.to_owned(),
            arguments: vec![written.clone().into()],
            environment: vec![("PATH".into(), path.clone().into())],
        });
        let start = launcher.start(&claim(attempt(1)));
        pool.launcher().remove(attempt(1)).unwrap();

        assert!(!written.exists(), "no shell ran the file");
        let failure = start.unwrap_err().to_string();
        // `ENOEXEC`, which each system numbers so: the form of the file is none that it runs.
        let why = Error::from_raw_os_error(8);
        let said = format!("`{}` could not be started: {why}", program.display());
        assert!(failure.contains(&said), "{failure}");
        assert_eq!(fs::read_dir(pool.place()).unwrap().count(), 0);
    }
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
