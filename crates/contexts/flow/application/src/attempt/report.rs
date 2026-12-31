// SPDX-License-Identifier: Apache-2.0
//! A report of a turn host, taken: what it says of its attempt kept on the attempt's row, that the attempt was heard to run told to the inbox once, and the answer that says whether the attempt goes on, with a token anew before the one that it shows runs out.

use board_application::{Arrival, Inbox, begin, finish, keep_arrivals, now};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::access::Signatures;
use wire::flow::{
    AttemptArrival, AttemptRef, ReportAnswer, ReportCall, Spend, StartedArrival, UsdMicros,
};

use super::calls::TurnParts;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::{AttemptBearer, renewed};

/// Takes `call`, a report of the attempt that `bearer` is of, as [`TurnCalls::report`](super::TurnCalls::report) says.
///
/// # Errors
///
/// As it fails.
pub(super) async fn report<B, T, S>(
    parts: &TurnParts<B, T, S>,
    bearer: &AttemptBearer,
    call: ReportCall,
) -> Result<ReportAnswer, Failure>
where
    B: Inbox,
    T: TurnHosts<Unit = B::Unit>,
    S: Signatures,
{
    let (board, hosts, attempt) = (&parts.board, &parts.hosts, bearer.attempt);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, kept, live) = check(hosts, unit, bearer, Hold::Alone).await?;
    let Some(kept) = kept.filter(|_| live != Err(NotLive::Gone)) else {
        // There is no row to keep the report on, and the unit is dropped with nothing written.
        return Ok(ReportAnswer {
            stop: true,
            attempt_token: None,
        });
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let report = ReportCall {
        doing: call.doing,
        spend: grown(kept.spent.as_ref(), &call.spend),
    };
    let kept_on = hosts.keep_report(unit, attempt, &report, at).await;
    let unit = kept_on.map_err(Failure::Flow)?;
    let first = kept.spent.is_none().then(|| started(attempt));
    let unit = keep_arrivals(board, unit, first.as_slice()).await;
    let unit = unit.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    // Signed once the unit is kept, so that nothing outside the store is asked while a unit is open.
    let attempt_token = renewed(&parts.organisation, bearer, at, &parts.signatures).await?;
    Ok(ReportAnswer {
        stop: live.is_err(),
        attempt_token,
    })
}

/// Returns what an attempt has spent, where its last report said `before` and a call now says `told`: the greater of the two, since what was spent is never less later, so that of two calls that cross on their way, neither takes back what the other said.
pub(super) fn grown(before: Option<&Spend>, told: &Spend) -> Spend {
    let before = before.map_or(UsdMicros::default(), |spend| spend.usd_micros);
    Spend {
        usd_micros: told.usd_micros.max(before),
    }
}

/// Returns the arrival that says that `attempt` was heard to run.
fn started(attempt: AttemptRef) -> Arrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    let told = AttemptArrival::Started(StartedArrival {
        card,
        turn,
        attempt,
    });
    Arrival::of_attempt(told, None)
}
