// SPDX-License-Identifier: Apache-2.0
//! What a turn host asks for the attempt that it runs, each answered whole: in a unit of the board's store that begins and ends here. Whoever hands a request on sees first that its token is of the attempt that it names.

use std::future::Future;

use access_application::Store as Access;
use board_application::{Inbox, begin, now};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::access::{OrganisationId, Signatures};
use wire::board::TurnCard;
use wire::flow::{Acknowledged, EndCall, HandedOrder, ReportAnswer, ReportCall};

use super::card::{Untold, card};
use super::check::{Hold, check};
use super::end::end;
use super::report::report;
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

    /// Returns the card of the attempt that `bearer` is of, while the attempt is live, as board's `turn_card` says it to the attempt's turn: the card, whoever it names, and the number of its last line; or why the turn is not told it. It writes nothing, and whoever tells it to the turn writes it as [`Unhidden`](super::Unhidden).
    ///
    /// # Errors
    ///
    /// As each fails.
    fn card(
        &self,
        bearer: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<TurnCard, Untold>, Failure>> + Send;

    /// Returns the work order of the attempt that `bearer` is of, the one that its claim handed, while the attempt is live; or why it is not. It writes nothing, so it may be asked as often as its answer is lost.
    ///
    /// # Errors
    ///
    /// As each fails.
    fn order(
        &self,
        bearer: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<HandedOrder, NotLive>, Failure>> + Send;

    /// Takes `call`, how the turn goes of the attempt that `bearer` is of, and answers whether the attempt goes on: it is to stop once it is not live, whatever the reason.
    ///
    /// While the store keeps the attempt as one that a pool claimed, it keeps the report on it, of an attempt that is to stop too: what the turn does now, where the call says it, what the attempt has spent, which is never less than what an earlier report said, and that its claim was heard of; and, of its first report, that the attempt was heard to run, in the organisation's inbox and in the same unit. The answer holds a token anew where the attempt goes on and less than half of what a token lasts is left of `bearer`'s: an attempt that is to stop is given none, and says its end by the last that it holds. Of an attempt that the store keeps no more it keeps nothing.
    ///
    /// # Errors
    ///
    /// As each fails, and [`Failure::NoToken`] where the token anew could not be signed: the report was kept by then. So the same call may be made again.
    fn report(
        &self,
        bearer: &AttemptBearer,
        call: ReportCall,
    ) -> impl Future<Output = Result<ReportAnswer, Failure>> + Send;

    /// Takes `call`, how the attempt that `bearer` is of ended, whether the attempt is live or not, and answers that it was taken.
    ///
    /// While the store keeps the attempt as one that a pool claimed, it keeps the end in the organisation's inbox, for the engine to take: once for each attempt, so that the first that is kept is the one that counts. It is kept as it is told, with what the attempt had spent and the line that its session read through: the engine holds each, as it takes it, against what the attempt reported and the last line that the program knows it was given. Of an attempt that the store keeps no more, as of one whose end the engine took already, it keeps nothing.
    ///
    /// # Errors
    ///
    /// As each fails.
    fn end(
        &self,
        bearer: &AttemptBearer,
        call: &EndCall,
    ) -> impl Future<Output = Result<Acknowledged, Failure>> + Send;
}

/// What the answers to one organisation's turn hosts run on: its stores, each bound to it, and the keys that sign its attempt tokens. The program fills it.
pub struct TurnParts<A, B, T, S> {
    /// The organisation, which a token that is given anew names, and whose card a turn reads.
    pub organisation: OrganisationId,
    /// Access's store, which keeps the actors of the people whom the policy lists, and by whose check a turn reads its card.
    pub access: A,
    /// The board's store, whose units the answers read and write in, with the organisation's inbox, and whose time ends a token.
    pub board: B,
    /// The flow's store of the attempts that turn hosts run, which reads and writes in the board's units.
    pub hosts: T,
    /// The program's keys, which sign each attempt token that the answer to a report gives anew.
    pub signatures: S,
}

impl<A, B, T, S> TurnCalls for TurnParts<A, B, T, S>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
    T: TurnHosts<Unit = B::Unit>,
    S: Signatures,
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

    async fn card(&self, bearer: &AttemptBearer) -> Result<Result<TurnCard, Untold>, Failure> {
        card(self, bearer).await
    }

    async fn order(&self, bearer: &AttemptBearer) -> Result<Result<HandedOrder, NotLive>, Failure> {
        let unit = begin(&self.board).await.map_err(Failure::Board)?;
        let (unit, _, live) = check(&self.hosts, unit, bearer, Hold::Shared).await?;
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

    async fn report(
        &self,
        bearer: &AttemptBearer,
        call: ReportCall,
    ) -> Result<ReportAnswer, Failure> {
        report(self, bearer, call).await
    }

    async fn end(&self, bearer: &AttemptBearer, call: &EndCall) -> Result<Acknowledged, Failure> {
        end(self, bearer, call).await
    }
}
