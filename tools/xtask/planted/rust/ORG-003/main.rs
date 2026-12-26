// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: the setting that binds a transaction to its organisation is set by hand.
    let statement = "SET LOCAL firstorder.org = 'acme'";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
