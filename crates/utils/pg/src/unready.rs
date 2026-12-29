// SPDX-License-Identifier: Apache-2.0
//! What keeps the role that a database's connections log in as from serving under a row rule, as one of its connections shows it when it opens.

use crate::timeouts::{IDLE, LOCK};
use crate::{Bound, Database, Failure, Flaw, catalogue};

/// Reads of the connection that asks, before anything is set on it: the role that it logged in as and the one that it runs as, whether the setting `$1` holds a text, and whether each of the settings `$2` and `$3` is off. A setting that a bound transaction set reads as the empty text once that has ended, so an empty one is not set.
const OPENED: &str = "SELECT session_user::text, current_user::text,
    coalesce(current_setting($1, true), '') <> '',
    current_setting($2) = '0', current_setting($3) = '0'";

/// One reason that a database is not ready to be served from under a row rule, as [`unready`] reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unready {
    /// The connections log in as one role and run as another, so that one statement, `SET ROLE NONE`, sets a connection back to the login, and the login's settings are in force and never the other's.
    Switched {
        /// The role that they log in as.
        login: String,
        /// The role that they run as.
        role: String,
    },
    /// The role passes a row rule by, by this flaw of its standing.
    Passes(Flaw),
    /// The key is set on a connection as it opens, so that a transaction bound to none reaches the rows of one. What it is set to is told nowhere.
    KeySet,
    /// The setting, one of the two of [`Timeouts`](crate::Timeouts), is off, so that nothing ends that wait.
    Unlimited {
        /// The setting's name in Postgres.
        setting: &'static str,
    },
}

/// Reads whether `database` is ready to be served from under a row rule, as the role that its connections run as and with the settings that they open with, and returns each reason that it is not, none where it is: that they run as another role than they log in as; each [`Flaw`] by which that role passes a row rule by; that the key is set as a connection opens; and each of the two timeouts that is off, the wait for a lock first. It answers them all at once, in that order. It decides nothing: which database must be ready, and what a person does about each reason, is its caller's to say.
///
/// # Errors
///
/// The [`Failure`] of the server, where a connection or the catalogue could not be read.
pub async fn unready(database: &Database) -> Result<Vec<Unready>, Failure> {
    let mut reading = database.begin().await?;
    let (login, role, key, lock, idle): (String, String, bool, bool, bool) = sqlx::query_as(OPENED)
        .bind(Bound::SETTING)
        .bind(LOCK)
        .bind(IDLE)
        .fetch_one(reading.connection())
        .await
        .map_err(|error| Failure::of(&error))?;
    reading.finish().await?;
    let flaws = catalogue(database, &[&role]).await?;
    let mut reasons = Vec::new();
    if login != role {
        reasons.push(Unready::Switched { login, role });
    }
    reasons.extend(flaws.into_iter().map(Unready::Passes));
    if key {
        reasons.push(Unready::KeySet);
    }
    for (off, setting) in [(lock, LOCK), (idle, IDLE)] {
        if off {
            reasons.push(Unready::Unlimited { setting });
        }
    }
    Ok(reasons)
}
