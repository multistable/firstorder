// SPDX-License-Identifier: Apache-2.0
//! The live tokens, listed to whoever may read them all, and to anybody else their own alone; and one ended by its id, before its time: by whoever it is given to, who asks nobody, or by whoever may end anybody's. Whoever may not is told the same of another's token as of one that nobody has.

use std::future::Future;

use access_domain::Bearer;
use access_domain::check::{Resource, Target};
use access_ports::{Failure, KeptToken, SignIns, Tokens};
use wire::access::{Permission, TokenEnded, TokenId, TokenView};
use wire::{Page, Refusal};

use crate::caller::SignedIn;
use crate::check::{Asker, Refused, permitted};

/// What the endpoints of the tokens ask of one organisation: who calls, of access's store; and then the list of its tokens, or the end of one, each judged by the policy in force, in a unit of the board's store. Access keeps no policy and no log, so a context above, which does, meets this.
pub trait TokenCalls: Send + Sync {
    /// Access's store.
    type Access: SignIns;

    /// Returns access's store of the organisation.
    fn access(&self) -> &Self::Access;

    /// Returns the page of the live tokens that `by` may read, as [`live_tokens`] says, in the order of their ids, which begins after the id `after`, whether a token has it or not, and holds `limit` of them at the most.
    ///
    /// # Errors
    ///
    /// Either store's failure.
    fn list(
        &self,
        by: SignedIn,
        after: Option<TokenId>,
        limit: Option<usize>,
    ) -> impl Future<Output = Result<Page<TokenView>, Failure>> + Send;

    /// Ends the token whose id `named` is, for `by`, as [`end_token`] says, and keeps the line that is owed for it.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] where a policy was kept meanwhile too, and then nothing was ended; and either store's failure.
    fn end(
        &self,
        by: SignedIn,
        named: &str,
    ) -> impl Future<Output = Result<EndAsked, Failure>> + Send;
}

/// What came of the end of a token that an endpoint was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndAsked {
    /// It has ended, now or before, as it then stands.
    Ended(TokenView),
    /// Nothing was ended, since the caller may not: the refusal, in the words of whoever keeps the policy.
    NotPermitted(Box<Refusal>),
    /// Nothing was ended: [`NotEnded::NotKept`].
    NotKept,
}

/// Returns the live tokens of the organisation of `store` that `asker` may read, in the order of their ids: every one where they hold `token.read` at the organisation, by [`permitted`], and else their own alone, so that nothing tells them that there are others. `unit` is a unit of the board's store that its caller began; nothing is written in it, and it is let go.
///
/// # Errors
///
/// As [`permitted`]'s; and the store's failure, as its calls say.
pub async fn live_tokens<S: Tokens>(
    store: &S,
    unit: S::Unit,
    asker: &Asker<'_>,
) -> Result<Vec<TokenView>, Failure> {
    let read = [Permission::TokenRead];
    let (unit, judged) = permitted(store, unit, asker, &read, &whole(asker)).await?;
    let whose = judged.is_err().then(|| *asker.caller.actor());
    let (_, live) = store.live_tokens(unit, whose).await?;
    Ok(live.iter().map(view).collect())
}

/// Returns the whole organisation of `asker`, as what a permission is asked on.
fn whole(asker: &Asker<'_>) -> Resource {
    Resource {
        organisation: asker.organisation.clone(),
        target: Target::Organisation,
    }
}

/// What [`end_token`] did with the token that it was given the id of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The unit ended it, so that its caller owes the log the line that says it.
    Now {
        /// The token, as it stands once it has ended.
        token: KeptToken,
        /// The payload of the line, `token.ended`.
        owed: TokenEnded,
    },
    /// It had ended already, before its time or by it: the unit wrote nothing, and the log is owed nothing.
    Before(KeptToken),
}

impl Ended {
    /// Returns the token as its end is answered.
    #[must_use]
    pub fn view(&self) -> TokenView {
        match self {
            Self::Now { token, owed: _ } | Self::Before(token) => view(token),
        }
    }
}

/// Why [`end_token`] ended no token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotEnded {
    /// The token is not the asker's own, and they may not end another's; or there is none of the id, and they may not end one: the two are refused alike, by the check's one refusal.
    Refused(Refused),
    /// The organisation keeps no token of the id, as whoever may end any of them is told.
    NotKept,
}

/// Ends the token of the organisation of `store` whose id `named` is, by `asker`, in `unit`, a unit of the board's store that its caller began, and which its caller finishes, with the line that it owes. Under the tokens' lock the token is looked for first, and an actor ends one of their own, whatever they may do, so that whoever fears for their token ends it at once; for any other, a pool's among them, they are asked for `token.manage` at the organisation, by [`permitted`]. An asker who may not is refused alike whether the id is another's token's, no token's or no id at all, and so learns nothing of the tokens there. A token that has ended already is answered as it stands, and nothing is written, so that an end that is asked again, after an answer that was lost, is answered alike.
///
/// # Errors
///
/// [`Failure::Misused`] where the organisation of `asker` is not `store`'s, before the unit is asked anything; and the store's failure, as its calls say. The unit is then dropped, and keeps nothing.
pub async fn end_token<S: Tokens>(
    store: &S,
    unit: S::Unit,
    asker: &Asker<'_>,
    named: &str,
) -> Result<Result<(S::Unit, Ended), NotEnded>, Failure> {
    if !store.is_of(asker.organisation) {
        return Err(Failure::Misused(
            "A token was to be ended by a caller of another organisation than the store's: a token is ended in its own alone.",
        ));
    }
    let unit = store.lock_tokens(unit).await?;
    let (unit, kept) = match named.parse::<TokenId>() {
        Ok(id) => store.kept_token(unit, id).await?,
        Err(_) => (unit, None),
    };
    let own = kept.as_ref().is_some_and(|token| is_own(token, asker));
    let unit = if own {
        unit
    } else {
        let manage = [Permission::TokenManage];
        let (unit, judged) = permitted(store, unit, asker, &manage, &whole(asker)).await?;
        if let Err(refused) = judged {
            return Ok(Err(NotEnded::Refused(refused)));
        }
        unit
    };
    let Some(token) = kept else {
        return Ok(Err(NotEnded::NotKept));
    };
    if !token.live {
        return Ok(Ok((unit, Ended::Before(token))));
    }
    let (unit, token) = store.end_token(unit, token.id).await?;
    let owed = owed(&token);
    Ok(Ok((unit, Ended::Now { token, owed })))
}

/// Returns whether `token` is the asker's own: one that is given to their actor. A pool's is nobody's own.
fn is_own(token: &KeptToken, asker: &Asker<'_>) -> bool {
    match &token.bearer {
        Bearer::Laptop(actor) | Bearer::Automation(actor) => actor == asker.caller.actor(),
        Bearer::Pool(_) => false,
    }
}

/// Returns what is told of `token` to whoever may read it.
fn view(token: &KeptToken) -> TokenView {
    let TokenEnded {
        token: id,
        r#type,
        actor,
        pool,
    } = owed(token);
    TokenView {
        id,
        r#type,
        actor,
        pool,
        made: token.made,
        ends: token.ends,
    }
}

/// Returns the payload of the line of `token`'s end: its id, its type and whose it was.
fn owed(token: &KeptToken) -> TokenEnded {
    let (actor, pool) = match &token.bearer {
        Bearer::Laptop(actor) | Bearer::Automation(actor) => (Some(*actor), None),
        Bearer::Pool(pool) => (None, Some(pool.clone())),
    };
    TokenEnded {
        token: token.id,
        r#type: token.bearer.r#type().into(),
        actor,
        pool,
    }
}
