// SPDX-License-Identifier: Apache-2.0
//! The database that a command opens, as the program's environment names it and the program's one reader of an address reads it.

use std::ffi::OsString;

use cli::Reading;
use pg::Address;

/// Where the program's environment names the database, and the program's reader of a database's address.
pub(crate) struct Reader {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub(crate) variable: Option<OsString>,
}

impl cli::Database for Reader {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn read(&self, text: &str) -> Reading {
        match Address::read(text) {
            Ok(address) if address.holds_password() => Reading::Password,
            Ok(_) => Reading::Address,
            Err(unread) => Reading::Unread {
                why: unread.to_string(),
                fix: unread.fix().map(str::to_owned),
            },
        }
    }
}
