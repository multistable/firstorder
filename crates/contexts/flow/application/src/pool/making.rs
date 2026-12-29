// SPDX-License-Identifier: Apache-2.0
//! A pool made by a caller, answered whole: whether they may make it, judged by access's check (of a permission); the pool and its token, both kept in one unit of the board's store or neither; and the pool as an object, with the token beside it, which is shown here and never again.

use std::future::Future;

use access_application::{
    Asker, Bearer, Missing, NoBearer, Refused, Resource, Store as Access, Target, Token, TokenType,
    bearer, permitted, token_at,
};
use board_application::{Busy, Judging, Store, caller, etag, finish};
use flow_domain::{Pool, Proof, Slots};
use flow_ports::Pools;
use wire::access::{Caller, Permission};
use wire::board::ActorId;
use wire::object::{Generation, Id, Object, PoolMade, PoolSlots, PoolSpec, PoolToken};
use wire::{Code, Refusal};

use super::{Making, Means, PoolParts, make_pool};
use crate::advance::judged;
use crate::failure::Failure;

/// What the making of a pool, asked by a caller, came to.
#[derive(Debug)]
pub enum MakingAsked {
    /// The pool is made and kept, with its token, which is shown nowhere else.
    Made(Box<PoolMade>),
    /// The organisation has a pool of that id already, which stays as it was, and its token with it.
    Kept,
    /// The caller may not make it, by the check's refusal: nothing was kept, and nothing is said of the pools that there are.
    NotPermitted(Box<Refusal>),
}

/// The making of one organisation's pools, and whose token a request for one shows, as one value that holds what they run on: an endpoint calls it, and knows no store.
pub trait PoolMaker: Send + Sync {
    /// Returns the actor whose live laptop's token `token` is, or why it signs nobody in. It opens no unit and writes nothing.
    ///
    /// # Errors
    ///
    /// [`Failure::Access`] where access's store fails.
    fn maker_of(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<Result<ActorId, NoBearer>, Failure>> + Send;

    /// Makes the pool `id` as `spec` writes it, for the person `maker`, through their laptop's token, as [`PoolParts::make_as`] does.
    ///
    /// # Errors
    ///
    /// As [`PoolParts::make_as`] fails.
    fn make(
        &self,
        maker: ActorId,
        id: &Id,
        spec: PoolSpec,
    ) -> impl Future<Output = Result<MakingAsked, Failure>> + Send;
}

/// Returns the laptop's token that a request shows as `shown`, where the organisation that its text names is `org`, the text that the request's address gives for its organisation; or why it signs nobody in. A pool's token is as unknown here as one that is none of ours. It asks no store.
///
/// # Errors
///
/// [`NoBearer::Unknown`] and [`NoBearer::Elsewhere`], as access's `token_at` says.
pub fn laptop_token_at(org: &str, shown: Option<&str>) -> Result<Token, NoBearer> {
    token_at(org, shown, TokenType::Laptop)
}

impl<A, B, P, M> PoolMaker for PoolParts<A, B, P, M>
where
    A: Access<Unit = B::Unit>,
    B: Store,
    P: Pools<Unit = B::Unit>,
    M: Means,
{
    async fn maker_of(&self, token: &Token) -> Result<Result<ActorId, NoBearer>, Failure> {
        let bearer = bearer(&self.access, token).await;
        Ok(match bearer.map_err(Failure::Access)? {
            Ok(Bearer::Laptop(actor)) => Ok(actor),
            // The text says a laptop's and the row a pool's, which no token that was kept whole does: nobody is signed in by it.
            Ok(Bearer::Pool(_)) => Err(NoBearer::Unknown),
            Err(none) => Err(none),
        })
    }

    async fn make(&self, maker: ActorId, id: &Id, spec: PoolSpec) -> Result<MakingAsked, Failure> {
        self.make_as(|judging| caller(maker, judging), id, spec)
            .await
    }
}

impl<A, B, P, M> PoolParts<A, B, P, M>
where
    A: Access<Unit = B::Unit>,
    B: Store,
    P: Pools<Unit = B::Unit>,
    M: Means,
{
    /// Makes the pool `id` as `spec` writes it, with one slot of each kind of session where it states none, and a token by which the pool proves itself, for the caller that `asking` gives under the policy in force, where they may make it.
    ///
    /// One unit does it all, under the policy that it reads as the last kept. It locks the organisation's tokens first, so that of two callers at once the second waits, and then reads whether the organisation has a pool: the check asks `pool.manage` of the caller, of the organisation's first pool where it has none, which a laptop may make for whoever may, and of the organisation where it has one. It then keeps the pool, with the organisation's row, and the token by its hash. One log line at `info` says a pool that is made, the event `flow.pool`, with the organisation, the pool and its maker, and nothing of the token.
    ///
    /// # Errors
    ///
    /// [`Failure::Board`], [`Failure::Access`] or [`Failure::Flow`] where that store fails, the first busy too where a policy was kept twice as this read the one in force; and [`Failure::NoToken`] where the program could draw no bytes. Nothing is kept then, but where the connection went as the unit was finished, which leaves it unknown whether the pool was made; its token is then shown to nobody.
    pub async fn make_as(
        &self,
        asking: impl FnOnce(&Judging) -> Caller + Send,
        id: &Id,
        spec: PoolSpec,
    ) -> Result<MakingAsked, Failure> {
        let (access, board, pools) = (&self.access, &self.board, &self.pools);
        let drawn = self.means.drawn().ok_or(Failure::NoToken)?;
        let token = Token::made(TokenType::Pool, &self.organisation, &drawn);
        let (pool, object) = described(id, spec)?;
        let begun = judged(board, access).await.map_err(Failure::Board)?;
        let (judging, unit) = begun.ok_or(Failure::Board(board_application::Failure::Busy(
            Busy::NotGiven,
        )))?;
        let caller = asking(&judging);
        let (unit, _) = access.live(unit, &[]).await.map_err(Failure::Access)?;
        let (unit, has) = pools.has_pool(unit).await.map_err(Failure::Flow)?;
        let asker = Asker {
            organisation: &self.organisation,
            caller: &caller,
            listed: &judging.listed,
            cites: None,
            board: None,
        };
        let resource = Resource {
            organisation: self.organisation.clone(),
            target: if has {
                Target::Organisation
            } else {
                Target::FirstPool
            },
        };
        let manage = [Permission::PoolManage];
        let checked = permitted(access, unit, &asker, &manage, &resource).await;
        let (unit, allowed) = checked.map_err(Failure::Access)?;
        if let Err(refused) = allowed {
            return Ok(MakingAsked::NotPermitted(Box::new(refusal(&refused))));
        }
        let unit = match make_pool(pools, unit, &pool).await? {
            Making::Made(unit, _) => unit,
            Making::Kept => return Ok(MakingAsked::Kept),
        };
        let whose = Bearer::Pool(id.clone());
        let kept = access.keep_token(unit, &token.hash(), &whose).await;
        let unit = kept.map_err(Failure::Access)?;
        finish(board, unit).await.map_err(Failure::Board)?;
        tracing::info!(
            event = "flow.pool",
            outcome = "made",
            org = %self.organisation,
            pool = %id,
            actor = %caller.actor()
        );
        Ok(MakingAsked::Made(Box::new(PoolMade {
            pool: object,
            token: PoolToken::new(token.written().to_owned()),
        })))
    }
}

/// Returns the pool `id` that `spec` writes, which its token proves, as it is kept and as an object: at its first generation, managed by hand, with each value in force that its maker left out.
///
/// # Errors
///
/// [`Failure::Flow`] where the spec has no etag, which its whole numbers always give it.
fn described(id: &Id, spec: PoolSpec) -> Result<(Pool, Object<PoolSpec>), Failure> {
    let (slots, defaults) = spec.in_force();
    let PoolSlots { build, investigate } = slots;
    let pool = Pool {
        id: id.clone(),
        slots: Slots { build, investigate },
        proof: Proof::PoolToken,
    };
    let first = Generation::FIRST;
    let etag = etag(PoolSpec::COLLECTION, id, first, None, &spec).ok_or_else(|| {
        let none = "The spec of a pool has no canonical text.".to_owned();
        Failure::Flow(flow_ports::Failure::Corrupt(none))
    })?;
    let object = Object::new(id.clone(), etag, first, None, spec, defaults);
    Ok((pool, object))
}

/// Returns what the check's refusal `refused` answers whoever asked to make a pool, in the words and with the details that a command on a card is refused by: that their credential does not hold the permission, whatever its person is granted, or that no grant of theirs gives it.
fn refusal(refused: &Refused) -> Refusal {
    let permission = refused.permission;
    let why = match refused.missing {
        Missing::Ceiling => format!(
            "their credential does not hold `{permission}`, whatever its person is granted."
        ),
        Missing::Resource
        | Missing::OwnAct
        | Missing::OwnCard
        | Missing::NotLive
        | Missing::Grant
        | Missing::Exceeds
        | Missing::Place => {
            format!("no grant or relation of theirs gives `{permission}` here.")
        }
    };
    let ask: Vec<&str> = refused.ask.iter().map(|role| role.id()).collect();
    let details = [
        ("step".to_owned(), refused.step.to_string().into()),
        ("permission".to_owned(), permission.to_string().into()),
        ("missing".to_owned(), refused.missing.to_string().into()),
        ("ask".to_owned(), ask.into()),
    ];
    let said = format!("This caller may not do this: {why}");
    Refusal::new(Code::NotPermitted, &said).with_details(details.into_iter().collect())
}
