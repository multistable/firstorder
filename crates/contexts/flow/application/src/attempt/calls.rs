// SPDX-License-Identifier: Apache-2.0
//! What a turn host asks for the attempt that it runs, each answered whole, by a unit of the board's store that begins and ends here: a report's and an end's asks whether the attempt is live and keeps what is told; that of the read of a card begins once the board read the card, and asks only that; and so does that of a command, which ends before the board reads anything for it. Whoever hands a request on sees first that its token is of the attempt that it names.

use std::future::Future;

use access_application::Store as Access;
use board_application::{Inbox, begin, now};
use flow_ports::{Pools, TurnHosts};
use wire::access::{OrganisationId, Signatures};
use wire::board::{ActorId, Committed, TurnCard};
use wire::flow::{Acknowledged, EndCall, ReportAnswer, ReportCall};

use super::acting::{Acting, act};
use super::card::{Untold, card};
use super::end::end;
use super::report::report;
use crate::failure::Failure;
use crate::pool::{AttemptBearer, NoAttempt, SignedAttempt};

/// What the turn hosts of one organisation ask, as one value that holds what it runs on: an endpoint calls it, and knows no store.
///
/// Each fails with [`Failure::Board`] where the board's store does, and with [`Failure::Flow`] where the flow's does.
pub trait TurnCalls: Send + Sync {
    /// Returns whom `signed`, what an attempt token of the organisation says, is of, where the token lasts at the store's time; or why it does not. It locks nothing and writes nothing, and never asks whether the attempt is live: each act for the attempt asks that itself.
    ///
    /// # Errors
    ///
    /// [`Failure::Board`], as each fails.
    fn lasting(
        &self,
        signed: SignedAttempt,
    ) -> impl Future<Output = Result<Result<AttemptBearer, NoAttempt>, Failure>> + Send;

    /// Returns the card of the attempt that `bearer` is of, while the attempt is live, as board's `turn_card` says it to the attempt's turn: the card, whoever it names, and the number of its last line; or why the turn is not told it. It is read as the actor of the agents of the turn's kind (of session), so that private words that a turn of another kind wrote are left out. The card is read first, and whether the attempt is live is asked after it: so what is returned was read while the attempt was live, and an attempt that is not is told that, whatever the read gave. It writes nothing on the card, and whoever tells it to the turn writes it as [`Unhidden`](super::Unhidden).
    ///
    /// # Errors
    ///
    /// As each fails, and [`Failure::NoActor`] where the program could draw no id for the agents' actor.
    fn card(
        &self,
        bearer: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<TurnCard, Untold>, Failure>> + Send;

    /// Sends `acting` for the turn of the attempt that `bearer` is of, while the attempt is live, by the board's one way in, [`commit`](board_application::commit), whose check (of a permission) and whose laws judge it as they judge a person's; and answers what it committed, or why nothing was. The turn sends it as the actor of the agents of its kind (of session), to its own card and to no other, but for a create, which makes one.
    ///
    /// Whether the attempt is live is asked in a unit that ends before the board reads anything for the command, a receipt among it. A stop that is kept from that answer until the command's own unit is kept, through what the board reads first, that unit's waits for its locks, the card's among them, and one second run of it, finds the command on its way, and the command is written where the board takes it. A person's take is missed by none: the command's own unit reads the turn's card. And a command that is sent again once its attempt was stopped is told that, though the first time was kept.
    ///
    /// # Errors
    ///
    /// As each fails, and [`Failure::NoActor`] as [`TurnCalls::card`]: nothing was sent to the board by then. A store that fails as the board commits is a refusal of the board's, and the command may be kept: the same command under the same key is answered by what was.
    fn act(
        &self,
        bearer: &AttemptBearer,
        acting: &Acting,
    ) -> impl Future<Output = Result<Result<Committed, Untold>, Failure>> + Send;

    /// Takes `call`, how the turn goes of the attempt that `bearer` is of, and answers whether the attempt goes on: it is to stop once it is not live, whatever the reason, and while its organisation is paused.
    ///
    /// Whether the organisation is paused is read in the unit that keeps the report, which shares the organisation's row until it ends. A pause that was being kept is so waited for and read, and one that comes later waits for this report: no report is answered to go on by a read older than a pause that was kept. A live attempt whose report a pause answers to stop is kept as stopped since then, in the same unit, so that it is told to stop from then on, the organisation resumed or not, and whether an engine runs or not.
    ///
    /// While the store keeps the attempt as one that a pool claimed, it keeps the report on it, of an attempt that is to stop too: what the turn does now, where the call says it in words that hold no credential, what the attempt has spent, which is never less than what an earlier report said, and that its claim was heard of; and, of its first report, that the attempt was heard to run, in the organisation's inbox and in the same unit. The answer holds a token anew where the attempt goes on and less than half of what a token lasts is left of `bearer`'s: an attempt that is to stop is given none, and says its end by the last that it holds. Of an attempt that the store keeps no more it keeps nothing.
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
pub struct TurnParts<A, B, P, T, S> {
    /// The organisation, which a token that is given anew names, and whose card a turn reads and acts on.
    pub organisation: OrganisationId,
    /// Access's store, which keeps the actors of the people whom the policy lists, and those of the agents, and by whose check a turn reads its card and sends a command.
    pub access: A,
    /// An id drawn at random, by which access keeps the actor of a kind of agents where it keeps none yet; none where the program could draw none.
    pub agent: Option<ActorId>,
    /// The board's store, whose units the answers read and write in, with the organisation's inbox, and whose time ends a token.
    pub board: B,
    /// The flow's store of the organisation's pools and of its pause, which a report reads in the board's units.
    pub pools: P,
    /// The flow's store of the attempts that turn hosts run, which reads and writes in the board's units.
    pub hosts: T,
    /// The program's keys, which sign each attempt token that the answer to a report gives anew.
    pub signatures: S,
}

impl<A, B, P, T, S> TurnCalls for TurnParts<A, B, P, T, S>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
    P: Pools<Unit = B::Unit>,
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

    async fn act(
        &self,
        bearer: &AttemptBearer,
        acting: &Acting,
    ) -> Result<Result<Committed, Untold>, Failure> {
        act(self, bearer, acting).await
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
