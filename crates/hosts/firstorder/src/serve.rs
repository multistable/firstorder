// SPDX-License-Identifier: Apache-2.0
//! The server that `serve` runs: its runtime, its database and the database's migrations, the first token where it is asked for one, its health, the board's endpoints, the engine's loop beside them, and its stop on a signal, which waits for the requests that it is answering, and the engine's beat in flight, within a bound.

mod engine;
mod first_token;

use std::ffi::OsString;
use std::future::{Future, IntoFuture};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::pin::pin;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use board_application::Failure;
use board_infrastructure::PostgresStore;
use cli::{Reading, Serve, Serving, Unserved};
use flow_application::{Landing, RENEW_SECONDS};
use flow_processes::Every;
use pg::{Address, Database, Timeouts};
use serde_json::{Map, Value};
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::{mpsc, oneshot};
use wire::policy::Policy;
use wire::{Code, Refusal, Saying, Served};

use crate::read::OnGitHub;

/// What the program sets of `serve`, which its composition gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// What every connection to the database is set to: a lock waited for, and a transaction left idle, at most, so that a server that froze in mid-transaction holds nobody up for long.
    pub(crate) timeouts: Timeouts,
    /// How long a stop waits, at most, for the requests that the server is answering, whatever a client holds open; it then ends them, and the program answers.
    pub(crate) stop: Duration,
}

/// The program's own settings: a lock waited for 5 s, a transaction left idle for 10 s, and a stop that waits 10 s, each at most.
pub(crate) const SETTINGS: Settings = Settings {
    timeouts: Timeouts {
        lock: Duration::from_secs(5),
        idle: Duration::from_secs(10),
    },
    stop: Duration::from_secs(10),
};

/// The server, with what the program's environment and its composition gave it.
pub(crate) struct Server<'a> {
    /// The value of `FIRSTORDER_DATABASE`, where it is set.
    pub(crate) variable: Option<OsString>,
    /// The forge that the engine reads the cards' pulls from, as `dev read` asks it.
    pub(crate) forge: OnGitHub<'a>,
    /// What the program sets of `serve`.
    pub(crate) settings: Settings,
    /// Writes a line to the program's standard error: a failure that the engine tells.
    pub(crate) errors: fn(&str),
}

impl Serve for Server<'_> {
    fn variable(&self) -> Option<OsString> {
        self.variable.clone()
    }

    fn read(&self, text: &str) -> Reading {
        match Address::read(text) {
            Ok(address) if address.holds_password() => Reading::Password,
            Ok(_) => Reading::Address,
            Err(unread) => Reading::Unread {
                why: unread.to_string(),
                fix: unread.fix().map(str::to_owned),
            },
        }
    }

    fn serve(
        &self,
        serving: Serving,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Unserved>> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| bug(&format!("The runtime did not start: {error}.")))?;
        runtime.block_on(async {
            let forge = self.forge.forge().map_err(|unasked| {
                Box::new(Unserved {
                    refusal: unasked.refusal,
                    fix: unasked.fix,
                })
            })?;
            let landing = Landing::new(forge);
            served(
                serving,
                self.settings,
                landing,
                signals,
                saying,
                self.errors,
            )
            .await
        })
    }
}

/// Listens where `serving` says, opens its database, brings its tables to the program's and takes its policy, writes and keeps the first token where it is asked for one, asks access for the platform's actor, then says to `saying` that it listens, and where, and serves, and runs the engine's loop beside, until what `stops` gives ends, and answers where it listened and the number of the policy that it took. The engine beats at each tick of an interval of `RENEW_SECONDS`, the first at once; where another program's engine holds the lease, it says so to `saying` once each time it begins to stand by, and `errors` writes each failure that it tells to standard error. A stop waits for the requests that the server is answering for `settings.stop` at most, and then ends them; it ends the engine's loop after its beat in flight, which it waits for as long again at most, and then ends.
///
/// It listens first, so that an address that it cannot take is refused before anything connects. It calls `stops` only once it serves: the program takes its signals then, so that one that comes while it starts ends it as the system ends a program, at once and with no line, whatever it waits on. It says that it listens only after that, so that a refusal is its one line, and a stop sent on seeing the line is taken. Where that line did not go out, it ends at once, before it serves, since nobody would know where. The policy was read and judged before it is handed here.
async fn served<S, F>(
    serving: Serving,
    settings: Settings,
    landing: Landing,
    stops: S,
    saying: &mut dyn FnMut(&Saying) -> bool,
    errors: fn(&str),
) -> Result<Served, Box<Unserved>>
where
    S: FnOnce() -> Result<F, Box<Unserved>>,
    F: Future<Output = ()> + Send + 'static,
{
    let Serving {
        database,
        policy: files,
        listen,
        first_token,
    } = serving;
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
    let database = Database::open(&address, settings.timeouts)
        .await
        .map_err(|failure| unopened(&failure, &address))?;
    migrated(&database, &address).await?;
    let store = PostgresStore::new(database.clone());
    let policy = board_application::keep_policy_files(&store, &files)
        .await
        .map_err(|failure| unstored(failure, &address, "The policy's keeping"))?;
    if let Some(file) = first_token {
        let people = Policy::read(&files)
            .map_err(|_| bug("The policy taken, which was judged, does not read."))?
            .people;
        let access = access_infrastructure::PostgresStore::new(database.clone());
        first_token::given(&store, &access, &people, listened, &file, &address).await?;
    }
    let engine = engine::engine(&database, &files, &address, landing).await?;
    let access = access_infrastructure::PostgresStore::new(database.clone());
    let routes = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .with_state(database)
        .merge(board_api::endpoints(store, access));
    let stop = stops()?;
    let said = saying(&Saying::Listening {
        address: listened.to_string(),
    });
    if !said {
        return Err(bug(
            "The line that says where the server listens did not go out, so it does not serve.",
        ));
    }
    let (stopping, begun) = oneshot::channel();
    let server = axum::serve(socket, routes).with_graceful_shutdown(async move {
        stop.await;
        let _ = stopping.send(());
    });
    beside(
        server.into_future(),
        cut(begun, settings.stop),
        engine,
        saying,
        errors,
        settings.stop,
    )
    .await?;
    Ok(Served {
        listened: listened.to_string(),
        policy,
    })
}

/// Runs `engine`'s loop beside `server` until the server ends, or `cut` does, saying to `saying` each time the engine begins to stand by, and writing each failure that it tells with `errors`; then ends the loop after its beat in flight, which it waits for `bound` at most, and says a stand-by that this last beat told. Taking the lease is not said.
///
/// # Errors
///
/// `bug` where the server stopped of itself.
async fn beside(
    server: impl Future<Output = io::Result<()>>,
    cut: impl Future<Output = ()>,
    engine: engine::Engine,
    saying: &mut dyn FnMut(&Saying) -> bool,
    errors: fn(&str),
    bound: Duration,
) -> Result<(), Box<Unserved>> {
    let (halt, halted) = oneshot::channel::<()>();
    let (standing, mut stands) = mpsc::unbounded_channel::<()>();
    let beating = tokio::spawn(async move {
        // The one place that the loop's ticks are made: as its first beat begins, so that each is counted from when the beat before began.
        let mut ticks = Every::new(Duration::from_secs(RENEW_SECONDS.into()));
        let halted = async move {
            let _ = halted.await;
        };
        flow_processes::run(&engine, &mut ticks, halted, |told| {
            match engine::line(&told) {
                Some(line) => errors(&line),
                None => {
                    let _ = standing.send(());
                }
            }
        })
        .await;
    });
    let mut server = pin!(server);
    let mut cut = pin!(cut);
    let ended = loop {
        tokio::select! {
            ended = &mut server => break ended.map_err(|error| bug(&format!("The server stopped: {error}."))),
            () = &mut cut => break Ok(()),
            Some(()) = stands.recv() => {
                // A line that did not go out is not said again: the next stand-by says it.
                let _ = saying(&Saying::StandingBy);
            }
        }
    };
    drop(halt);
    // The loop ends after its beat in flight, and is ended where that beat runs past the bound.
    let _ = tokio::time::timeout(bound, beating).await;
    // What the last beat told is said too: a stand-by that began as the server ended.
    while stands.try_recv().is_ok() {
        let _ = saying(&Saying::StandingBy);
    }
    ended
}

/// Brings the tables of the database at `address` to the program's: access's migrations first, then the board's, then the flow's, bottom-up, as the contexts import one another, so that a table of the board may name one of access's.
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
        .map_err(|failure| unstored(failure, address, "The board's migrations"))?;
    flow_infrastructure::migrate(database)
        .await
        .map_err(|failure| unflowed(failure, address, "The flow's migrations"))
}

/// Ends once `bound` has passed after `begun` says that a stop began, so that the requests still answered then end with the server; never where no stop began.
async fn cut(begun: oneshot::Receiver<()>, bound: Duration) {
    if begun.await.is_ok() {
        tokio::time::sleep(bound).await;
    } else {
        std::future::pending::<()>().await;
    }
}

/// Takes the two signals that stop the server, an interrupt and a request to end, from now on, and returns what ends once either comes.
///
/// # Errors
///
/// `bug` where a signal cannot be taken.
fn signals() -> Result<impl Future<Output = ()> + Send + 'static, Box<Unserved>> {
    let taken =
        |kind| signal(kind).map_err(|error| bug(&format!("A signal cannot be taken: {error}.")));
    let (mut interrupt, mut terminate) = (
        taken(SignalKind::interrupt())?,
        taken(SignalKind::terminate())?,
    );
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {},
            _ = terminate.recv() => {},
        }
    })
}

/// Answers that the program runs: always 200, once it serves. The socket is bound before the database opens, so a request that comes while the program starts waits, whole, until it serves, and gets no answer where the start fails.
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
    let unbound = if error.kind() == ErrorKind::AddrInUse {
        Box::new(Unserved {
            refusal: Refusal::new(
                Code::AddressTaken,
                &format!("The address to listen on, `{listen}`, is held by another program."),
            ),
            fix: "Listen elsewhere, with `--listen <host>:<port>`, or stop the program that holds the address.".to_owned(),
        })
    } else {
        usage(
            &format!("The address `{listen}` cannot be listened on: {error}."),
            "Give `--listen` an address of this machine, and a port that its user may take.",
        )
    };
    told(*unbound, [("listen", listen.to_string())])
}

/// Reads why the database at `address` could not be opened: not reached, `away`; refused by the server with a code, as for a password that fails or a database that it does not hold, `usage`, since the address is what is wrong; a failure of the driver's, for which Postgres gave no code, as where the server asks for a way to sign in that the driver lacks, `usage` too, beside the server's own refusals, saying only what is known; anything else, a `bug`.
fn unopened(failure: &pg::Failure, address: &Address) -> Box<Unserved> {
    let database = ("database", address.to_string());
    let unopened = match failure {
        pg::Failure::Busy | pg::Failure::Lost => away(address),
        pg::Failure::Reported {
            code: None,
            words: _,
        } => usage(
            &format!("The database at `{address}` was not opened. {failure}"),
            "See that the database asks its clients for a password, plain or SCRAM, which is the way to sign in that this program speaks. If it does, report the refusal, with the line that ran it.",
        ),
        pg::Failure::Reported {
            code: Some(code),
            words: _,
        } => {
            let refused = usage(
                &format!("The database at `{address}` refused the connection. {failure}"),
                &format!(
                    "Name a database that its server lets this user into, in `{}`, and give the password there or in `PGPASSWORD`.",
                    cli::DATABASE_VARIABLE
                ),
            );
            return told(*refused, [database, ("postgres_code", code.clone())]);
        }
        pg::Failure::Unique { constraint: _ } | pg::Failure::OutOfOrder => bug(&format!(
            "The database at `{address}` was not opened: {failure}"
        )),
    };
    told(*unopened, [database])
}

/// Reads why the board's store did not do what `doing` names, its migrations, the policy's keeping or the first token's: a lock or a connection not given in time, `busy`, since another program holds the lock and a new start may pass; the connection lost, `away`; anything else, a `bug`, with what the store says of it: a history that does not fit the migrations, a policy kept that does not read, or another program that kept a policy first twice over.
fn unstored(failure: Failure, address: &Address, doing: &str) -> Box<Unserved> {
    let unstored = match failure {
        Failure::Busy => Box::new(Unserved {
            refusal: Refusal::new(
                Code::Busy,
                &format!(
                    "{doing} on the database at `{address}` waited past their bound for a lock, which another program holds, or for a connection."
                ),
            ),
            fix: "Run `serve` again once the other program lets the lock go.".to_owned(),
        }),
        Failure::Lost => away(address),
        Failure::Raced => bug(&format!(
            "{doing} on the database at `{address}` lost to another program's twice."
        )),
        Failure::Misused(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
        Failure::Corrupt(sentence) => bug(&format!(
            "{doing} on the database at `{address}` did not run: {sentence}"
        )),
    };
    told(*unstored, [("database", address.to_string())])
}

/// Returns `unserved` with `facts` as its refusal's details, each under its key, so that a caller reads them there and not out of its message: the database, by its host and its name alone; Postgres's code; the address to listen on.
fn told<const N: usize>(unserved: Unserved, facts: [(&str, String); N]) -> Box<Unserved> {
    let Unserved { refusal, fix } = unserved;
    let details: Map<String, Value> = facts
        .into_iter()
        .map(|(key, value)| (key.to_owned(), Value::from(value)))
        .collect();
    Box::new(Unserved {
        refusal: refusal.with_details(details),
        fix,
    })
}

/// Reads why access's store did not do what `doing` names, its migrations, as [`unstored`] reads the board's store's failure of the same case: a lock or a connection not given in time, `busy`; the connection lost, `away`; anything else, a `bug`, with what the store says of it.
fn unkept(failure: access_application::Failure, address: &Address, doing: &str) -> Box<Unserved> {
    let read = match failure {
        access_application::Failure::Busy => Failure::Busy,
        access_application::Failure::Lost => Failure::Lost,
        access_application::Failure::Misused(sentence) => Failure::Misused(sentence),
        access_application::Failure::Corrupt(sentence) => Failure::Corrupt(sentence),
    };
    unstored(read, address, doing)
}

/// Reads why the flow's store did not do what `doing` names, its migrations, as [`unstored`] reads the board's store's failure of the same case: a lock or a connection not given in time, `busy`; the connection lost, `away`; anything else, a `bug`, with what the store says of it.
fn unflowed(failure: flow_ports::Failure, address: &Address, doing: &str) -> Box<Unserved> {
    let read = match failure {
        flow_ports::Failure::Busy => Failure::Busy,
        flow_ports::Failure::Lost => Failure::Lost,
        flow_ports::Failure::Superseded => {
            Failure::Misused("A unit of the flow was fenced for a lease that another claimed.")
        }
        flow_ports::Failure::Misused(sentence) => Failure::Misused(sentence),
        flow_ports::Failure::Corrupt(sentence) => Failure::Corrupt(sentence),
    };
    unstored(read, address, doing)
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

#[cfg(test)]
mod tests;
