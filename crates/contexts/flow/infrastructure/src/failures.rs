// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, or a run of migrations that did not end well, reads as a failure of the flow's store.

use flow_ports::Failure;
use pg::{Failure as Postgres, Reading, Unmigrated};

/// Reads `failure` as the store's, as `pg`'s `Reading` reads it for every store: a lock or a connection not given in time is [`Failure::Busy`]; a connection gone, or a new one that was not made, since the database that the program opened was dropped, its login is refused, as where the password has ended, or either side refuses the other's TLS, [`Failure::Lost`]; a step out of order [`Failure::Misused`]; and every other failure [`Failure::Corrupt`], with its case in the sentence, and its code where Postgres gave one: a row of a unique key already kept among them, which the store meets only where its rows break its own bounds, since it writes its one row of the fleet by update alone, and an organisation's place and a card's due time each by an insert that updates the row where one is kept.
pub(crate) fn read(failure: Postgres) -> Failure {
    stored(Reading::from(failure))
}

/// Reads why the flow's migrations did not run as the store's, as `pg`'s `Reading` reads it for every store: a history that does not fit them is [`Failure::Corrupt`].
pub(crate) fn unmigrated(unmigrated: Unmigrated) -> Failure {
    stored(unmigrated.into())
}

/// Returns the store's failure of `reading`, case by case.
fn stored(reading: Reading) -> Failure {
    match reading {
        Reading::Busy => Failure::Busy,
        Reading::Lost => Failure::Lost,
        Reading::Misused(sentence) => Failure::Misused(sentence),
        Reading::Corrupt(sentence) => Failure::Corrupt(sentence),
    }
}

/// Reads the driver's `error` as the store's.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(Postgres::of(error))
}
