// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, reads as a failure of the flow's store.

use flow_ports::Failure;
use pg::Failure as Postgres;

/// Reads `failure` as the store's.
///
/// - A lock not given in time, or no connection free in time, is [`Failure::Busy`], and a connection gone is [`Failure::Lost`], as is a database dropped since the program opened it, as `pg`'s `Failure::since_opened` reads it.
/// - A row of a unique key already kept is [`Failure::Corrupt`]: the store writes its one row of the fleet by update alone, and a card's due time by an insert that updates the card's row where one is kept, so only a store whose rows break its own bounds meets one.
/// - Every other code that Postgres reports is [`Failure::Corrupt`], with its code in the sentence, as the board's store reads it.
/// - A failure with no code is the driver's own: a value that the driver cannot read as the type that its query was described with, which is [`Failure::Corrupt`].
/// - A step out of order is a failure that the transaction gives without asking Postgres, and each call reads it as [`Failure::Misused`] with its own sentence before any query; here it is said as the step that it is.
pub(crate) fn read(failure: &Postgres) -> Failure {
    let failure = failure.clone().since_opened();
    let said = failure.to_string();
    match failure {
        Postgres::Busy => Failure::Busy,
        Postgres::Lost => Failure::Lost,
        Postgres::Unique { constraint: _ } => Failure::Corrupt(format!(
            "{said} The store's rows break a bound of its own shape."
        )),
        Postgres::OutOfOrder => {
            Failure::Misused("A step of the unit came before the last one that it took.")
        }
        Postgres::Reported { code: _, words: _ } => Failure::Corrupt(said),
    }
}

/// Reads the driver's `error` as the store's.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(&Postgres::of(error))
}
