// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, reads as a failure of the flow's store.

use flow_ports::Failure;
use pg::{Failure as Postgres, Reading};

/// Reads `failure` as the store's, as `pg`'s `Reading` reads it for every store: a lock or a connection not given in time is [`Failure::Busy`]; a connection gone, or a database dropped since the program opened it, [`Failure::Lost`]; a step out of order [`Failure::Misused`]; and every other failure [`Failure::Corrupt`], with its case in the sentence, and its code where Postgres gave one: a row of a unique key already kept among them, which the store meets only where its rows break its own bounds, since it writes its one row of the fleet by update alone, and a card's due time by an insert that updates the card's row where one is kept.
pub(crate) fn read(failure: Postgres) -> Failure {
    match Reading::from(failure) {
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
