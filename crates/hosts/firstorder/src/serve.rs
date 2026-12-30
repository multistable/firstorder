// SPDX-License-Identifier: Apache-2.0
//! The server: the one part of it that `serve` runs, as [`part`] says, and the two together, as `up` runs them on a database that it made ready. It is its runtime, a database for each part, opened as the part's own database role and refused by [`opened`] where a row rule does not bind that role or the tables are not the program's, its health, the board's endpoints, the one that makes a pool and those of a pool's runner (of a pool), which answer for each organisation of the database, its pages, as [`pages`] says, its one answer to any other path, the front's metrics at an address of their own, as [`metrics`] says, the engine's loop beside them, which works in each, its stop on a signal, which waits for the requests that it is answering, and then for the engine's beat in flight and the give-back of its lease, each within a bound, and its end as a fault where that loop ends before.

mod engine;
mod metrics;
mod nowhere;
mod pages;
mod part;
mod pools;
mod ready;
mod signing;

use std::future::{Future, IntoFuture};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::pin::pin;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use board_infrastructure::PostgresStore;
use cli::{Part, Refused, Serve, Serving};
use flow_application::RENEW_SECONDS;
use flow_infrastructure::PostgresFleet;
use flow_processes::Every;
use landing_application::Landing;
use pg::{Address, Database, Reading};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::{mpsc, oneshot, watch};
use wire::access::OrganisationId;
use wire::{Code, Saying, Served};

use crate::machine::runtime;
use crate::read::OnGitHub;
use crate::refusals::{OpenedBy, unasked, unopened, unserved};
use crate::tables;

use signing::Keys;

/// The path at which the server answers that it runs, which the chart's probes of a start and of a life ask, as a test of the charts' checks holds.
const HEALTH: &str = "/healthz";

/// The path at which the server answers whether it can serve, and which build the program is, as [`ready`] says, which the chart's probe of readiness asks, as a test of the charts' checks holds.
const READY: &str = "/readyz";

/// The front, as a refusal names the part.
pub(crate) const FRONT: &str = "front";

/// The engine as a part, as a refusal names it.
pub(crate) const ENGINE: &str = "engine";

/// What the program sets of `serve`, which its composition gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// How long a stop waits, at most, for the requests that the server is answering, whatever a client holds open; a request that is still being answered then goes on until the program ends. From then, or from when the requests are answered, where that comes first, it waits as long again, at most, for the engine's beat in flight and the give-back of its lease, together, and the program answers.
    pub(crate) stop: Duration,
}

/// The program's own settings: a stop that waits 10 s at most.
pub(crate) const SETTINGS: Settings = Settings {
    stop: Duration::from_secs(10),
};

/// The server, with what the program's environment and its composition gave it.
pub(crate) struct Server<'a> {
    /// The forge that the engine reads the cards' pulls from, as `dev read` asks it. A front that runs alone builds none, and so judges no token.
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
            let landing = || self.forge.forge().map(Landing::new);
            served(serving, self.settings, landing, signals, saying).await
        })
    }
}

/// Listens where `serving` says, where its part listens, and at the address of its metrics too, where the line gives one, opens the part's database, by [`opened`], and then runs the part, by [`part::front`] or [`part::engine`], until what `stops` gives ends, and answers where it listened, where it did. It writes nothing before it serves: it runs no migration and makes no organisation, so that a database that is not of the program's tables is refused and left as it was, and one that holds no organisation is served, with none.
///
/// It calls `landing`, which builds the forge and so judges its token, only where it runs the engine, and before it listens or connects, so that a token that is refused is refused first; and it reads there the files of the keys that its front signs with and checks by. It listens before it connects, so that an address that it cannot take is refused before anything connects, by the flag that gave it.
async fn served<S, F>(
    serving: Serving,
    settings: Settings,
    landing: impl FnOnce() -> Result<Landing, Box<Refused>>,
    stops: S,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Result<Served, Box<Refused>>
where
    S: FnOnce() -> Result<F, Box<Refused>>,
    F: Future<Output = ()> + Send + 'static,
{
    let Serving { database, part } = serving;
    let address = crate::database::address(&database)?;
    let by = OpenedBy::Serve;
    let opening = |part| {
        opened(&address, part, by, |failure| {
            unopened(failure, &address, by.command())
        })
    };
    let listened = match part {
        Part::Front {
            listen,
            metrics,
            signing_key,
            checking_key,
        } => {
            let keys = Keys::read(&signing_key, checking_key.as_deref())?;
            let (socket, listened) = bound(listen, unbound).await?;
            let scraped = match metrics {
                Some(metrics) => Some(bound(metrics, metrics::unbound).await?.0),
                None => None,
            };
            let database = opening(FRONT).await?;
            let line = listening(&listened);
            let fleet = PostgresFleet::new(database.clone());
            let router = metrics::router(fleet, metrics::LIMIT);
            let answers = |stop| {
                let front = answering(socket, database, keys, stop, settings.stop);
                metrics::beside(scraped, router, front)
            };
            part::front(&line, answers, stops, saying).await?;
            Some(listened)
        }
        Part::Engine => {
            let landing = landing()?;
            let database = opening(ENGINE).await?;
            let engine = engine::engine(&database, landing);
            part::engine(engine, settings.stop, stops, saying).await?;
            None
        }
    };
    Ok(Served { listened })
}

/// Listens on `listen`, and returns the socket with the address that it listens on, as a line says it: `listen`, or the port that the system chose where that is `0`. `refused` says why it could not be listened on, by the flag that gave it: [`unbound`] of `--listen`, and [`metrics::unbound`] of `--metrics`.
///
/// # Errors
///
/// What `refused` says; and `bug` where the system does not say where the socket listens.
async fn bound(
    listen: SocketAddr,
    refused: impl FnOnce(&io::Error, SocketAddr) -> Box<Refused>,
) -> Result<(TcpListener, String), Box<Refused>> {
    let socket = TcpListener::bind(listen)
        .await
        .map_err(|error| refused(&error, listen))?;
    let listened = socket.local_addr().map_err(|error| {
        Refused::bug(&format!("The address listened on is not known: {error}."))
    })?;
    Ok((socket, listened.to_string()))
}

/// Returns `serve`'s line that says that it listens on `listened`, which names nobody.
fn listening(listened: &str) -> Saying {
    Saying::Listening {
        address: listened.to_owned(),
        whom: None,
    }
}

/// Opens for the command of `by` the database that the part `part` is to run on, at `address`, whose user is the part's own database role; reads by [`pg::unready`] whether the row rule binds that role and its waits end; and asks [`tables::fitting`] whether the tables are the program's. It is the one way that a part gets a database, for `serve` and for `up` alike, so that no part runs unread. `refused` says why a database could not be opened.
///
/// # Errors
///
/// What `refused`, [`unasked`], [`unserved`] and [`tables::fitting`] refuse.
pub(crate) async fn opened(
    address: &Address,
    part: &str,
    by: OpenedBy,
    refused: impl FnOnce(&pg::Failure) -> Box<Refused>,
) -> Result<Database, Box<Refused>> {
    let database = Database::open(address)
        .await
        .map_err(|failure| refused(&failure))?;
    let reasons = pg::unready(&database).await.map_err(|failure| {
        let doing = "The reading of the database role's standing";
        unasked(failure, address, doing, by.command())
    })?;
    if !reasons.is_empty() {
        return Err(unserved(&reasons, part, &database.role(), address, by));
    }
    tables::fitting(&database, address, by.command()).await?;
    Ok(database)
}

/// What a command that serves both parts has made ready before it does.
pub(crate) struct Ready {
    /// The socket that it listens on.
    pub(crate) socket: TcpListener,
    /// The line that it says once it serves, which says where it listens.
    pub(crate) line: Saying,
    /// The front's database, as [`opened`] opened it.
    pub(crate) front: Database,
    /// The engine's, of the same tables and as another database role, as [`opened`] opened it.
    pub(crate) engine: Database,
    /// Landing, over the forge that its engine reads the cards' pulls from.
    pub(crate) landing: Landing,
    /// How long a stop waits, among what the program sets of `serve`.
    pub(crate) settings: Settings,
}

/// Serves what `ready` holds on the front's database, and runs the engine's loop beside on the engine's, until what `stops` gives ends, and says to `saying` the line of `ready` as it begins. Its endpoints answer for each organisation of the database, on the stores that [`stores`] makes for each request; its engine works in each that has work, on the stores that its value binds to that one, and asks access for its platform's actor there. Its front signs by a key that it draws as it starts, by [`Keys::drawn`], so that one machine needs none. The engine beats at each tick of an interval of `RENEW_SECONDS`, the first at once; where another program's engine holds the lease, it says so to `saying` once each time it begins to stand by, and each failure that it tells, and each card that it passed over, is a log line. A stop waits for the requests that the server is answering for `settings.stop` at most; one that is still being answered then goes on until the program ends. Then, or once the requests are answered, where that comes first, it tells the engine's loop to stop, as [`beside`] says, waits for it as long again at most, and ends. Where the loop ends before it is told to stop, this ends at once, with the loop.
///
/// It calls `stops` only once it serves. For `up` on a database that is named, as for a part that `serve` runs alone, the program takes its signals then, so that one that comes while it starts ends it as the system ends a program, at once and with no line, whatever it waits on; `up` on a Postgres of its own took them as soon as that ran, so that one that comes while the tables are made ends that Postgres too, and `stops` gives the stop that it holds. It says its line only after that, so that a refusal is its one line, and a stop sent on seeing the line is taken. Where that line did not go out, it ends at once, before it serves, since nobody would know where.
///
/// # Errors
///
/// What [`Keys::drawn`] and `stops` refuse; and `bug` where the line did not go out, the server stopped of itself, or the engine's loop ended otherwise than by its stop.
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
        front,
        engine,
        landing,
        settings,
    } = ready;
    let engine = engine::engine(&engine, landing);
    let keys = Keys::drawn()?;
    let stop = stops()?;
    listens(&line, saying)?;
    beside(
        answering(socket, front, keys, stop, settings.stop),
        |halted, standing| looped(engine, halted, standing),
        saying,
        settings.stop,
    )
    .await
}

/// Says to `saying` the line `line`, which says where the server listens.
///
/// # Errors
///
/// `bug` where it did not go out: the server then ends before it serves, since nobody would know where.
fn listens(line: &Saying, saying: &mut dyn FnMut(&Saying) -> bool) -> Result<(), Box<Refused>> {
    if saying(line) {
        return Ok(());
    }
    Err(Refused::bug(
        "The line that says where the server listens did not go out, so it does not serve.",
    ))
}

/// Answers the requests that come to `socket`, on the stores that [`stores`] and [`pools::calls`] make of `database` for each, its attempt tokens signed by `keys`, until `stop` ends, and then the requests that it is answering, for `bound` at most, as [`ended`] says. A `claim` that waits is told of the stop as it begins, and is answered at once.
///
/// # Errors
///
/// What [`ended`] says.
async fn answering(
    socket: TcpListener,
    database: Database,
    keys: Keys,
    stop: impl Future<Output = ()> + Send + 'static,
    bound: Duration,
) -> Result<(), Box<Refused>> {
    let (running, waits) = watch::channel(());
    let pooled = database.clone();
    let calls = move |organisation: &OrganisationId| {
        let bound = access_infrastructure::bound(pooled.clone(), organisation);
        pools::calls(organisation, bound, keys.clone(), waits.clone())
    };
    let endpoints = router(stores(database.clone()), calls).with_state(database);
    let (stopping, begun) = oneshot::channel();
    let server = axum::serve(socket, endpoints).with_graceful_shutdown(async move {
        stop.await;
        drop(running);
        let _ = stopping.send(());
    });
    ended(server.into_future(), cut(begun, bound)).await
}

/// Ends once `server` does, or once `cut` does: a request that is still being answered then goes on until the program ends.
///
/// # Errors
///
/// `bug` where the server stopped of itself.
async fn ended(
    server: impl Future<Output = io::Result<()>>,
    cut: impl Future<Output = ()>,
) -> Result<(), Box<Refused>> {
    tokio::select! {
        // The server's end is read first, so that one that is ready with the cut is the same answer at every run.
        biased;
        ended = server => ended.map_err(|error| Refused::bug(&format!("The server stopped: {error}."))),
        () = cut => Ok(()),
    }
}

/// Returns the router that the server serves: the two paths of its health; the board's endpoints, which ask `stores` for each request; the making of a pool and those of its runner (of a pool), which ask `calls`; the program's pages; and the one answer to any other path, and to any other method of a path of these. The database that its readiness asks is its state, which the caller gives it, so that a test reads what it mounts with no database.
fn router(
    stores: impl Fn(
        &OrganisationId,
    ) -> board_api::Stores<PostgresStore, access_infrastructure::PostgresStore>
    + Clone
    + Send
    + Sync
    + 'static,
    calls: impl Fn(&OrganisationId) -> pools::Calls + Clone + Send + Sync + 'static,
) -> Router<Database> {
    Router::new()
        .route(HEALTH, get(healthz))
        .route(READY, get(readyz))
        .merge(board_api::endpoints(stores).with_state::<Database>(()))
        .merge(flow_api::making(calls.clone()).with_state::<Database>(()))
        .merge(flow_api::endpoints(calls).with_state::<Database>(()))
        .merge(pages::pages())
        .fallback(nowhere::nowhere)
        // Last, since it gives the answer to the paths that the router holds by now.
        .method_not_allowed_fallback(nowhere::nowhere)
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

/// Runs the engine's loop, which `engine` makes, beside `other`, what the program does but for its engine, until that ends or the loop does, and says to `saying` each line that the loop sends. For a program that runs both parts, `other` is the server, as [`answering`] runs it; for one that runs the engine alone, its stop, and nothing more. It hands `engine` what ends once the loop is told to stop, which is once `other` ended, and where the loop sends what the program says. The loop then ends after its beat in flight and the give-back of its lease, which it waits for `bound` at most, together; what still runs then is cut, and nothing tells it. It returns once it has said every line that the loop sent: a stand-by that the last beat told is said too.
///
/// A loop that ends before it is told to stop, by a panic or otherwise, ends this at once, whatever requests the server is answering, so that no program goes on answering with no engine behind it; and where `other` ended at that same moment, the loop's end is the answer.
///
/// # Errors
///
/// `bug` where the loop ended before it was told to stop; what `other` refused; and, where it refused nothing, `bug` where the loop panicked once it was told to stop.
async fn beside<L>(
    other: impl Future<Output = Result<(), Box<Refused>>>,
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
    let mut other = pin!(other);
    // How the rest of the program ended, or none where the loop ended first.
    let stopped = loop {
        tokio::select! {
            // The loop's end is read first, so that one that is ready with the other's is the same answer at every run.
            biased;
            _ = &mut beating => break None,
            ended = &mut other => break Some(ended),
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

/// Answers whether the server can serve, by [`status`], and beside it, ready or not, which build the program is, by [`ready::said`].
async fn readyz(State(database): State<Database>) -> Response {
    ready::said(status(&database).await, ready::BUILD)
}

/// Returns 200 where a transaction of `database` begins and ends, else 503. A failure is read as a store reads one, so that a connection that was refused is the same log line here: a front that is asked nothing else, since it is not ready, still says why.
async fn status(database: &Database) -> StatusCode {
    let ended = match database.begin().await {
        Ok(transaction) => transaction.finish().await,
        Err(failure) => Err(failure),
    };
    match ended.map_err(Reading::from) {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

/// Reads why `listen`, the address that `--listen` gives, could not be listened on: held by another program, `address_taken`; for any other reason, `usage`, with the system's words, since the address is what is wrong.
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
