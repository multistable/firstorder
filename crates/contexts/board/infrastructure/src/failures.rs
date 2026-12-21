// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, reads as a failure of the store.

use board_ports::Failure;
use pg::Failure as Postgres;

/// The unique key of a card's id: a second unit that creates a card of an id that another kept first, on another board, meets it.
pub(crate) const CARD_ID: &str = "cards_pkey";
/// The unique key of a policy's number: a second unit that keeps a policy while another keeps one meets it.
pub(crate) const POLICY_NUMBER: &str = "policies_pkey";

/// The code by which Postgres says that the database named is not there (`3D000`).
const GONE: &str = "3D000";

/// Reads `failure` as the store's, where the call that met it races on no unique key.
pub(crate) fn read(failure: Postgres) -> Failure {
    raced_on(failure, None)
}

/// Reads the driver's `error` as the store's, where the call that met it races on no unique key.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(Postgres::of(error))
}

/// Reads `failure` as the store's, where `race` is the unique key on which the call that met it races another unit, if it races on one.
///
/// - A lock not given in time, or no connection free in time, is [`Failure::Busy`], and a connection gone is [`Failure::Lost`], as is a database that is not there (`3D000`): the store's was there when the program opened it, so it went.
/// - A row of the unique key `race` already kept is [`Failure::Raced`]. A row of any other unique key is [`Failure::Corrupt`]: each other key is written under a lock that no other unit holds at once, so only a store whose rows break its own bounds meets one.
/// - Every other code that Postgres reports is [`Failure::Corrupt`], with its code in the sentence, `40P01` and `40001` among them: under one order of locks and at the level of reading that each unit keeps, no call of the store meets either, so none is read as a tie broken until a test can show one.
/// - A failure with no code is the driver's own. The one that the store's queries can meet is a value that the driver cannot read as the type that its query was described with, as a null in a column that the crate's `.sqlx` files describe as never null: it is [`Failure::Corrupt`]. A column whose type changed under a query that a connection had prepared is Postgres's to report, with its code. A row that must be there and is not is no failure of the driver here: each call asks for it as one that may be absent, and says its absence in a sentence of its own.
/// - A step out of order is a failure that the transaction gives without asking Postgres, and each call reads it as [`Failure::Misused`] with its own sentence before any query; here it is said as the step that it is.
pub(crate) fn raced_on(failure: Postgres, race: Option<&str>) -> Failure {
    let said = failure.to_string();
    match failure {
        Postgres::Busy => Failure::Busy,
        Postgres::Lost => Failure::Lost,
        Postgres::Reported {
            code: Some(code),
            words: _,
        } if code == GONE => Failure::Lost,
        Postgres::Unique {
            constraint: Some(constraint),
        } if Some(constraint.as_str()) == race => Failure::Raced,
        Postgres::Unique { constraint: _ } => Failure::Corrupt(format!(
            "{said} The store's rows break a bound of its own shape."
        )),
        Postgres::OutOfOrder => {
            Failure::Misused("A step of the unit came before the last one that it took.")
        }
        Postgres::Reported { code: _, words: _ } => Failure::Corrupt(said),
    }
}
