// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: the setting that binds a transaction is set at the head of a block.
    let statement = "DO $$ BEGIN SET LOCAL firstorder.key = 'acme'; END $$";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
