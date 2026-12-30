// SPDX-License-Identifier: Apache-2.0
//! Which commands ask what database is named, held to the forms of the list, which only the crate reads.

use std::cell::Cell;
use std::ffi::OsString;

use super::{AddressRead, Addresses};
use crate::commands::COMMANDS;
use crate::testing::{answered_json, program, shell_words};
use crate::{Command, Program};

/// Names no database, and notes that it was asked for one.
#[derive(Default)]
struct Asked {
    /// Whether a command has asked it what the variable holds, or to read an address.
    asked: Cell<bool>,
}

impl Addresses for Asked {
    fn variable(&self) -> Option<OsString> {
        self.asked.set(true);
        None
    }

    fn gives_password(&self) -> bool {
        self.asked.set(true);
        false
    }

    fn read(&self, _: &str) -> AddressRead {
        self.asked.set(true);
        AddressRead::Address
    }
}

/// Returns whether `command`, run by each of its examples, asks what database is named.
fn asks(command: &Command) -> bool {
    let named = Asked::default();
    let program = Program {
        database: &named,
        ..program()
    };
    for line in command.examples {
        answered_json(&program, &shell_words(line).unwrap(), std::io::empty()).unwrap();
    }
    named.asked.get()
}

/// A command asks what database is named where its form takes `--database`, and nowhere else, so that none is refused for a database that it never opens.
///
/// Scenario: each command of the list is run by each of its examples, with stand-ins for the parts of the program and a reader of addresses that notes that it was asked.
///
/// Expected behavior:
/// - the reader is asked by each command whose form takes `--database`, and by no other.
#[test]
fn a_command_asks_what_database_is_named_where_its_form_takes_one_and_nowhere_else() {
    for command in COMMANDS {
        let takes_one = command
            .form
            .flags
            .iter()
            .any(|flag| flag.name == "--database");

        assert_eq!(asks(command), takes_one, "{}", command.words);
    }
}
