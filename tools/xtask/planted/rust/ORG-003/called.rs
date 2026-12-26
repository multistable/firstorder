// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: a setting is set by a function, inside a query.
    let statement = "SELECT id, set_config('firstorder.key', 'acme', true) FROM cards";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
