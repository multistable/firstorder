// SPDX-License-Identifier: Apache-2.0
//! What `dev replay` replays with, and holds each log to its chain with: the board's store of each organisation on the database named, read and never written. It reads first whether the database's histories fit the board's migrations and access's, and replays only one whose do.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use board_application::{Broken, Failure, How, Replay};
use board_infrastructure::{PostgresCell, PostgresStore};
use cli::{DatabaseGiven, DevReplay, Refused};
use pg::{Address, Database, Fit};
use serde_json::Value;
use wire::access::OrganisationId;
use wire::board::{BrokenChain, DriftedCard, HowBroken, ReplayFound, Replayed, UnreadLine};

use crate::database::Opener;
use crate::machine::runtime;
use crate::refusals::{unkept, unstored};

/// The command, as a refusal's fix names it: its words, as the command line lists it.
const COMMAND: &str = cli::DEV_REPLAY.words;

/// How many lines of a log are read at a time to hold it to its chain.
const RUN: NonZeroU16 = NonZeroU16::new(1000).unwrap();

impl DevReplay for Opener {
    fn replay(&self, database: &DatabaseGiven) -> Result<ReplayFound, Box<Refused>> {
        runtime(tokio::runtime::Builder::new_current_thread())?.block_on(replayed(self, database))
    }
}

/// Opens by `opener` the database that `database` names, reads whether it is of this program's tables, and replays there the log of each of its [`organisations`], one after another, each by a store of its own, writing nothing, and then holds that log to its chain, as [`chain`] does: answers how much it read of them all, each card as kept that differs from the fold of its lines, each log whose chain is broken, and each line that does not read.
///
/// # Errors
///
/// What [`Opener::open`] refuses; what [`fitting`] refuses; what [`organisations`] refuses; and what [`ended`] says of a failure to replay one or to read its chain, which ends the replay, since nobody can say what the rest holds.
pub(crate) async fn replayed(
    opener: &Opener,
    database: &DatabaseGiven,
) -> Result<ReplayFound, Box<Refused>> {
    let (address, database) = opener.open(database, COMMAND).await?;
    fitting(&database, &address).await?;
    let organisations = organisations(&database, &address).await?;
    let (mut cards, mut lines, mut newer) = (0_u64, 0_u64, 0_u64);
    let (mut drifted, mut broken, mut unread) = (Vec::new(), Vec::new(), Vec::new());
    for organisation in &organisations {
        let bound = access_infrastructure::bound(database.clone(), organisation);
        let store = PostgresStore::new(bound);
        let failed = |failure| ended(failure, &address, organisation);
        let replay = board_application::replay(&store).await.map_err(failed)?;
        broken.extend(chain(&store, &replay, organisation).await.map_err(failed)?);
        let Replay {
            cards: folded,
            newer: unfolded,
            lines: read,
            drifted: differing,
            unread: unreadable,
        } = replay;
        cards = cards.saturating_add(folded);
        lines = lines.saturating_add(read);
        newer = newer.saturating_add(unfolded);
        drifted.extend(differing.into_iter().map(|card| DriftedCard {
            organisation: organisation.clone(),
            card,
        }));
        unread.extend(unreadable.into_iter().map(|line| UnreadLine {
            organisation: organisation.clone(),
            seq: line.seq,
            card: line.card,
            kind: line.kind,
        }));
    }
    let organisations = u64::try_from(organisations.len()).unwrap_or(u64::MAX);
    let replayed = Replayed::new(organisations, cards, lines, newer).ok_or_else(|| {
        Refused::bug("A count of the replay is past 2^53 − 1, which no line's number reaches.")
    })?;
    Ok(ReplayFound {
        replayed,
        drifted,
        broken,
        unread,
    })
}

/// Holds the log of `organisation`, which `store` reads, to its chain, a [`RUN`] of its lines at a time, and names it where the chain is broken. A log in which `replay` found a row whose number is none that a line has is not judged, and is not named: a chain is of numbered lines, and the replay names that row.
///
/// # Errors
///
/// The store's failure, as `first_broken` says.
async fn chain(
    store: &PostgresStore,
    replay: &Replay,
    organisation: &OrganisationId,
) -> Result<Option<BrokenChain>, Failure> {
    if replay.unread.iter().any(|line| line.seq.is_none()) {
        return Ok(None);
    }
    let broken = board_application::first_broken(store, RUN).await?;
    Ok(broken.map(|Broken { seq, how }| BrokenChain {
        organisation: organisation.clone(),
        seq,
        how: published(how).into(),
    }))
}

/// Returns `how` as it is published.
const fn published(how: How) -> HowBroken {
    match how {
        How::Number => HowBroken::Number,
        How::Prev => HowBroken::Prev,
        How::Digest => HowBroken::Digest,
        How::Unreadable => HowBroken::Unreadable,
        How::Head => HowBroken::Head,
    }
}

/// Returns the organisations whose logs a replay of `database`, which `address` names, reads, in the order of their ids: each that access lists, those removed among them, and each other whose log has a last line, by the board's own heads. Nothing binds a log to access's list, and the engine finds its work by the heads, so an organisation that the list lost is worked on as any is. One whose log is in neither is not seen.
///
/// # Errors
///
/// `usage` where there is none; and what [`unkept`] and [`unstored`] read of a failure to read the list and the heads, which ends the command before any log is replayed, and says so: the heads are read all together, so one that does not read fails them all.
async fn organisations(
    database: &Database,
    address: &Address,
) -> Result<BTreeSet<OrganisationId>, Box<Refused>> {
    let doing = "The organisations' reading";
    let before = |refused| saying(refused, "No log was replayed.");
    let listed = access_infrastructure::organisations(database, None, i64::MAX)
        .await
        .map_err(|failure| before(unkept(failure, address, doing, COMMAND)))?;
    let heads = board_application::heads(&PostgresCell::new(database.clone()))
        .await
        .map_err(|failure| before(unstored(failure, address, doing, COMMAND)))?;
    let logged = heads.into_iter().filter_map(|(id, last)| last.map(|_| id));
    let every: BTreeSet<_> = listed
        .into_iter()
        .map(|kept| kept.id)
        .chain(logged)
        .collect();
    if every.is_empty() {
        return Err(none_shown(address));
    }
    Ok(every)
}

/// Refuses the replay that `failure` ended as it read the log of `organisation`, on the database at `address`: as [`unstored`] reads the failure, and by which organisation it ended, whatever the failure was, with nothing said of the others.
fn ended(failure: Failure, address: &Address, organisation: &OrganisationId) -> Box<Refused> {
    let doing = format!("The replay of the organisation `{organisation}`");
    let there = format!(
        "The replay ended at the organisation `{organisation}`, and says nothing of the others."
    );
    saying(unstored(failure, address, &doing, COMMAND), &there)
}

/// Returns `refused` with `sentence` after what its message says, and with its fix.
fn saying(refused: Box<Refused>, sentence: &str) -> Box<Refused> {
    let Refused { refusal, fix } = *refused;
    Refused::of(refusal.with_sentence(sentence), &fix)
}

/// Reads whether `database`, which `address` names, is of this program's tables, as far as a replay reads them: the board's, and access's, which list the organisations.
///
/// # Errors
///
/// `usage` where a history lacks a migration of the board's or of access's, saying which; and what [`unstored`] and [`unkept`] read of a failure to read a history.
async fn fitting(database: &Database, address: &Address) -> Result<(), Box<Refused>> {
    let doing = "The reading of the board's migrations";
    let board = board_infrastructure::fits(database)
        .await
        .map_err(|failure| unstored(failure, address, doing, COMMAND))?;
    match board {
        Fit::Fits => {}
        Fit::Unkept { versions } => return Err(behind(address, BOARD, &versions, &UNKEPT)),
        Fit::Behind { versions } => return Err(behind(address, BOARD, &versions, &BEHIND)),
    }
    let doing = "The reading of access's migrations";
    let access = access_infrastructure::fits(database)
        .await
        .map_err(|failure| unkept(failure, address, doing, COMMAND))?;
    match access {
        Fit::Fits => Ok(()),
        // It keeps the board's history, so it is the program's, whether it keeps some of
        // access's or none.
        Fit::Unkept { versions } | Fit::Behind { versions } => {
            Err(behind(address, ACCESS, &versions, &BEHIND))
        }
    }
}

/// The refusal `usage` of a database at `address` that shows no organisation: a replay of nothing proves nothing of the database. It keeps none, and no log that holds a line, or the role that the command is logged in to it as is one that a row rule binds, which reads none here; the command cannot tell which, so the fix serves both.
fn none_shown(address: &Address) -> Box<Refused> {
    let refused = Refused::usage(
        &format!(
            "The database at `{address}` shows this login no organisation, so nothing was replayed, and nothing is said of what it holds."
        ),
        "Name the database that `serve` serves on, and log in to it as the role that owns its tables, since a row rule shows the program's other roles no organisation. Where it keeps none, there is nothing to replay: `org create` makes one.",
    );
    refused.told([("database", Value::from(address.to_string()))])
}

/// The board, by the name of its context and as a message says whose its migrations are.
const BOARD: (&str, &str) = ("board", "the board's");

/// Access, as [`BOARD`] names the board.
const ACCESS: (&str, &str) = ("access", "access's");

/// What a refusal of a database that lacks migrations says of it, and its fix.
struct Lacking {
    /// What the database is, before the migrations that have not run on it.
    is: &'static str,
    /// The refusal's fix.
    fix: &'static str,
}

/// A database that keeps no history of the board's: most likely, the caller named another database than the program's.
const UNKEPT: Lacking = Lacking {
    is: "keeps none of the board's history, so it is not of this program's tables",
    fix: "Name the database that `serve` serves on: `migrate` brings a database to the program's tables, and `dev replay` writes nothing.",
};

/// A database that keeps the board's history and lacks some migrations: the program's database, which an earlier program brought where it is.
const BEHIND: Lacking = Lacking {
    is: "is behind this program's tables",
    fix: "This program's `migrate` brings the database to the program's tables, unless it refuses the database, and its refusal then says what to do. `dev replay` writes nothing: run `dev replay` again once `migrate` has run on the database.",
};

/// The refusal `usage` of a database at `address` that lacks the migrations of `versions` of `context`, saying what it is as `lacking` does: `dev replay` writes nothing to bring it to the program's tables. Its details name the database, by its host and its name alone, the context and the migrations.
fn behind(
    address: &Address,
    (context, whose): (&str, &str),
    versions: &[i64],
    lacking: &Lacking,
) -> Box<Refused> {
    let migrations = match versions {
        [version] => format!("{whose} migration {version} has not run"),
        [first @ .., last] => {
            let first: Vec<String> = first.iter().map(ToString::to_string).collect();
            format!(
                "{whose} migrations {} and {last} have not run",
                first.join(", ")
            )
        }
        [] => format!("a migration of {whose} has not run"),
    };
    let refused = Refused::usage(
        &format!(
            "The database at `{address}` {}: {migrations} on it.",
            lacking.is
        ),
        lacking.fix,
    );
    refused.told([
        ("database", Value::from(address.to_string())),
        ("context", Value::from(context)),
        ("migrations", Value::from(versions.to_vec())),
    ])
}

#[cfg(test)]
mod tests;
