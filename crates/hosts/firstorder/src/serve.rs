// SPDX-License-Identifier: Apache-2.0
//! The server that `serve` runs: its runtime, its database and the database's migrations, the first token where it is asked for one, its routes, and its stop on a signal.

mod first_token;

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use board_application::Failure;
use board_infrastructure::PostgresStore;
use cli::{Serve, Serving, Unserved};
use pg::{Address, Database, Timeouts};
use tokio::net::TcpListener;
use tokio::signal::unix::{Signal, SignalKind, signal};
use wire::policy::Policy;
use wire::{Code, Refusal, Served};

/// What every connection to the database is set to: a lock waited for 5 s at most, and a transaction left idle for 10 s at most, so that a server that froze in mid-transaction holds nobody up for long.
const TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(5),
    idle: Duration::from_secs(10),
};

/// The server, with what the program's environment gave it.
pub(crate) struct Server {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub(crate) variable: Option<OsString>,
}

impl Serve for Server {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn serve(&self, serving: Serving) -> Result<Served, Box<Unserved>> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| bug(&format!("The runtime did not start: {error}.")))?;
        runtime.block_on(served(serving))
    }
}

/// Listens where `serving` says, opens its database, brings its tables to the program's and takes its policy, writes and keeps the first token where it is asked for one, then serves until the program is told to stop, and answers where it listened and the number of the policy in force.
///
/// It listens first, so that an address that it cannot take is refused before anything connects. The policy was read and judged before it is handed here.
async fn served(serving: Serving) -> Result<Served, Box<Unserved>> {
    let Serving {
        database,
        policy: files,
        listen,
        first_token,
    } = serving;
    let mut stops = stops()?;
    let address = Address::read(&database).map_err(|unread| {
        usage(
            &format!("The database's address does not read. {unread}"),
            &format!(
                "Name the database in `{}` as `postgresql://<user>:<password>@<host>:<port>/<database>`.",
                cli::DATABASE_VARIABLE
            ),
        )
    })?;
    let socket = TcpListener::bind(listen)
        .await
        .map_err(|error| unbound(&error, listen))?;
    let listened = socket
        .local_addr()
        .map_err(|error| bug(&format!("The address listened on is not known: {error}.")))?;
    let database = Database::open(&address, TIMEOUTS)
        .await
        .map_err(|failure| unopened(&failure, &address))?;
    migrated(&database, &address).await?;
    let store = PostgresStore::new(database.clone());
    let policy = board_application::take(&store, &files)
        .await
        .map_err(|failure| unstored(failure, &address, "The policy's keeping"))?;
    if let Some(file) = first_token {
        let people = Policy::read(&files)
            .map_err(|_| bug("The policy taken, which was judged, does not read."))?
            .people;
        let access = access_infrastructure::PostgresStore::new(database.clone());
        first_token::given(&store, &access, &people, listened, &file, &address).await?;
    }
    let routes = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .with_state(database);
    axum::serve(socket, routes)
        .with_graceful_shutdown(async move {
            let [interrupt, terminate] = &mut stops;
            tokio::select! {
                _ = interrupt.recv() => {},
                _ = terminate.recv() => {},
            }
        })
        .await
        .map_err(|error| bug(&format!("The server stopped: {error}.")))?;
    Ok(Served {
        listened: listened.to_string(),
        policy,
    })
}

/// Brings the tables of the database at `address` to the program's: access's migrations first, then the board's, bottom-up, as the contexts import one another, so that a table of the board may name one of access's.
///
/// # Errors
///
/// `away` where the database is not reached, and `bug` where a history does not fit its migrations or a migration fails.
async fn migrated(database: &Database, address: &Address) -> Result<(), Box<Unserved>> {
    access_infrastructure::migrate(database)
        .await
        .map_err(|failure| unkept(failure, address, "Access's migrations"))?;
    board_infrastructure::migrate(database)
        .await
        .map_err(|failure| unstored(failure, address, "The board's migrations"))
}

/// Returns the two signals that stop the server once it serves, an interrupt and a request to end, each taken from now on, so that one that comes while it starts stops it as soon as it serves.
fn stops() -> Result<[Signal; 2], Box<Unserved>> {
    let taken =
        |kind| signal(kind).map_err(|error| bug(&format!("A signal cannot be taken: {error}.")));
    Ok([
        taken(SignalKind::interrupt())?,
        taken(SignalKind::terminate())?,
    ])
}

/// Answers that the program runs: always 200.
async fn healthz() -> StatusCode {
    StatusCode::OK
}

/// Answers whether the server can serve: 200 where a transaction of its database begins and ends, else 503.
async fn readyz(State(database): State<Database>) -> StatusCode {
    let Ok(transaction) = database.begin().await else {
        return StatusCode::SERVICE_UNAVAILABLE;
    };
    match transaction.finish().await {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

/// Reads why `listen` could not be listened on: held by another program, `address_taken`; for any other reason, `usage`, with the system's words, since the address is what is wrong.
fn unbound(error: &io::Error, listen: SocketAddr) -> Box<Unserved> {
    if error.kind() == ErrorKind::AddrInUse {
        return Box::new(Unserved {
            refusal: Refusal::new(
                Code::AddressTaken,
                &format!("The address to listen on, `{listen}`, is held by another program."),
            ),
            fix: "Listen elsewhere, with `--listen <host>:<port>`, or stop the program that holds the address.".to_owned(),
        });
    }
    usage(
        &format!("The address `{listen}` cannot be listened on: {error}."),
        "Give `--listen` an address of this machine, and a port that its user may take.",
    )
}

/// Reads why the database at `address` could not be opened: not reached, `away`; refused by the server, as for a password that fails or a database that it does not hold, `usage`, since the address is what is wrong; anything else is a `bug`.
fn unopened(failure: &pg::Failure, address: &Address) -> Box<Unserved> {
    match failure {
        pg::Failure::Busy | pg::Failure::Lost => away(address),
        pg::Failure::Reported { code: _, words: _ } => usage(
            &format!("The database at `{address}` refused the connection. {failure}"),
            &format!(
                "Name a database that its server lets this user into, in `{}`, and give the password there or in `PGPASSWORD`.",
                cli::DATABASE_VARIABLE
            ),
        ),
        pg::Failure::Unique { constraint: _ } | pg::Failure::OutOfOrder => bug(&format!(
            "The database at `{address}` was not opened: {failure}"
        )),
    }
}

/// Reads why the board's store did not do what `doing` names, its migrations, the policy's keeping or the first token's: the database not reached, `away`; anything else, a `bug`, with what the store says of it: a history that does not fit the migrations, a policy kept that does not read, or another program that kept a policy first twice over.
fn unstored(failure: Failure, address: &Address, doing: &str) -> Box<Unserved> {
    match failure {
        Failure::Busy | Failure::Lost => away(address),
        Failure::Raced => bug(&format!(
            "{doing} on the database at `{address}` lost to another program's twice."
        )),
        Failure::Misused(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
        Failure::Corrupt(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
    }
}

/// Reads why access's store did not do what `doing` names, its migrations: the database not reached, `away`; anything else, a `bug`, with what the store says of it.
fn unkept(failure: access_application::Failure, address: &Address, doing: &str) -> Box<Unserved> {
    match failure {
        access_application::Failure::Busy | access_application::Failure::Lost => away(address),
        access_application::Failure::Misused(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
        access_application::Failure::Corrupt(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
    }
}

/// The refusal `away`, of the database at `address`, which it names by its host and its name alone.
fn away(address: &Address) -> Box<Unserved> {
    Box::new(Unserved {
        refusal: Refusal::new(
            Code::Away,
            &format!("The database at `{address}` cannot be reached."),
        ),
        fix: "Start the database, or name one that this machine reaches, and run `serve` again."
            .to_owned(),
    })
}

/// The refusal `usage`, with its `message` and its `fix`.
fn usage(message: &str, fix: &str) -> Box<Unserved> {
    Box::new(Unserved {
        refusal: Refusal::new(Code::Usage, message),
        fix: fix.to_owned(),
    })
}

/// The refusal `bug`, with its `message`.
fn bug(message: &str) -> Box<Unserved> {
    Box::new(Unserved {
        refusal: Refusal::new(Code::Bug, message),
        fix: "Report the refusal, with the line that ran it.".to_owned(),
    })
}
