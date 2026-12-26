// SPDX-License-Identifier: Apache-2.0
//! Four planted faults: a statement that follows each word that opens a part of a block.

use std::process::Command;

fn main() {
    // The fault: the setting that binds a transaction is set at the head of a block.
    let begun = "DO $$ BEGIN SET LOCAL firstorder.key = 'acme'; END $$";
    // The fault: a setting is reset under a condition, on a line of its own.
    let chosen = "DO $$
        BEGIN
            IF current_user = 'callers' THEN
                RESET ROLE;
            END IF;
        END $$";
    // The fault: a setting is set where the condition does not hold.
    let otherwise = r"DO $$ BEGIN IF true THEN NULL; ELSE SET row_security = off; END IF; END $$";
    // The fault: a setting is set again and again.
    let repeated = "DO $$ BEGIN LOOP SET LOCAL ROLE callers; EXIT; END LOOP; END $$";
    let statements = [begun, chosen, otherwise, repeated];
    let _ = Command::new("psql").args(statements).status();
}
