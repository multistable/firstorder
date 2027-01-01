// SPDX-License-Identifier: Apache-2.0
//! A pool made by a caller, answered whole: whether they may make it, judged by access's check (of a permission); the pool and its token, both kept in one unit of the board's store or neither; and the pool as an object, with the token beside it, which is shown here and never again.

use std::future::Future;

use access_application::{
    Asker, Bearer, NoBearer, NoSignIn, Resource, SignInSecret, SignIns, Store as Access, Target,
    Token, TokenType, actor_of, permitted, signed_in_as, token_at,
};
use board_application::{Busy, Judging, SignedIn, Store, caller, etag, unpermitted};
use flow_domain::{Pool, Proof, Slots};
use flow_ports::Pools;
use wire::Refusal;
use wire::access::{Caller, Permission, Signatures};
use wire::object::{Generation, Id, Object, PoolSlots, PoolSpec, PoolToken, Written};

use super::{Making, Means, PoolParts, make_pool};
use crate::advance::judged;
use crate::failure::Failure;
use crate::organisation::{Unmade, keep};

/// What the making of a pool, asked by a caller, came to.
#[derive(Debug)]
pub enum MakingAsked {
    /// The pool is made and kept, with its token, which is shown nowhere else.
    Made(Box<Written<PoolSpec>>),
    /// The organisation has a pool of that id already, which stays as it was, and its token with it.
    Kept,
    /// The caller may not make it, by the check's refusal: nothing was kept. Whoever holds no grant for it is refused in the same words whether or not the organisation has a pool, as [`PoolParts::make_as`] says.
    NotPermitted(Box<Refusal>),
}

/// The making of one organisation's pools, and whose the token or the browser is that a request for one shows, as one value that holds what they run on: an endpoint calls it, and knows no store.
pub trait PoolMaker: Send + Sync {
    /// Returns the person whose live laptop's token `token` is, as the session of their laptop, or why it signs nobody in. It opens no unit and writes nothing.
    ///
    /// # Errors
    ///
    /// [`Failure::Access`] where access's store fails.
    fn maker_of(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<Result<SignedIn, NoBearer>, Failure>> + Send;

    /// Returns the person whom the browser that shows `secret` is signed in as, at a page, or why it is signed in as nobody. To find the sign-in is to use it, as access's `signed_in_as` says, which is all that it writes.
    ///
    /// # Errors
    ///
    /// [`Failure::Access`] where access's store fails.
    fn maker_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> impl Future<Output = Result<Result<SignedIn, NoSignIn>, Failure>> + Send;

    /// Makes the pool `id` as `spec` writes it, for `maker`, whom one of the two above found, as [`PoolParts::make_as`] does.
    ///
    /// # Errors
    ///
    /// As [`PoolParts::make_as`] fails.
    fn make(
        &self,
        maker: SignedIn,
        id: &Id,
        spec: PoolSpec,
    ) -> impl Future<Output = Result<MakingAsked, Unmade>> + Send;
}

/// Returns the laptop's token that a request shows as `shown`, where the organisation that its text names is `org`, the text that the request's address gives for its organisation; or why it signs nobody in. A pool's token, or an automation's, is as unknown here as one that is none of ours. It asks no store.
///
/// # Errors
///
/// [`NoBearer::Unknown`] and [`NoBearer::Elsewhere`], as access's `token_at` says.
pub fn laptop_token_at(org: &str, shown: Option<&str>) -> Result<Token, NoBearer> {
    token_at(org, shown, &[TokenType::Laptop])
}

impl<A, B, P, M, S, I> PoolMaker for PoolParts<A, B, P, M, S, I>
where
    A: SignIns<Unit = B::Unit>,
    B: Store,
    P: Pools<Unit = B::Unit>,
    M: Means,
    S: Signatures,
    I: Send + Sync,
{
    async fn maker_of(&self, token: &Token) -> Result<Result<SignedIn, NoBearer>, Failure> {
        let found = actor_of(&self.access, token).await;
        Ok(found.map_err(Failure::Access)?.map(SignedIn::Laptop))
    }

    async fn maker_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> Result<Result<SignedIn, NoSignIn>, Failure> {
        let found = signed_in_as(&self.access, secret).await;
        let member = found.map_err(Failure::Access)?;
        Ok(member.map(SignedIn::Page).ok_or(NoSignIn::Gone))
    }

    async fn make(&self, maker: SignedIn, id: &Id, spec: PoolSpec) -> Result<MakingAsked, Unmade> {
        self.make_as(|judging| caller(maker, judging), id, spec)
            .await
    }
}

impl<A, B, P, M, S, I> PoolParts<A, B, P, M, S, I>
where
    A: Access<Unit = B::Unit>,
    B: Store,
    P: Pools<Unit = B::Unit>,
    M: Means,
    S: Signatures,
    I: Send + Sync,
{
    /// Makes the pool `id` as `spec` writes it, with one slot of each kind of session where it states none, and a token by which the pool proves itself, for the caller that `asking` gives under the policy in force, where they may make it.
    ///
    /// One unit does it all, under the policy that it reads as the last kept. It locks the organisation's tokens first, so that of two callers at once the second waits, and then reads whether the organisation has a pool. The check asks `pool.manage` of the caller at the organisation's first pool, which a laptop may make for whoever may, whether or not there is a pool; and, where there is one, at the organisation too, which no laptop passes. So a caller whom no grant gives it is refused alike before the first pool and after it, and only one who holds it learns that there is a pool. It then keeps the pool, with the organisation's row, and the token by its hash. One log line at `info` says a pool that is made, the event `flow.pool`, with the organisation, the pool and its maker, and nothing of the token.
    ///
    /// # Errors
    ///
    /// [`Unmade::Failed`] where nothing was kept: with [`Failure::Board`], [`Failure::Access`] or [`Failure::Flow`] where that store fails, the first busy too where a policy was kept twice as this read the one in force; and with [`Failure::NoToken`] where the program could draw no bytes. And [`Unmade::Unknown`] where the connection went as the unit was being kept, which leaves it unknown whether the pool was made; its token is then shown to nobody.
    pub async fn make_as(
        &self,
        asking: impl FnOnce(&Judging) -> Caller + Send,
        id: &Id,
        spec: PoolSpec,
    ) -> Result<MakingAsked, Unmade> {
        let (access, board, pools) = (&self.access, &self.board, &self.pools);
        let drawn = self.means.drawn().ok_or(Failure::NoToken)?;
        let token = Token::made(TokenType::Pool, &self.organisation, &drawn);
        let (pool, object) = described(id, spec)?;
        let begun = judged(board, access).await.map_err(Failure::Board)?;
        let (judging, unit) = begun.ok_or(Failure::Board(board_application::Failure::Busy(
            Busy::NotGiven,
        )))?;
        let caller = asking(&judging);
        let unit = access.lock_tokens(unit).await.map_err(Failure::Access)?;
        let (unit, has) = pools.has_pool(unit).await.map_err(Failure::Flow)?;
        let asker = Asker {
            organisation: &self.organisation,
            caller: &caller,
            listed: &judging.listed,
            board: None,
        };
        let later = has.then_some(Target::Organisation);
        let mut unit = unit;
        for target in [Some(Target::FirstPool), later].into_iter().flatten() {
            let organisation = self.organisation.clone();
            let resource = Resource {
                organisation,
                target,
            };
            let manage = [Permission::PoolManage];
            let checked = permitted(access, unit, &asker, &manage, &resource).await;
            let (judged, allowed) = checked.map_err(Failure::Access)?;
            if let Err(refused) = allowed {
                return Ok(MakingAsked::NotPermitted(unpermitted(&refused)));
            }
            unit = judged;
        }
        let unit = match make_pool(pools, unit, &pool).await? {
            Making::Made(unit, _) => unit,
            Making::Kept => return Ok(MakingAsked::Kept),
        };
        let whose = Bearer::Pool(id.clone());
        let kept = access.keep_token(unit, &token.hash(), &whose).await;
        let unit = kept.map_err(Failure::Access)?;
        keep(board, unit).await?;
        tracing::info!(
            event = "flow.pool",
            outcome = "made",
            org = %self.organisation,
            pool = %id,
            actor = %caller.actor()
        );
        Ok(MakingAsked::Made(Box::new(Written {
            object,
            token: Some(PoolToken::new(token.written().to_owned())),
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
