// SPDX-License-Identifier: Apache-2.0
//! How a failure of Postgres, or of its driver, or a run of migrations that did not end well, reads as a failure of the store.

use access_ports::Failure;
use pg::{Failure as Postgres, Reading, Unmigrated};

/// What a row of a unique key already kept means in access: its caller gave again an actor's id that another address holds, a token, or a grant's or a consent's id, that the store keeps already, the id of a grant that is revoked already, to revoke it, an identity that another member is bound to, or the state of a request to sign in or the secret of a browser's sign-in that it keeps already, and the rows are sound. No caller that draws its ids, its tokens, its states and its secrets at random, that reads a grant under the grants' lock before it revokes it, and that reads whom an identity is bound to under the tokens' lock before it binds one, meets one. A route (of an installation) that stands is none of these: the statement that keeps one meets it with no failure, and answers it.
const UNIQUE: &str = "Another row already holds that id, that token, that identity, that state or that secret, which its caller gave again.";

/// Reads the driver's `error` as the store's.
pub(crate) fn of(error: &sqlx::Error) -> Failure {
    read(Postgres::of(error))
}

/// Reads `failure` as the store's, as `pg`'s `Reading` reads it for every store, with access's own sentence for a unique key: a lock or a connection not given in time is [`Failure::Busy`]; a connection gone, or a new one that was not made, since the database that the program opened was dropped, its login is refused, as where the password has ended, or either side refuses the other's TLS, [`Failure::Lost`]; a step out of order [`Failure::Misused`]; and every other failure [`Failure::Corrupt`], a row of a unique key already kept among them, said as [`UNIQUE`] says.
pub(crate) fn read(failure: Postgres) -> Failure {
    stored(Reading::of(failure, UNIQUE))
}

/// Reads why access's migrations did not run, or why whether they fit could not be read, as the store's: a history that does not fit them is [`Failure::Corrupt`].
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
