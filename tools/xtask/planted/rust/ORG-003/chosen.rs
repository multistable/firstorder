// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::process::Command;

fn main() {
    // The fault: a setting is reset in a block, after `THEN`, on a line of its own.
    let statement = "DO $$
        BEGIN
            IF current_user = 'callers' THEN
                RESET ROLE;
            END IF;
        END $$";
    let _ = Command::new("psql").args(["--command", statement]).status();
}
