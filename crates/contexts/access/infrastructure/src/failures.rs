// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, reads as a failure of the store.

use access_ports::Failure;
use pg::Failure as Postgres;

/// Reads the driver's `error` as the store's.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(&Postgres::of(error))
}

/// Reads `failure` as the store's.
///
/// - A lock not given in time, or no connection free in time, is [`Failure::Busy`], and a connection gone is [`Failure::Lost`], as is a database dropped since the program opened it, as `pg`'s `Failure::since_opened` reads it.
/// - A row of a unique key already kept is [`Failure::Corrupt`]: an actor's id that another address holds, or a token kept twice, which no caller that draws its ids and its tokens at random meets. Every other code that Postgres reports is [`Failure::Corrupt`] too, with its code in the sentence, a token of an actor that the store does not keep among them.
/// - A step out of order is a failure that the transaction gives without asking Postgres, and each call reads it as [`Failure::Misused`] with its own sentence before any query; here it is said as the step that it is.
pub(crate) fn read(failure: &Postgres) -> Failure {
    let failure = failure.clone().since_opened();
    let said = failure.to_string();
    match failure {
        Postgres::Busy => Failure::Busy,
        Postgres::Lost => Failure::Lost,
        Postgres::OutOfOrder => {
            Failure::Misused("A step of the unit came before the last one that it took.")
        }
        Postgres::Unique { constraint: _ } | Postgres::Reported { code: _, words: _ } => {
            Failure::Corrupt(said)
        }
    }
}
