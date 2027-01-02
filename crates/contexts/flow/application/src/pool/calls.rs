// SPDX-License-Identifier: Apache-2.0
//! The four calls of a pool, each answered whole: in units of the board's store that begin and end here, with what each says of an attempt kept in the organisation's inbox in the unit that learned it, so that the answer and the arrival are kept or lost together. Whoever hands a call on sees first that the runner (of a pool) that makes it is the pool's own, by the pool that its request's token is of, or by what a token of the pool's issuer proves.

use std::future::Future;

use access_application::{NoBearer, Token, WorkloadIssuers};
use board_application::{Arrival, Inbox, begin, finish, keep_arrivals};
use flow_domain::{GoneAttempt, Runner};
use flow_ports::Pools;
use wire::Open;
use wire::access::{OrganisationId, Signatures};
use wire::flow::{
    Acknowledged, AttemptArrival, AttemptRef, ClaimAnswer, ClaimCall, ClaimedArrival, Claims,
    GoneArrival, HandedClaim, NotActive, RegisterCall, RetireCall, ReturnAnswer, ReturnArrival,
    ReturnCall, RunnerId,
};
use wire::object::Id;

use super::attempt_token::attempt_token;
use super::bearer::pool_of;
use super::proven::{Proving, proven};
use super::{Registering, Retiring, register, retire};
use crate::claim::{Claiming, Handed, Judged, Returning, claim, return_attempt};
use crate::failure::Failure;

/// The longest that a `claim` waits for an offer (of an attempt), in whole seconds, however long it asks to.
pub const LONGEST_WAIT_SECONDS: u32 = 30;

/// The four calls of one organisation's pools, and whose token a request for one shows, or what it proves, as one value that holds what they run on: an endpoint calls it, and knows no store. Each call names its pool by its id, and is answered none where the organisation has no pool of that id.
///
/// Each call fails with [`Failure::Board`] where the board's store or its inbox does, and with [`Failure::Flow`] where the flow's does. Nothing is kept then of the judging that failed, but where the store was lost as a unit was finished, which leaves it unknown; and what an earlier judging of the same call kept, of a `claim` that waited, stands, which harms nothing, since the inbox keeps one arrival of each kind for an attempt. So the same call may be made again.
pub trait PoolCalls: Send + Sync {
    /// Returns the pool whose live token `token` is, or why it signs no pool in. It opens no unit, writes nothing, and never asks whether the organisation has the pool still: the call finds that.
    ///
    /// # Errors
    ///
    /// [`Failure::Access`] where access's store fails.
    fn pool_of(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<Result<Id, NoBearer>, Failure>> + Send;

    /// Returns what `shown`, a text of the form of a token that an issuer signs, proves of a call of the pool `id`: whether it is that pool's own, where the pool is kept with an issuer and a subject. It reads the pool in a unit of its own, which has ended before the pool's issuer is asked, and writes nothing but the one log line of a call that is not proven, the event `flow.pool_proof`, whose `code` says the case and nobody who calls is told.
    ///
    /// # Errors
    ///
    /// [`Failure::Flow`] where the flow's store fails, or keeps an issuer or a subject that does not read.
    fn proven(&self, id: &Id, shown: &str)
    -> impl Future<Output = Result<Proving, Failure>> + Send;

    /// Takes `call`, a `register` of the pool `id`, as [`register`](crate::register) does.
    ///
    /// # Errors
    ///
    /// As every call fails.
    fn register(
        &self,
        id: &Id,
        call: RegisterCall,
    ) -> impl Future<Output = Result<Option<Acknowledged>, Failure>> + Send;

    /// Answers `call`, a `claim` of the pool `id`, as [`claim`](crate::claim) judges it, and keeps with each claim that the pool took, and with each attempt that the call shows to be gone, the arrival that says so.
    ///
    /// A call that is handed nothing, and told to remove nothing, waits as long as it asks to, [`LONGEST_WAIT_SECONDS`] at most: at each second it asks outside any unit whether the pool could claim, and is judged again where it could. Before each such judging it reads `shown`, the pool's token that the call's request showed, once more, as [`PoolCalls::pool_of`] does, and answers why it signs no pool in where it does not any longer: so a pool whose token was ended as its call waited claims nothing by that call. None is shown by a call that an issuer's token opened, of which the store keeps nothing to read. It waits no longer once the program means to stop, and is answered nothing then, so that its runner (of a pool) makes it again of the program that comes after. A call that names nothing does not wait, since nothing is ever handed to it. No unit is open while a call waits, and where the wait is dropped, as where the caller has gone, nothing more is judged of the call: the attempts that it names may be those of its pool no longer.
    ///
    /// # Errors
    ///
    /// As every call fails, [`Failure::Access`] where access's store did as the token was read once more, and [`Failure::NoToken`] where an attempt token could not be signed. The judging was kept by then, since each token is signed once the unit is, so that nothing outside the store is asked while a unit is open. What the pool claimed by it stays the pool's, and no call has listed it, so its next call that says what the pool holds is handed each of those attempts again, under a new token.
    fn claim(
        &self,
        id: &Id,
        shown: Option<&Token>,
        call: &ClaimCall,
    ) -> impl Future<Output = Result<Result<Option<ClaimAnswer>, NoBearer>, Failure>> + Send;

    /// Takes `call`, a `return` of the pool `id`, as [`return_attempt`](crate::return_attempt) does, and keeps with it the arrival that says that the attempt is gone. A return of an attempt that the pool has not claimed is taken too, since its runner (of a pool) removes the attempt only once it was: nothing is kept of it, and one log line at `info` says so, the event `flow.return` with the outcome `not_claimed`, the organisation, the pool and the attempt. A return that says why its attempt never started is such a line too, with that `code`, and the outcome `returned` where the attempt is gone by it: what the runner says is kept nowhere else, and decides nothing.
    ///
    /// # Errors
    ///
    /// As every call fails.
    fn take_return(
        &self,
        id: &Id,
        call: &ReturnCall,
    ) -> impl Future<Output = Result<Option<ReturnAnswer>, Failure>> + Send;

    /// Takes `call`, a `retire` of the pool `id`, as [`retire`](crate::retire) does. That of a runner (of a pool) that is not the pool's active one is taken too, and changes nothing.
    ///
    /// # Errors
    ///
    /// As every call fails.
    fn retire(
        &self,
        id: &Id,
        call: &RetireCall,
    ) -> impl Future<Output = Result<Option<Acknowledged>, Failure>> + Send;
}

/// Why a second of a `claim`'s wait ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    /// It passed: the call looks again whether its pool could claim.
    Second,
    /// The program means to stop: the call waits no longer, and is answered as it was judged last.
    Stopping,
}

/// What the answer to a `claim` takes of the program that gives it, time that passes and whether the program means to stop; and what the making of a pool does, bytes at random.
pub trait Means: Send + Sync {
    /// Ends once a second has passed, or at once where the program means to stop, whichever comes first, and says which it was: a stop, where both came.
    fn second(&self) -> impl Future<Output = Waited> + Send;

    /// Returns 32 bytes drawn at random, which a pool's token is written from. None where the program could draw none.
    fn drawn(&self) -> Option<[u8; 32]>;
}

/// What the calls of one organisation's pools, and the making of one, run on: its stores, each bound to it, what each of them takes of the program, the keys that sign its attempt tokens, and the issuers that may vouch for a pool's runner (of a pool). The program fills it.
pub struct PoolParts<A, B, P, M, S, I> {
    /// The organisation, which a log line names.
    pub organisation: OrganisationId,
    /// Access's store, which says whose a token is and what its bearer is granted, and keeps a pool's token by its hash.
    pub access: A,
    /// The board's store, whose units the calls write in, with the organisation's inbox.
    pub board: B,
    /// The flow's store of the organisation's pools, which writes in the board's units.
    pub pools: P,
    /// What a `claim`, and the making of a pool, take of the program.
    pub means: M,
    /// The program's keys, which sign each attempt token that a `claim` hands.
    pub signatures: S,
    /// The issuers of workloads that the cell names, one of which vouches for the runner (of a pool) of a pool that is kept with it.
    pub issuers: I,
}

impl<A, B, P, M, S, I> PoolCalls for PoolParts<A, B, P, M, S, I>
where
    A: access_application::Store,
    B: Inbox,
    P: Pools<Unit = B::Unit>,
    M: Means,
    S: Signatures,
    I: WorkloadIssuers,
{
    async fn pool_of(&self, token: &Token) -> Result<Result<Id, NoBearer>, Failure> {
        pool_of(&self.access, token).await
    }

    async fn proven(&self, id: &Id, shown: &str) -> Result<Proving, Failure> {
        proven(&self.pools, &self.issuers, &self.organisation, id, shown).await
    }

    async fn register(&self, id: &Id, call: RegisterCall) -> Result<Option<Acknowledged>, Failure> {
        let runner = Runner {
            id: call.runner,
            version: call.version,
            build: call.build,
        };
        let unit = begin(&self.board).await.map_err(Failure::Board)?;
        match register(&self.board, &self.pools, unit, id, &runner).await? {
            Registering::Active(unit) => {
                self.keep(unit, &[]).await?;
                Ok(Some(Acknowledged::default()))
            }
            Registering::NoSuchPool => Ok(None),
        }
    }

    async fn claim(
        &self,
        id: &Id,
        shown: Option<&Token>,
        call: &ClaimCall,
    ) -> Result<Result<Option<ClaimAnswer>, NoBearer>, Failure> {
        let mut answer = self.judged_once(id, call).await?;
        if call.attempts.is_none() {
            return Ok(Ok(answer));
        }
        for _ in 0..call.wait_s.get().get().min(LONGEST_WAIT_SECONDS) {
            if !says_nothing(answer.as_ref()) {
                break;
            }
            match self.means.second().await {
                Waited::Second => {}
                Waited::Stopping => break,
            }
            if self.pools.could_claim(id).await.map_err(Failure::Flow)? {
                if let Some(token) = shown
                    && let Err(why) = pool_of(&self.access, token).await?
                {
                    return Ok(Err(why));
                }
                answer = self.judged_once(id, call).await?;
            }
        }
        Ok(Ok(answer))
    }

    async fn take_return(
        &self,
        id: &Id,
        call: &ReturnCall,
    ) -> Result<Option<ReturnAnswer>, Failure> {
        let attempt = AttemptRef {
            card: call.card,
            turn: call.turn,
            attempt: call.attempt,
        };
        let (board, pools) = (&self.board, &self.pools);
        let unit = begin(board).await.map_err(Failure::Board)?;
        match return_attempt(board, pools, unit, id, &call.runner, attempt, call.how).await? {
            Returning::Gone(unit, gone) => {
                self.keep(unit, returned(gone).as_slice()).await?;
                if call.why.is_some() {
                    self.tell_return(id, call, "returned");
                }
            }
            Returning::NotClaimed => self.tell_return(id, call, "not_claimed"),
            Returning::NotActive => {
                return Ok(Some(ReturnAnswer::NotActive(NotActive::default())));
            }
            Returning::NoSuchPool => return Ok(None),
        }
        Ok(Some(ReturnAnswer::Acknowledged(Acknowledged::default())))
    }

    async fn retire(&self, id: &Id, call: &RetireCall) -> Result<Option<Acknowledged>, Failure> {
        let unit = begin(&self.board).await.map_err(Failure::Board)?;
        match retire(&self.pools, unit, id, &call.runner).await? {
            Retiring::Retired(unit) => self.keep(unit, &[]).await?,
            Retiring::NotActive => {}
            Retiring::NoSuchPool => return Ok(None),
        }
        Ok(Some(Acknowledged::default()))
    }
}

impl<A, B, P, M, S, I> PoolParts<A, B, P, M, S, I>
where
    A: Send + Sync,
    B: Inbox,
    P: Pools<Unit = B::Unit>,
    M: Means,
    S: Signatures,
    I: Send + Sync,
{
    /// Judges `call` once, in a unit of its own, keeps it with its arrivals, and returns its answer, each attempt token of which is signed once the unit is kept.
    async fn judged_once(&self, id: &Id, call: &ClaimCall) -> Result<Option<ClaimAnswer>, Failure> {
        let runner = Runner {
            id: call.runner.clone(),
            version: call.version.clone(),
            build: call.build.clone(),
        };
        let (board, pools) = (&self.board, &self.pools);
        let unit = begin(board).await.map_err(Failure::Board)?;
        let judging = claim(board, pools, unit, id, &runner, call.attempts.as_deref()).await?;
        let (unit, judged) = match judging {
            Claiming::Judged(unit, judged) => (unit, judged),
            Claiming::NotActive => {
                return Ok(Some(ClaimAnswer::NotActive(NotActive::default())));
            }
            Claiming::NoSuchPool => return Ok(None),
        };
        self.keep(unit, &arrivals(id, &runner.id, &judged)).await?;
        let mut claims = Vec::new();
        for handed in judged.claimed.into_iter().chain(judged.again) {
            claims.push(self.handing(handed).await?);
        }
        Ok(Some(ClaimAnswer::Claims(Claims {
            claims,
            stopped: judged.stopped,
            lapsed: judged.lapsed,
        })))
    }

    /// Returns `handed` as its pool is told it, with when it was handed out and with an attempt token that is signed anew, each time that a claim is handed out.
    async fn handing(&self, handed: Handed) -> Result<HandedClaim, Failure> {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = handed.attempt;
        Ok(HandedClaim {
            card,
            turn,
            attempt,
            attempt_token: attempt_token(&self.organisation, &handed, &self.signatures).await?,
            work_order: handed.order.order,
            signed_order: handed.order.signed,
            claimed: Some(handed.at),
        })
    }

    /// Writes the log line of the `return` that `call` is of the pool `id`, which came to `outcome`: with why its attempt never started, where it says so, as the code that this program knows for it, or `unknown`, since any other is a text of the caller's own.
    fn tell_return(&self, id: &Id, call: &ReturnCall, outcome: &str) {
        let code = call.why.as_ref().map(|why| match why {
            Open::Known(_) => why.to_string(),
            Open::Unknown(_) => "unknown".to_owned(),
        });
        tracing::info!(
            event = "flow.return",
            outcome,
            org = %self.organisation,
            pool = %id,
            card = %call.card,
            turn = %call.turn,
            attempt = %call.attempt,
            code
        );
    }

    /// Keeps `arrivals` in the organisation's inbox, in `unit`, and finishes it.
    async fn keep(&self, unit: B::Unit, arrivals: &[Arrival]) -> Result<(), Failure> {
        let unit = keep_arrivals(&self.board, unit, arrivals)
            .await
            .map_err(Failure::Board)?;
        finish(&self.board, unit).await.map_err(Failure::Board)
    }
}

/// Returns whether `answer` hands its pool nothing and asks it to remove nothing, so that its call may wait for more.
fn says_nothing(answer: Option<&ClaimAnswer>) -> bool {
    match answer {
        Some(ClaimAnswer::Claims(Claims {
            claims,
            stopped,
            lapsed,
        })) => claims.is_empty() && stopped.is_empty() && lapsed.is_empty(),
        Some(ClaimAnswer::NotActive(_)) | None => false,
    }
}

/// Returns what `judged`, the judgement of a call of the pool `id` by `runner`, tells the organisation's inbox: each attempt that the pool claimed by it, and each that it shows to be gone. A claim that is handed out again was told when it was taken.
fn arrivals(id: &Id, runner: &RunnerId, judged: &Judged) -> Vec<Arrival> {
    let claimed = judged.claimed.iter().map(|handed| {
        let AttemptRef {
            card,
            turn,
            attempt,
        } = handed.attempt;
        let told = AttemptArrival::Claimed(ClaimedArrival {
            card,
            turn,
            attempt,
            pool: id.clone(),
            runner: runner.clone(),
        });
        Arrival::of_attempt(told, None)
    });
    claimed
        .chain(judged.gone.iter().copied().map(gone))
        .collect()
}

/// Returns the arrival that says that an attempt is gone, as a `claim` shows it.
fn gone(gone: GoneAttempt) -> Arrival {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = gone.attempt;
    let told = AttemptArrival::Gone(GoneArrival {
        card,
        turn,
        attempt,
        how: gone.how.map(Open::Known),
    });
    Arrival::of_attempt(told, None)
}

/// Returns the arrival that says that an attempt is gone, as its `return` says, with what took it. It is never none: the domain gives a loss for each claimed attempt that is returned, one that is stopping among them.
fn returned(back: GoneAttempt) -> Option<Arrival> {
    let how = back.how.map(Open::Known)?;
    let AttemptRef {
        card,
        turn,
        attempt,
    } = back.attempt;
    let told = AttemptArrival::Return(ReturnArrival {
        card,
        turn,
        attempt,
        how,
    });
    Some(Arrival::of_attempt(told, None))
}
