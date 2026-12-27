// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: a setting is set in a block, after `ELSE`.
    let statement = "DO $$ BEGIN IF true THEN NULL; ELSE SET row_security = off; END IF; END $$";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
