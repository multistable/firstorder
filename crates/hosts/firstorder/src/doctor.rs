// SPDX-License-Identifier: Apache-2.0
//! What `doctor --replay` replays with: the board's store on the database named, read and never written. It reads first whether the database's history fits the board's migrations, and replays only one that does.

use board_application::Replay;
use board_infrastructure::PostgresStore;
use cli::{DoctorReplay, Unserved};
use pg::{Address, Database, Fit, Timeouts};
use serde_json::{Map, Value};
use wire::board::{CardId, Replayed};

use crate::refusals::{bug, unopened, unstored, usage};

/// The command, as a refusal's fix names it.
const COMMAND: &str = "doctor --replay";

/// The replay, with what the program's composition gives it.
pub(crate) struct Doctor {
    /// What every connection to the database is set to: a lock waited for, and a transaction left idle, at most.
    pub(crate) timeouts: Timeouts,
}

impl DoctorReplay for Doctor {
    fn replay(&self, database: &str) -> Result<(Replayed, Vec<CardId>), Box<Unserved>> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| bug(&format!("The runtime did not start: {error}.")))?;
        runtime.block_on(replayed(database, self.timeouts))
    }
}

/// Opens the database whose address is `database`, reads whether its history fits the board's migrations, and replays the board's log there, writing nothing: answers how much it folded, and each card as kept that differs from the fold of its lines, by id.
///
/// # Errors
///
/// `usage` where the address does not read, or where the database's history lacks a migration of the board's, saying which; and what [`unopened`] and [`unstored`] read of a failure to open it, to read its history or to replay.
pub(crate) async fn replayed(
    database: &str,
    timeouts: Timeouts,
) -> Result<(Replayed, Vec<CardId>), Box<Unserved>> {
    let address = Address::read(database).map_err(|unread| {
        usage(
            &format!("The database's address does not read. {unread}"),
            &format!(
                "Name the database in `{}` as `postgresql://<user>:<password>@<host>:<port>/<database>`.",
                cli::DATABASE_VARIABLE
            ),
        )
    })?;
    let database = Database::open(&address, timeouts)
        .await
        .map_err(|failure| unopened(&failure, &address, COMMAND))?;
    let fit = board_infrastructure::fits(&database)
        .await
        .map_err(|failure| {
            unstored(
                failure,
                &address,
                "The reading of the board's migrations",
                COMMAND,
            )
        })?;
    match fit {
        Fit::Fits => {}
        Fit::Unkept { versions } => return Err(behind(&address, &versions, &UNKEPT)),
        Fit::Behind { versions } => return Err(behind(&address, &versions, &BEHIND)),
    }
    let store = PostgresStore::new(database);
    let Replay {
        cards,
        newer,
        lines,
        drifted,
    } = board_application::replay(&store)
        .await
        .map_err(|failure| unstored(failure, &address, "The replay", COMMAND))?;
    let replayed = Replayed::new(cards, lines, newer).ok_or_else(|| {
        bug("A count of the replay is past 2^53 − 1, which no line's number reaches.")
    })?;
    Ok((replayed, drifted))
}

/// What a refusal of a database that lacks the board's migrations says of it, and its fix.
struct Lacking {
    /// What the database is, before the migrations that have not run on it.
    is: &'static str,
    /// The refusal's fix.
    fix: &'static str,
}

/// A database that keeps no history of the board's: most likely, the caller named another database than the program's.
const UNKEPT: Lacking = Lacking {
    is: "keeps none of the board's history, so it is not of this program's tables",
    fix: "Name the database that `serve` serves on: `serve` brings a database to the program's tables as it starts, and `doctor --replay` writes nothing.",
};

/// A database whose history of the board's lacks some of its migrations: the program's database, which an earlier program brought where it is.
const BEHIND: Lacking = Lacking {
    is: "is behind this program's tables",
    fix: "This program's `serve` brings the database to the program's tables as it starts, and `doctor --replay` writes nothing: run `doctor --replay` again once `serve` has started on it.",
};

/// The refusal `usage` of a database at `address` that lacks the board's migrations of `versions`, saying what it is as `lacking` does: `doctor --replay` writes nothing to bring it to the program's tables. Its details name the database, by its host and its name alone, and the migrations.
fn behind(address: &Address, versions: &[i64], lacking: &Lacking) -> Box<Unserved> {
    let migrations = match versions {
        [version] => format!("the board's migration {version} has not run"),
        [first @ .., last] => {
            let first: Vec<String> = first.iter().map(ToString::to_string).collect();
            format!(
                "the board's migrations {} and {last} have not run",
                first.join(", ")
            )
        }
        [] => "a migration of the board's has not run".to_owned(),
    };
    let refused = usage(
        &format!(
            "The database at `{address}` {}: {migrations} on it.",
            lacking.is
        ),
        lacking.fix,
    );
    let Unserved { refusal, fix } = *refused;
    let details = Map::from_iter([
        ("database".to_owned(), Value::from(address.to_string())),
        ("migrations".to_owned(), Value::from(versions.to_vec())),
    ]);
    Box::new(Unserved {
        refusal: refusal.with_details(details),
        fix,
    })
}

#[cfg(test)]
mod tests;
