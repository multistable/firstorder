// SPDX-License-Identifier: Apache-2.0
//! The tests of this program where nobody asked for them: none starts a program of the build. The two here start no server, so they run with the crate's other tests.

use std::env;
use std::ffi::OsStr;
use std::process::{Command, Output};

use crate::place::asked;

/// Runs this program again with `words`, on every test of it but those of this file, with nothing in its environment: nobody asks for a server there, and no cache folder is named either.
fn again(words: &[&str]) -> Output {
    Command::new(env::current_exe().unwrap())
        .args(["--skip", "unasked::"])
        .args(words)
        .env_clear()
        .output()
        .unwrap()
}

/// A test that starts a server fails where nobody asked for it, whatever command runs it, and says how it is asked for.
///
/// Scenario: this program lists its tests but those of this file, and then runs them, with the variable that asks for them unset.
///
/// Expected behavior:
/// - it lists at least one test;
/// - every one of them fails, and none passes;
/// - each says that it starts what somebody else compiled, and the command that asks for it.
#[test]
fn no_test_starts_a_server_that_nobody_asked_for() {
    let listed = String::from_utf8(again(&["--list"]).stdout).unwrap();
    let tests = listed
        .lines()
        .filter(|line| line.ends_with(": test"))
        .count();
    assert_ne!(tests, 0, "{listed}");

    let ran = String::from_utf8(again(&[]).stdout).unwrap();

    let summed = format!("test result: FAILED. 0 passed; {tests} failed; 0 ignored;");
    assert!(ran.contains(&summed), "{ran}");
    let refused = "\nthis test starts programs that somebody else compiled, and runs only where it is asked for: `FIRSTORDER_TEST_POSTGRES_SERVER=yes cargo xtask verify --tests --member crates --crates firstorder`\n";
    assert_eq!(ran.matches(refused).count(), tests, "{ran}");
}

/// The value `yes` asks for a server, and no other does.
///
/// Scenario: what the variable holds is judged where it is unset, empty, `no`, `0`, `1`, `true`, `YES` and `yes` with a space after it, and where it is `yes`.
///
/// Expected behavior:
/// - each but the last does not ask;
/// - the last does.
#[test]
fn yes_alone_asks_for_a_server() {
    let others = ["", "no", "0", "1", "true", "YES", "yes "];
    for other in [None].into_iter().chain(others.map(Some)) {
        assert!(!asked(other.map(OsStr::new)), "{other:?}");
    }
    assert!(asked(Some(OsStr::new("yes"))));
}
