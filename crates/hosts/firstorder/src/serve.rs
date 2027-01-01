// SPDX-License-Identifier: Apache-2.0
//! The server: the one part of it that `serve` runs, as [`part`] says, and the two together, as `up` runs them on a database that it made ready. It is its runtime, a database for each part, opened as the part's own database role and refused by [`standing`] where a row rule does not bind that role or the tables are not the program's, its health, the board's endpoints, the one that makes a pool, those of a pool's runner (of a pool), those of a turn host and the one that says why a card waits, which answer for each organisation of the database, the one that the forge sends its deliveries to, as [`deliveries`] says, the addresses at which a person signs in from a browser, as [`sign_in`] says, its pages, as [`pages`] says, its one answer to any other path, the front's metrics at an address of their own, as [`metrics`] says, the engine's loop beside them, which works in each, its stop on a signal, which waits for the requests that it is answering, and then for the engine's beat in flight and the give-back of its lease, each within a bound, and its end as a fault where that loop ends before.

mod cards;
mod deliveries;
mod engine;
mod looped;
mod metrics;
mod nowhere;
mod pages;
mod part;
mod pools;
mod ready;
mod sign_in;
mod signing;
mod turns;

use std::future::{Future, IntoFuture};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use access_infrastructure::PostgresRoutes;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use board_infrastructure::PostgresStore;
use cli::{ListenFlag, Part, Refused, Serve, Serving};
use firstorder_http::PublicAddress;
use flow_infrastructure::PostgresFleet;
use landing_application::{Landing, Receiving};
use landing_infrastructure::deliveries::Secret;
use pg::{Address, Bound, Database, Reading};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::{oneshot, watch};
use wire::access::OrganisationId;
use wire::{Code, Saying, Served};

use crate::database::Opener;
use crate::machine::runtime;
use crate::read::OnGitHub;
use crate::refusals::{OpenedBy, unasked, unserved};
use crate::tables;

use looped::{beside, looped};
use signing::{Keys, Signer};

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
    /// What the part's database is opened with, as those of `migrate`, the operator's commands and `dev replay` are.
    pub(crate) opener: Opener,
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
            let (opener, settings) = (&self.opener, self.settings);
            served(serving, opener, settings, landing, signals, saying).await
        })
    }
}

/// Listens where `serving` says, where its part listens, and at the address of its metrics too, where the line gives one, opens the part's database, by `opener`, reads by [`standing`] whether the part may run on it, and then runs the part, by [`part::front`] or [`part::engine`], until what `stops` gives ends, and answers where it listened, where it did. It writes nothing before it serves: it runs no migration and makes no organisation, so that a database that is not of the program's tables is refused and left as it was, and one that holds no organisation is served, with none.
///
/// It calls `landing`, which builds the forge and so judges its token, only where it runs the engine, and before it listens or connects, so that a token that is refused is refused first; and it reads there the files of the keys that its front signs with and checks by, and of the secret of the forge's app, where the line names one, and the issuer that its line names, or the file of the key that its engine signs with. It listens before it connects, so that an address that it cannot take is refused before anything connects, by the flag that gave it.
async fn served<S, F>(
    serving: Serving,
    opener: &Opener,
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
    let by = OpenedBy::Serve;
    let opening = async |part| {
        let (address, database) = opener.open(&database, by.command()).await?;
        standing(&database, &address, part, by).await?;
        Ok::<_, Box<Refused>>(database)
    };
    let listened = match part {
        Part::Front {
            listen,
            metrics,
            signing_key,
            checking_key,
            delivery_secret,
            issuer,
        } => {
            let keys = Keys::read(&signing_key, checking_key.as_deref())?;
            let secret = delivery_secret
                .as_deref()
                .map(deliveries::secret)
                .transpose()?;
            let people = issuer.as_deref().map(sign_in::read).transpose()?;
            let (socket, listened) = bound(listen, ListenFlag::REQUESTS).await?;
            let scraped = match metrics {
                Some(metrics) => Some(bound(metrics, ListenFlag::METRICS).await?.0),
                None => None,
            };
            let database = opening(FRONT).await?;
            let line = listening(&listened);
            let fleet = PostgresFleet::new(database.clone());
            let router = metrics::router(fleet, metrics::LIMIT);
            let answers = |stop| {
                let front = answering(socket, database, keys, secret, people, stop, settings.stop);
                metrics::beside(scraped, router, front)
            };
            part::front(&line, answers, stops, saying).await?;
            Some(listened)
        }
        Part::Engine { order_signing_key } => {
            let landing = landing()?;
            let keys = Keys::read_engines(&order_signing_key)?;
            let database = opening(ENGINE).await?;
            let engine = engine::engine(&database, landing, keys);
            part::engine(engine, settings.stop, stops, saying).await?;
            None
        }
    };
    Ok(Served { listened })
}

/// Listens on `listen`, and returns the socket with the address that it listens on, as a line says it: `listen`, or the port that the system chose where that is `0`. `flag` is the one that gave it.
///
/// # Errors
///
/// What [`unbound`] says; and `bug` where the system does not say where the socket listens.
async fn bound(
    listen: SocketAddr,
    flag: ListenFlag,
) -> Result<(TcpListener, String), Box<Refused>> {
    let socket = TcpListener::bind(listen)
        .await
        .map_err(|error| unbound(&error, flag, listen))?;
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

/// Opens for the command of `by` the database that the part `part` is to run on, at `address`, whose user is the part's own database role, and reads by [`standing`] whether it may. `refused` says why a database could not be opened.
///
/// # Errors
///
/// What `refused` and [`standing`] refuse.
pub(crate) async fn opened(
    address: &Address,
    part: &str,
    by: OpenedBy,
    refused: impl FnOnce(&pg::Failure) -> Box<Refused>,
) -> Result<Database, Box<Refused>> {
    let database = Database::open(address)
        .await
        .map_err(|failure| refused(&failure))?;
    standing(&database, address, part, by).await?;
    Ok(database)
}

/// Reads whether the part `part` may run on `database`, which the command of `by` opened at `address` as the part's own database role: by [`pg::unready`], whether the row rule binds that role and its waits end; and by [`tables::fitting`], whether the tables are the program's. No part gets a database that this did not read, for `serve` and for `up` alike.
///
/// # Errors
///
/// What [`unasked`], [`unserved`] and [`tables::fitting`] refuse.
async fn standing(
    database: &Database,
    address: &Address,
    part: &str,
    by: OpenedBy,
) -> Result<(), Box<Refused>> {
    let reasons = pg::unready(database).await.map_err(|failure| {
        let doing = "The reading of the database role's standing";
        unasked(failure, address, doing, by.command())
    })?;
    if !reasons.is_empty() {
        return Err(unserved(&reasons, part, &database.role(), address, by));
    }
    tables::fitting(database, address, by.command()).await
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

/// Serves what `ready` holds on the front's database, and runs the engine's loop beside on the engine's, until what `stops` gives ends, and says to `saying` the line of `ready` as it begins. Its endpoints answer for each organisation of the database, on the stores that [`stores`] makes for each request; its engine works in each that has work, on the stores that its value binds to that one, and asks access for its platform's actor there. Its front signs by a key that it draws as it starts, by [`Keys::drawn`], and its engine by another, so that one machine needs none; and its front takes no delivery of the forge's app, whose secret it is not given, and is told of no issuer. The engine beats at each tick of an interval of `RENEW_SECONDS`, the first at once, and sooner where work waits; where another program's engine holds the lease, it says so to `saying` once each time it begins to stand by, and each failure that it tells, and each card that it passed over, is a log line. A stop waits for the requests that the server is answering for `settings.stop` at most; one that is still being answered then goes on until the program ends. Then, or once the requests are answered, where that comes first, it tells the engine's loop to stop, as [`beside`] says, waits for it as long again at most, and ends. Where the loop ends before it is told to stop, this ends at once, with the loop.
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
    let engine = engine::engine(&engine, landing, Keys::drawn(Signer::Engine)?);
    let keys = Keys::drawn(Signer::Front)?;
    let stop = stops()?;
    listens(&line, saying)?;
    beside(
        answering(socket, front, keys, None, None, stop, settings.stop),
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

/// Answers the requests that come to `socket`, on the stores that [`stores`], [`pools::each`], [`turns::each`] and [`cards::each`] make of `database` for each, its attempt tokens signed, and known, by `keys`, and the deliveries of the forge's app told by `secret`, or none taken where there is none, and its people signed in from a browser by `people`, whose public address each endpoint is told, until `stop` ends, and then the requests that it is answering, for `bound` at most, as [`ended`] says. A `claim` that waits is told of the stop as it begins, and is answered at once.
///
/// # Errors
///
/// What [`ended`] says.
async fn answering(
    socket: TcpListener,
    database: Database,
    keys: Keys,
    secret: Option<Secret>,
    people: Option<sign_in::People>,
    stop: impl Future<Output = ()> + Send + 'static,
    bound: Duration,
) -> Result<(), Box<Refused>> {
    let (running, waits) = watch::channel(());
    let bind = binding(database.clone());
    let calls = pools::each(bind.clone(), keys.clone(), waits);
    let hosts = turns::each(bind.clone(), keys.clone());
    let cards = cards::each(bind.clone());
    let public = people.as_ref().map(|people| people.public.clone());
    let signing_in = sign_in::addresses(people, bind.clone());
    let stores = stores(bind);
    let made = stores.clone();
    let routes = PostgresRoutes::new(database.clone());
    let receiving = deliveries::receiving(secret, routes, move |of| made(of).board);
    let browsers = (signing_in, public);
    let endpoints = router(stores, calls, keys, hosts, cards, receiving, browsers);
    let endpoints = endpoints.with_state(database);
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

/// Returns the router that the server serves: the two paths of its health; the endpoint at which a caller asks who they are, and the board's endpoints, which ask `stores` for each request; the making of a pool and those of its runner (of a pool), which ask `calls`; those of a turn host, which know a token by `keys` and ask `hosts`; the one that says why a card waits, which asks `cards`; the endpoint of the forge's deliveries, which hands each to `receiving`, where there is one; the addresses of `signing_in`, at which a person signs in from a browser, and whose sign-in the endpoints take where `public` is the address at which browsers reach the program; the program's pages; and the one answer to any other path, and to any other method of a path of these. The database that its readiness asks is its state, which the caller gives it, so that a test reads what it mounts with no database.
fn router(
    stores: impl Fn(
        &OrganisationId,
    ) -> board_api::Stores<PostgresStore, access_infrastructure::PostgresStore>
    + Clone
    + Send
    + Sync
    + 'static,
    calls: impl Fn(&OrganisationId) -> pools::Calls + Clone + Send + Sync + 'static,
    keys: Keys,
    hosts: impl Fn(&OrganisationId) -> turns::Hosts + Clone + Send + Sync + 'static,
    cards: impl Fn(&OrganisationId) -> cards::Cards + Clone + Send + Sync + 'static,
    receiving: Option<impl Receiving + 'static>,
    (signing_in, public): (Router, Option<PublicAddress>),
) -> Router<Database> {
    let [caller, board, pool, runner, reader] = std::array::from_fn(|_| public.clone());
    Router::new()
        .route(HEALTH, get(healthz))
        .route(READY, get(readyz))
        .merge(sign_in::caller(stores.clone(), caller).with_state::<Database>(()))
        .merge(board_api::endpoints(stores, board).with_state::<Database>(()))
        .merge(flow_api::making(calls.clone(), pool).with_state::<Database>(()))
        .merge(flow_api::endpoints(calls, runner).with_state::<Database>(()))
        .merge(flow_api::turn_endpoints(keys, hosts, public).with_state::<Database>(()))
        .merge(flow_api::card_endpoints(cards, reader).with_state::<Database>(()))
        .merge(landing_api::endpoint(receiving).with_state::<Database>(()))
        .merge(signing_in.with_state::<Database>(()))
        .merge(pages::pages())
        .fallback(nowhere::nowhere)
        // Last, since it gives the answer to the paths that the router holds by now.
        .method_not_allowed_fallback(nowhere::nowhere)
}

/// Returns what binds `database` to an organisation, as what serves a request asks it for the one that the request is of. It takes a clone of the pool (of connections) and asks the database nothing, so that a request for an organisation that there is none of makes nothing there.
fn binding(
    database: Database,
) -> impl Fn(&OrganisationId) -> Bound + Clone + Send + Sync + 'static {
    move |organisation| access_infrastructure::bound(database.clone(), organisation)
}

/// Returns what makes an organisation's stores, the board's and access's, on the database that `bind` binds to that organisation, as the endpoints ask it for each request.
fn stores(
    bind: impl Fn(&OrganisationId) -> Bound + Clone + Send + Sync + 'static,
) -> impl Fn(&OrganisationId) -> board_api::Stores<PostgresStore, access_infrastructure::PostgresStore>
+ Clone
+ Send
+ Sync
+ 'static {
    move |organisation| {
        let bound = bind(organisation);
        board_api::Stores {
            board: PostgresStore::new(bound.clone()),
            access: access_infrastructure::PostgresStore::new(bound),
        }
    }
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

/// Reads why `listen`, the address that `flag` gives, could not be listened on: held already, `address_taken`, by another program, or by this one, whose line may give two addresses that are spelled apart and that the system takes for one; for any other reason, `usage`, with the system's words, since the address is what is wrong. The fix says how the address is written as the flag's own reader takes it.
fn unbound(error: &io::Error, flag: ListenFlag, listen: SocketAddr) -> Box<Refused> {
    let ListenFlag { name, written } = flag;
    let unbound = if error.kind() == ErrorKind::AddrInUse {
        Refused::new(
            Code::AddressTaken,
            &format!(
                "The address that `{name}` gives, `{listen}`, is held already: by another program, or by this one, where the two addresses that its line gives are one to the system."
            ),
            &format!(
                "Give `{name}` an address that nothing holds, written `{written}`, or stop the program that holds this one."
            ),
        )
    } else {
        Refused::usage(
            &format!("The address `{listen}` cannot be listened on: {error}."),
            &format!(
                "Give `{name}` an address of this machine, written `{written}`, with a port that its user may take."
            ),
        )
    };
    let key = name.trim_start_matches('-');
    unbound.told([(key, Value::from(listen.to_string()))])
}

#[cfg(test)]
mod tests;
