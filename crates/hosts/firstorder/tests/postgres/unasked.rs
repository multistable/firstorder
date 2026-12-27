// SPDX-License-Identifier: Apache-2.0
//! The tests of this program, run where nobody asked for them: none starts a program of the build. It starts this program again, with an environment that holds nothing else, so that no cache folder is named there either, and it is run with the tests that start no server.

use std::env;
use std::process::{Command, Output};

/// Runs this program again with `words`, on every test of it but those of this file, and with `set` alone in its environment.
fn again(words: &[&str], set: Option<&str>) -> Output {
    Command::new(env::current_exe().unwrap())
        .args(["--skip", "unasked::"])
        .args(words)
        .env_clear()
        .envs(set.map(|value| ("FIRSTORDER_TEST_POSTGRES_SERVER", value)))
        .output()
        .unwrap()
}

/// A test that starts a server fails where nobody asked for it, whatever command runs it, and says how it is asked for.
///
/// Scenario: this program lists its tests but those of this file; then it runs them, with the variable that asks for them unset, empty, and set to `no`, `0`, `1`, `true` and `YES`.
///
/// Expected behavior:
/// - it lists at least one test;
/// - in each case every one of them fails, and none passes;
/// - each says that it starts what somebody else compiled, and the command that asks for it.
#[test]
fn no_test_starts_a_server_that_nobody_asked_for() {
    let listed = String::from_utf8(again(&["--list"], None).stdout).unwrap();
    let tests = listed
        .lines()
        .filter(|line| line.ends_with(": test"))
        .count();
    assert_ne!(tests, 0, "{listed}");

    let others = ["", "no", "0", "1", "true", "YES"];
    for set in [None].into_iter().chain(others.map(Some)) {
        let ran = again(&[], set);

        let said = String::from_utf8(ran.stdout).unwrap();
        let summed = format!("test result: FAILED. 0 passed; {tests} failed; 0 ignored;");
        assert!(said.contains(&summed), "{set:?}: {said}");
        let refused = "\nthis test starts programs that somebody else compiled, and runs only where it is asked for: `FIRSTORDER_TEST_POSTGRES_SERVER=yes cargo xtask verify --tests --member crates --crates firstorder`\n";
        assert_eq!(said.matches(refused).count(), tests, "{set:?}: {said}");
    }
}
