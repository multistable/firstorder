// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, or a run of migrations that did not end well, reads as a failure of the store.

use access_ports::Failure;
use pg::{Failure as Postgres, Reading};

/// Reads the driver's `error` as the store's.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(Postgres::of(error))
}

/// Reads `failure` as the store's, as `pg`'s `Reading` reads it for every store: a lock or a connection not given in time is [`Failure::Busy`]; a connection gone, or a database dropped since the program opened it, [`Failure::Lost`]; a step out of order [`Failure::Misused`]; and every other failure [`Failure::Corrupt`], a row of a unique key already kept among them, an actor's id that another address holds or a token kept twice, which no caller that draws its ids and its tokens at random meets, and a history of migrations that does not fit them.
pub(crate) fn read(failure: impl Into<Reading>) -> Failure {
    match failure.into() {
        Reading::Busy => Failure::Busy,
        Reading::Lost => Failure::Lost,
        Reading::Misused(sentence) => Failure::Misused(sentence),
        Reading::Corrupt(sentence) => Failure::Corrupt(sentence),
    }
}
