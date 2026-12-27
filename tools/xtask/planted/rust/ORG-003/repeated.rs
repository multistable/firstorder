// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: a setting is set in a block, after `LOOP`.
    let statement = "DO $$ BEGIN LOOP SET LOCAL ROLE callers; EXIT; END LOOP; END $$";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
