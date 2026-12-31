// SPDX-License-Identifier: Apache-2.0
//! The front's metrics: `/metrics` alone, answered on a socket of its own, apart from the API, at the address that `--metrics` gives. It says how the engine stands, which nothing can ask of the engine itself: when its lease runs out, how many of its beats failed, one after another, and since when the card and the effect (an act owed outside) that have been due longest are due, read from the fleet's row at each request. It asks no token and names no organisation, no card and no person; who reaches the address is for whoever gives it, as the cell's chart does by the front's network policy.

use std::future::{Future, IntoFuture};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use cli::Refused;
use flow_infrastructure::{Fleet, PostgresFleet};
use serde_json::Value;
use tokio::net::TcpListener;
use wire::Code;

/// The path at which the metrics are answered, which the chart's page names.
const METRICS: &str = "/metrics";

/// The longest that the read of one scrape takes: its waits for a connection, for a lock and for the database's answer, all together. What scrapes is a machine with a limit of its own, 10 seconds where nobody set another, and an answer that comes after that is none: so this limit is what lets the 503 arrive, and it ends the first two waits sooner than their own limits do.
pub(super) const LIMIT: Duration = Duration::from_secs(5);

/// The media type of the metrics: the text form of version 0.0.4, which what scrapes them reads.
const TEXT: &str = "text/plain; version=0.0.4";

/// The name of the gauge of when the engine's lease runs out. It is read outside this repository, by the rules of each cell's alerts, so a change of it breaks them.
const LEASE_END: &str = "firstorder_engine_lease_end_timestamp_seconds";

/// The name of the gauge of how many of the engine's beats failed, one after another, read outside this repository as [`LEASE_END`] is.
const FAILED_BEATS: &str = "firstorder_engine_failed_beats";

/// The name of the gauge of since when the card that has been due longest is due, read outside this repository as [`LEASE_END`] is.
const OLDEST_DUE_CARD: &str = "firstorder_engine_oldest_due_card_timestamp_seconds";

/// The name of the gauge of since when the effect (an act owed outside) that has been due longest is due, read outside this repository as [`LEASE_END`] is.
const OLDEST_DUE_EFFECT: &str = "firstorder_engine_oldest_due_effect_timestamp_seconds";

/// Serves `metrics`, the [`router`] of the metrics' address, at `socket`, where the line gave an address for them, until `front`, the server of the API, ends, and returns what that ended with: so they end with the front, and no stop waits for them.
///
/// # Errors
///
/// What `front` refuses; and `bug` where the metrics' server ended first, which axum's never does of itself.
pub(super) async fn beside(
    socket: Option<TcpListener>,
    metrics: Router,
    front: impl Future<Output = Result<(), Box<Refused>>>,
) -> Result<(), Box<Refused>> {
    let Some(socket) = socket else {
        return front.await;
    };
    tokio::select! {
        // The front's end is read first, so that one that is ready with the other's is the same answer at every run.
        biased;
        ended = front => ended,
        _ = axum::serve(socket, metrics).into_future() => {
            Err(Refused::bug("The server of the metrics ended before the front did."))
        }
    }
}

/// Returns the router of the metrics' address: [`METRICS`] alone, by `GET`; any other path there is 404, with no body. Each request reads `fleet` for `limit` at most, which is [`LIMIT`] where the program serves.
pub(super) fn router(fleet: PostgresFleet, limit: Duration) -> Router {
    Router::new()
        .route(METRICS, get(metrics))
        .with_state((Arc::new(fleet), limit))
}

/// Answers the metrics as the fleet's row holds them now; or 503, with no number, where it cannot be read within the limit, whatever the read waits for, so that the scrape itself fails: the last known number would hide what an alert is for.
async fn metrics(State((fleet, limit)): State<(Arc<PostgresFleet>, Duration)>) -> Response {
    match tokio::time::timeout(limit, fleet.read()).await {
        Ok(Ok(fleet)) => ([(header::CONTENT_TYPE, TEXT)], text(fleet)).into_response(),
        Ok(Err(_)) | Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// Returns the text of the metrics where the fleet's row stands as `fleet`: the gauge [`LEASE_END`], which is 0 where no engine ever had the lease, then the gauges [`FAILED_BEATS`], [`OLDEST_DUE_CARD`] and [`OLDEST_DUE_EFFECT`], each with its lines of help and of type, which stand too where one of the last two has no number.
fn text(fleet: Fleet) -> String {
    let Fleet {
        runs_out,
        failed_beats,
        oldest_due_card,
        oldest_due_effect,
    } = fleet;
    let runs_out = runs_out.unwrap_or(0);
    let card = since(OLDEST_DUE_CARD, oldest_due_card);
    let effect = since(OLDEST_DUE_EFFECT, oldest_due_effect);
    format!(
        "# HELP {LEASE_END} The time at which the engine's lease runs out, in seconds since the start of 1970 in UTC. It is by the database's clock. It is 0 where no engine ever had the lease.\n# TYPE {LEASE_END} gauge\n{LEASE_END} {runs_out}\n# HELP {FAILED_BEATS} How many of the engine's beats failed, one after another, as it stood at the last renewal of its lease. A whole beat takes it to 0 at the next renewal, and a claim of the lease begins it at 0.\n# TYPE {FAILED_BEATS} gauge\n{FAILED_BEATS} {failed_beats}\n# HELP {OLDEST_DUE_CARD} The time since when the card that has been due longest is due, of every organisation's, in seconds since the start of 1970 in UTC, as the last renewal of the engine's lease found it. It is by the database's clock. It has no number where no card was due.\n# TYPE {OLDEST_DUE_CARD} gauge\n{card}# HELP {OLDEST_DUE_EFFECT} The time since when the effect, an act owed outside the program, that has been due longest is due, of every organisation's, in seconds since the start of 1970 in UTC, as the last renewal of the engine's lease found it. It is by the database's clock. It has no number where no effect was due.\n# TYPE {OLDEST_DUE_EFFECT} gauge\n{effect}"
    )
}

/// Returns the line of the gauge `name` at `time`, or no line where there is no such time: a number in its place would be read as a time, and 0 as work that has waited since 1970.
fn since(name: &str, time: Option<i64>) -> String {
    time.map_or_else(String::new, |time| format!("{name} {time}\n"))
}

/// Reads why `metrics`, the address that `--metrics` gives, could not be listened on, and names that flag: held already, `address_taken`, by another program, or by this one, which listens at the address of `--listen` before, where the two are spelled apart and the system takes them for one; for any other reason, `usage`, with the system's words, since the address is what is wrong.
pub(super) fn unbound(error: &io::Error, metrics: SocketAddr) -> Box<Refused> {
    let unbound = if error.kind() == ErrorKind::AddrInUse {
        Refused::new(
            Code::AddressTaken,
            &format!(
                "The address that `--metrics` gives, `{metrics}`, is held already, by another program or by this one's `--listen`."
            ),
            "Give `--metrics` an address that nothing holds, or stop the program that holds this one.",
        )
    } else {
        Refused::usage(
            &format!("The address `{metrics}` cannot be listened on: {error}."),
            "Give `--metrics` an address of this machine, and a port that its user may take.",
        )
    };
    unbound.told([("metrics", Value::from(metrics.to_string()))])
}
