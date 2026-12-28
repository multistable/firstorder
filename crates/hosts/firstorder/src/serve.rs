// SPDX-License-Identifier: Apache-2.0
//! The server that `serve` runs, and that `up` runs on a database that it made ready: its runtime, its database and the database's migrations, the organisation that `serve` makes as it starts, the first token where it is asked for one, its health, the board's endpoints, which answer for each organisation of the database, the engine's loop beside them, which works in each, its stop on a signal, which waits for the requests that it is answering, and then for the engine's beat in flight and the give-back of its lease, each within a bound, and its end as a fault where that loop ends before.

mod engine;
mod first_token;
mod organisation;

use std::future::{Future, IntoFuture};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::pin::pin;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use board_infrastructure::PostgresStore;
use cli::{Refused, Serve, Serving};
use flow_application::RENEW_SECONDS;
use flow_processes::Every;
use landing_application::Landing;
use pg::{Database, DatabaseRoles, Timeouts};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::{mpsc, oneshot};
use wire::access::OrganisationId;
use wire::{Code, Saying, Served};

use crate::machine::runtime;
use crate::read::OnGitHub;
use crate::refusals::{unopened, unstored};
use crate::tables;

/// The command, as a refusal's fix names it.
const COMMAND: &str = "serve";

/// The path at which the server answers that it runs, which the chart's probes of a start and of a life ask, as a test of the charts' checks holds.
const HEALTH: &str = "/healthz";

/// The path at which the server answers whether it can serve, which the chart's probe of readiness asks, as a test of the charts' checks holds.
const READY: &str = "/readyz";

/// What the program sets of `serve`, which its composition gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// What every connection to the database is set to: a lock waited for, and a transaction left idle, at most, so that a server that froze in mid-transaction holds nobody up for long.
    pub(crate) timeouts: Timeouts,
    /// How long a stop waits, at most, for the requests that the server is answering, whatever a client holds open; a request that is still being answered then goes on until the program ends. From then, or from when the requests are answered, where that comes first, it waits as long again, at most, for the engine's beat in flight and the give-back of its lease, together, and the program answers.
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
    /// The forge that the engine reads the cards' pulls from, as `dev read` asks it.
    pub(crate) forge: OnGitHub<'a>,
    /// What the program sets of `serve`.
    pub(crate) settings: Settings,
}

impl Serve for Server<'_> {
    fn serve(
        &self,
        serving: Serving,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>> {
        runtime(tokio::runtime::Builder::new_multi_thread())?.block_on(async {
            let forge = self.forge.forge()?;
            let landing = Landing::new(forge);
            served(serving, self.settings, landing, signals, saying).await
        })
    }
}

/// Listens where `serving` says, opens its database, brings its tables to the program's, builds the board's store and access's on it bound to the organisation that `serve` makes as it starts, makes that organisation where its policy names an owner and it is not kept already, and takes its policy, writes and keeps the first token where it is asked for one, then serves by [`run`], which says to `saying` that it listens, and where, until what `stops` gives ends, and answers where it listened and the number of the policy that it took.
///
/// It listens first, so that an address that it cannot take is refused before anything connects. The policy was read and judged before it is handed here.
async fn served<S, F>(
    serving: Serving,
    settings: Settings,
    landing: Landing,
    stops: S,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<Served, Box<Refused>>
where
    S: FnOnce() -> Result<F, Box<Refused>>,
    F: Future<Output = ()> + Send + 'static,
{
    let Serving {
        database,
        policy: files,
        people,
        listen,
        first_token,
    } = serving;
    let address = crate::database::address(&database)?;
    let socket = TcpListener::bind(listen)
        .await
        .map_err(|error| unbound(&error, listen))?;
    let listened = socket.local_addr().map_err(|error| {
        Refused::bug(&format!("The address listened on is not known: {error}."))
    })?;
    let database = Database::open(&address, settings.timeouts)
        .await
        .map_err(|failure| unopened(&failure, &address, COMMAND))?;
    // The server runs every context's store today as the one database role that it connects as, the migrations', which owns the tables, and so holds every right on them, whatever is granted, and is bound by no row rule; so each context's migrations are told that role for the callers' and for the platform's alike. That a store is run as either of those two is designed and not built. `doctor --replay`, `migrate`, `org create` and `org list` run their stores too as whatever database role the address that they are given names.
    let role = database.role();
    let roles = DatabaseRoles {
        callers: &role,
        platform: &role,
    };
    tables::migrated(&database, roles, &address, COMMAND).await?;
    let bound = crate::database::local(&database)?;
    let store = PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound);
    organisation::made(&access, &database, &people, &address).await?;
    let policy = board_application::keep_policy_files(&store, &files)
        .await
        .map_err(|failure| unstored(failure, &address, "The policy's keeping", COMMAND))?;
    if let Some(file) = first_token {
        first_token::given(&store, &access, &people, listened, &file, &address).await?;
    }
    let line = Saying::Listening {
        address: listened.to_string(),
        whom: None,
    };
    let ready = Ready {
        socket,
        line,
        database,
        landing,
        settings,
    };
    run(ready, stops, saying).await?;
    Ok(Served {
        listened: listened.to_string(),
        policy,
    })
}

/// What a command that serves has made ready before it does.
pub(crate) struct Ready {
    /// The socket that it listens on.
    pub(crate) socket: TcpListener,
    /// The line that it says once it serves, which says where it listens.
    pub(crate) line: Saying,
    /// The database that it serves, whose tables are the program's.
    pub(crate) database: Database,
    /// Landing, over the forge that its engine reads the cards' pulls from.
    pub(crate) landing: Landing,
    /// How long a stop waits, among what the program sets of `serve`.
    pub(crate) settings: Settings,
}

/// Serves what `ready` holds, and runs the engine's loop beside, until what `stops` gives ends, and says to `saying` the line of `ready` as it begins. Its endpoints answer for each organisation of the database, on the stores that [`stores`] makes for each request; its engine works in each that has work, on the stores that its value binds to that one, and asks access for its platform's actor there. The engine beats at each tick of an interval of `RENEW_SECONDS`, the first at once; where another program's engine holds the lease, it says so to `saying` once each time it begins to stand by, and each failure that it tells, and each card that it passed over, is a log line. A stop waits for the requests that the server is answering for `settings.stop` at most; one that is still being answered then goes on until the program ends. Then, or once the requests are answered, where that comes first, it tells the engine's loop to stop, as [`beside`] says, waits for it as long again at most, and ends. Where the loop ends before it is told to stop, this ends at once, with the loop.
///
/// It calls `stops` only once it serves. For `serve`, and for `up` on a database that is named, the program takes its signals then, so that one that comes while it starts ends it as the system ends a program, at once and with no line, whatever it waits on; `up` on a Postgres of its own took them as soon as that ran, so that one that comes while the tables are made ends that Postgres too, and `stops` gives the stop that it holds. It says its line only after that, so that a refusal is its one line, and a stop sent on seeing the line is taken. Where that line did not go out, it ends at once, before it serves, since nobody would know where.
///
/// # Errors
///
/// What `stops` refuses; and `bug` where the line did not go out, the server stopped of itself, or the engine's loop ended otherwise than by its stop.
pub(crate) async fn run<S, F>(
    ready: Ready,
    stops: S,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<(), Box<Refused>>
where
    S: FnOnce() -> Result<F, Box<Refused>>,
    F: Future<Output = ()> + Send + 'static,
{
    let Ready {
        socket,
        line,
        database,
        landing,
        settings,
    } = ready;
    let engine = engine::engine(&database, landing);
    let routes = router(stores(database.clone())).with_state(database);
    let stop = stops()?;
    if !saying(&line) {
        return Err(Refused::bug(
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
        |halted, standing| looped(engine, halted, standing),
        saying,
        settings.stop,
    )
    .await
}

/// Returns the router that the server serves: the two paths of its health, and the board's endpoints, which ask `stores` for each request. The database that its readiness asks is its state, which the caller gives it, so that a test reads what it mounts with no database.
fn router(
    stores: impl Fn(
        &OrganisationId,
    ) -> board_api::Stores<PostgresStore, access_infrastructure::PostgresStore>
    + Clone
    + Send
    + Sync
    + 'static,
) -> Router<Database> {
    Router::new()
        .route(HEALTH, get(healthz))
        .route(READY, get(readyz))
        .merge(board_api::endpoints(stores).with_state::<Database>(()))
}

/// Returns what makes an organisation's stores, the board's and access's, on `database` bound to that organisation, as the endpoints ask it for each request. It takes a clone of the pool and asks the database nothing, so that a request for an organisation that there is none of makes nothing there.
fn stores(
    database: Database,
) -> impl Fn(&OrganisationId) -> board_api::Stores<PostgresStore, access_infrastructure::PostgresStore>
+ Clone
+ Send
+ Sync
+ 'static {
    move |organisation| {
        let bound = access_infrastructure::bound(database.clone(), organisation);
        board_api::Stores {
            board: PostgresStore::new(bound.clone()),
            access: access_infrastructure::PostgresStore::new(bound),
        }
    }
}

/// Runs the engine's loop, which `engine` makes, beside `server`, until the server ends, `cut` does, or the loop does, and says to `saying` each line that the loop sends. It hands `engine` what ends once the loop is told to stop, which is once the server ended or the wait for it was cut (a request that is still being answered then goes on until the program ends), and where the loop sends what the program says. The loop then ends after its beat in flight and the give-back of its lease, which it waits for `bound` at most, together; what still runs then is cut, and nothing tells it. It returns once it has said every line that the loop sent: a stand-by that the last beat told is said too.
///
/// A loop that ends before it is told to stop, by a panic or otherwise, ends this at once, whatever requests the server is answering, so that no program goes on answering with no engine behind it; and where the server ended, or the wait for it was cut, at that same moment, the loop's end is the answer.
///
/// # Errors
///
/// `bug` where the loop ended before it was told to stop; where the server stopped of itself; and, where it did not, where the loop panicked once it was told to stop.
async fn beside<L>(
    server: impl Future<Output = io::Result<()>>,
    cut: impl Future<Output = ()>,
    engine: impl FnOnce(oneshot::Receiver<()>, mpsc::UnboundedSender<Saying>) -> L,
    saying: &mut dyn FnMut(&Saying) -> bool,
    bound: Duration,
) -> Result<(), Box<Refused>>
where
    L: Future<Output = ()> + Send + 'static,
{
    let (halt, halted) = oneshot::channel::<()>();
    let (standing, mut stands) = mpsc::unbounded_channel::<Saying>();
    let mut beating = tokio::spawn(engine(halted, standing));
    let mut server = pin!(server);
    let mut cut = pin!(cut);
    // How the server ended, or none where the loop ended first.
    let stopped = loop {
        tokio::select! {
            // The loop's end is read first, so that one that is ready with the server's is the same answer at every run.
            biased;
            _ = &mut beating => break None,
            ended = &mut server => break Some(ended.map_err(|error| Refused::bug(&format!("The server stopped: {error}.")))),
            () = &mut cut => break Some(Ok(())),
            Some(said) = stands.recv() => {
                // A line that did not go out is not said again: the next stand-by says it.
                let _ = saying(&said);
            }
        }
    };
    drop(halt);
    let ended = match stopped {
        // The loop has answered, and to ask a task that has answered again is a panic.
        None => Err(unlooped()),
        Some(stopped) => match tokio::time::timeout(bound, beating).await {
            Ok(Err(_)) => stopped.and_then(|()| Err(unlooped())),
            Ok(Ok(())) | Err(_) => stopped,
        },
    };
    while let Ok(said) = stands.try_recv() {
        let _ = saying(&said);
    }
    ended
}

/// Refuses as a `bug` a loop of the engine's that ended otherwise than by its stop. It takes nothing of how the loop ended, since the error of a task that panicked prints the panic's own words, which may hold a value from outside; a panic's place is in its log line.
fn unlooped() -> Box<Refused> {
    Refused::bug(
        "The engine's loop ended, and not by the program's stop, so the program ended with it.",
    )
}

/// Runs `engine`'s loop until `halted` ends, sending to `standing` what the program says each time the engine begins to stand by, and writing each failure that it tells, and each card that it passed over, as a log line. Taking the lease is not said.
async fn looped(
    engine: engine::Engine,
    halted: oneshot::Receiver<()>,
    standing: mpsc::UnboundedSender<Saying>,
) {
    // The one place that the loop's ticks are made: as its first beat begins, so that each is counted from when the beat before began.
    let mut ticks = Every::new(Duration::from_secs(RENEW_SECONDS.into()));
    let halted = async move {
        let _ = halted.await;
    };
    flow_processes::run(&engine, &mut ticks, halted, |told| {
        if let Some(said) = crate::logging::told(&told) {
            let _ = standing.send(said);
        }
    })
    .await;
}

/// Ends once `bound` has passed after `begun` says that a stop began, so that the stop waits no longer for the requests that are still being answered then, which go on until the program ends; never where no stop began.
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
pub(crate) fn signals() -> Result<impl Future<Output = ()> + Send + 'static, Box<Refused>> {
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

/// Takes the signal `kind` from now on, so that it ends the program no longer, and returns what tells each one that comes.
///
/// # Errors
///
/// `bug` where it cannot be taken.
pub(crate) fn taken(kind: SignalKind) -> Result<Signal, Box<Refused>> {
    signal(kind).map_err(|error| Refused::bug(&format!("A signal cannot be taken: {error}.")))
}

/// Answers that the program runs: always 200, once it serves. `serve` binds its socket before the database opens, so a request that comes while the program starts waits, whole, until it serves, and gets no answer where the start fails; `up` binds its own last, once the database is ready, so nothing listens there while it makes that.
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
fn unbound(error: &io::Error, listen: SocketAddr) -> Box<Refused> {
    let unbound = if error.kind() == ErrorKind::AddrInUse {
        Refused::new(
            Code::AddressTaken,
            &format!("The address to listen on, `{listen}`, is held by another program."),
            "Listen elsewhere, with `--listen <host>:<port>`, or stop the program that holds the address.",
        )
    } else {
        Refused::usage(
            &format!("The address `{listen}` cannot be listened on: {error}."),
            "Give `--listen` an address of this machine, and a port that its user may take.",
        )
    };
    unbound.told([("listen", Value::from(listen.to_string()))])
}

#[cfg(test)]
mod tests;
