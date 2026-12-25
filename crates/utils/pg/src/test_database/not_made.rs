// SPDX-License-Identifier: Apache-2.0
//! Why a test went without its empty database: no test database was made, or a store's migrations did not run on the one that was.

use std::fmt;

use super::VARIABLE;
use crate::Failure;

/// Why a test database was not made: named so, and not a failure, since a failure is Postgres's, and this is the test's want of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMade {
    /// `FIRSTORDER_TEST_POSTGRES_URL` is not set, or is empty.
    Unset,
    /// `FIRSTORDER_TEST_POSTGRES_URL` holds no Postgres address.
    Unreadable,
    /// The server that it names failed.
    Failed(Failure),
}

impl fmt::Display for NotMade {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unset => write!(
                formatter,
                "`{VARIABLE}` is not set. Run the tests through `cargo xtask verify`, which starts a Postgres for them, or set it to the address of a Postgres 17 whose user is a superuser."
            ),
            Self::Unreadable => write!(
                formatter,
                "`{VARIABLE}` holds no Postgres address. Set it to one, as `postgresql://<user>:<password>@<host>:<port>/<database>`."
            ),
            Self::Failed(failure) => write!(
                formatter,
                "The server that `{VARIABLE}` names failed. {failure}"
            ),
        }
    }
}

impl std::error::Error for NotMade {}

/// Why an empty database of a store's shape was not given to a test: the tests' server was not reached, or the store's migrations, which fail as `F`, did not run on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmade<F> {
    /// The tests' server was not reached, as [`NotMade`] says.
    Server(NotMade),
    /// The store's migrations did not run on it.
    Shape(F),
}
