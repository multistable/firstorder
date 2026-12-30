// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, or a run of migrations that did not end well, reads as a failure of the store.

use board_ports::{Busy, Failure};
use pg::{Failure as Postgres, Reading, Unmigrated};

/// The unique key of a card's id: a second unit that creates a card of an id that another kept first, on another board, meets it.
pub(crate) const CARD_ID: &str = "cards_pkey";

/// The unique key of a policy's number in its organisation: a unit that keeps a policy meets it where a writer that took no lock of the policy kept one of that number first.
const POLICY_NUMBER: &str = "policies_pkey";

/// Reads `failure` as the store's, where the call that met it races on no unique key.
pub(crate) fn read(failure: Postgres) -> Failure {
    raced_on(failure, None)
}

/// Reads the driver's `error` as the store's, where the call that met it races on no unique key.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(Postgres::of(error))
}

/// Reads the driver's `error` as the store's, where the call that met it numbers a policy: a number that another writer kept first is [`Failure::Busy`], since the store's rows are sound and a new unit takes the next; every other failure is read as [`of`] reads it.
pub(crate) fn numbered(error: &sqlx::Error) -> Failure {
    let failure = Postgres::of(error);
    if let Postgres::Unique {
        constraint: Some(constraint),
    } = &failure
        && constraint == POLICY_NUMBER
    {
        return Failure::Busy(Busy::NumberTaken);
    }
    read(failure)
}

/// Reads `failure` as the store's, where `race` is the unique key on which the call that met it races another unit, if it races on one.
///
/// - A row of the unique key `race` already kept is [`Failure::Raced`].
/// - Every other failure is read as `pg`'s `Reading` reads it for every store: a lock not given in time, or no connection free in time, is [`Failure::Busy`], and a connection gone is [`Failure::Lost`], as is a new one that was not made, since the database that the program opened was dropped, its login is refused, as where the password has ended, or either side refuses the other's TLS. A row of any other unique key is [`Failure::Corrupt`]: each other key is written under a lock that no other unit holds at once, so only a store whose rows break its own bounds meets one, but for a policy's number, which a program that takes no lock of the policy can keep first: the call that numbers a policy reads that key by [`numbered`].
/// - Every other code that Postgres reports is [`Failure::Corrupt`], with its code in the sentence, `40P01` and `40001` among them: under one order of locks and at the level of reading that each unit keeps, no call of the store meets either, so none is read as a tie broken until a test can show one.
/// - A failure with no code is the driver's own. The one that the store's queries can meet is a value that the driver cannot read as the type that its query was described with, as a null in a column that the crate's `.sqlx` files describe as never null: it is [`Failure::Corrupt`]. A column whose type changed under a query that a connection had prepared is Postgres's to report, with its code. A row that must be there and is not is no failure of the driver here: each call asks for it as one that may be absent, and says its absence in a sentence of its own.
/// - A step out of order is a failure that the transaction gives without asking Postgres, and each call reads it as [`Failure::Misused`] with its own sentence before any query; here it is said as the step that it is.
pub(crate) fn raced_on(failure: Postgres, race: Option<&str>) -> Failure {
    if let Postgres::Unique {
        constraint: Some(constraint),
    } = &failure
        && Some(constraint.as_str()) == race
    {
        return Failure::Raced;
    }
    stored(Reading::from(failure))
}

/// Reads why the board's migrations did not run, or why whether they fit could not be read, as the store's, as `pg`'s `Reading` reads it for every store: a history that does not fit them is [`Failure::Corrupt`].
pub(crate) fn unmigrated(unmigrated: Unmigrated) -> Failure {
    stored(unmigrated.into())
}

/// Returns the store's failure of `reading`, case by case.
fn stored(reading: Reading) -> Failure {
    match reading {
        Reading::Busy => Failure::Busy(Busy::NotGiven),
        Reading::Lost => Failure::Lost,
        Reading::Misused(sentence) => Failure::Misused(sentence),
        Reading::Corrupt(sentence) => Failure::Corrupt(sentence),
    }
}
