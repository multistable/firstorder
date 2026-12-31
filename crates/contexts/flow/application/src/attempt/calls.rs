// SPDX-License-Identifier: Apache-2.0
//! What a turn host asks for the attempt that it runs, each answered whole: in a unit of the board's store that begins and ends here. Whoever hands a request on sees first that its token is of the attempt that it names.

use std::future::Future;

use board_application::{Store, begin, now};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::flow::HandedOrder;

use super::check::check;
use crate::failure::Failure;
use crate::pool::{AttemptBearer, NoAttempt, SignedAttempt};

/// What the turn hosts of one organisation ask, as one value that holds what it runs on: an endpoint calls it, and knows no store.
///
/// Each fails with [`Failure::Board`] where the board's store does, and with [`Failure::Flow`] where the flow's does.
pub trait TurnCalls: Send + Sync {
    /// Returns whom `signed`, what an attempt token of the organisation says, is of, where the token lasts at the store's time; or why it does not. It locks nothing and writes nothing, and never asks whether the attempt is live: each act for the attempt finds that, in its own unit.
    ///
    /// # Errors
    ///
    /// [`Failure::Board`], as each fails.
    fn lasting(
        &self,
        signed: SignedAttempt,
    ) -> impl Future<Output = Result<Result<AttemptBearer, NoAttempt>, Failure>> + Send;

    /// Returns the work order of the attempt that `bearer` is of, the one that its claim handed, while the attempt is live; or why it is not. It writes nothing, so it may be asked as often as its answer is lost.
    ///
    /// # Errors
    ///
    /// As each fails.
    fn order(
        &self,
        bearer: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<HandedOrder, NotLive>, Failure>> + Send;
}

/// What the answers to one organisation's turn hosts run on: its stores, each bound to it. The program fills it.
pub struct TurnParts<B, T> {
    /// The board's store, whose units the answers read in, and whose time ends a token.
    pub board: B,
    /// The flow's store of the attempts that turn hosts run, which reads in the board's units.
    pub hosts: T,
}

impl<B, T> TurnCalls for TurnParts<B, T>
where
    B: Store,
    T: TurnHosts<Unit = B::Unit>,
{
    async fn lasting(
        &self,
        signed: SignedAttempt,
    ) -> Result<Result<AttemptBearer, NoAttempt>, Failure> {
        // A unit of its own, since the unit that acts takes the attempt's lock before it reads
        // its time, and a token that ended is refused before anything is locked.
        let unit = begin(&self.board).await.map_err(Failure::Board)?;
        let (unit, at) = now(&self.board, unit).await.map_err(Failure::Board)?;
        drop(unit);
        Ok(signed.lasting(at))
    }

    async fn order(&self, bearer: &AttemptBearer) -> Result<Result<HandedOrder, NotLive>, Failure> {
        let unit = begin(&self.board).await.map_err(Failure::Board)?;
        let (unit, live) = check(&self.hosts, unit, bearer).await?;
        if let Err(why) = live {
            return Ok(Err(why));
        }
        let (unit, order) = self
            .hosts
            .work_order(unit, bearer.attempt)
            .await
            .map_err(Failure::Flow)?;
        drop(unit);
        Ok(Ok(order))
    }
}
