// SPDX-License-Identifier: Apache-2.0
//! A test database's whole address, as the program's own tests give it to the program that they run in their own process: written once here and reached by each.

use std::process::Command;

use board_infrastructure::testing::Empty;
use pg::TestDatabase;

/// The variable that the program reads the database's address from.
const VARIABLE: &str = "FIRSTORDER_DATABASE";

/// A test database that gives its whole address to a program's environment, as its own `hand_to` does.
pub(crate) trait Handed {
    /// Gives `command` the database's whole address as the variable `variable` of its environment.
    fn hand_to(&self, command: &mut Command, variable: &str);
}

impl Handed for TestDatabase {
    fn hand_to(&self, command: &mut Command, variable: &str) {
        TestDatabase::hand_to(self, command, variable);
    }
}

impl Handed for Empty {
    fn hand_to(&self, command: &mut Command, variable: &str) {
        Empty::hand_to(self, command, variable);
    }
}

/// Returns the whole address of `test`, as its `hand_to` gives it to a program's environment: the program, run in the test's own process, reads it there.
pub(crate) fn address(test: &impl Handed) -> String {
    let mut command = Command::new("firstorder");
    test.hand_to(&mut command, VARIABLE);
    let given = command
        .get_envs()
        .find_map(|(name, value)| (name == VARIABLE).then_some(value));
    given.flatten().unwrap().to_str().unwrap().to_owned()
}
