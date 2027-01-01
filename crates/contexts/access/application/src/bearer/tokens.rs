// SPDX-License-Identifier: Apache-2.0
//! A token ended by its id, before its time: by whoever it is given to, who asks nobody, or by whoever may end anybody's. Whoever may not is told the same of another's token as of one that nobody has.

use access_domain::check::{Resource, Target};
use access_domain::{Bearer, TokenType};
use access_ports::{Failure, KeptToken, Tokens};
use wire::access::{Permission, TokenEnded, TokenId, TokenType as Published};

use crate::check::{Asker, Refused, permitted};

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
        let organisation = Resource {
            organisation: asker.organisation.clone(),
            target: Target::Organisation,
        };
        let manage = [Permission::TokenManage];
        let (unit, judged) = permitted(store, unit, asker, &manage, &organisation).await?;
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

/// Returns the payload of the line of `token`'s end: its id, its type and whose it was.
fn owed(token: &KeptToken) -> TokenEnded {
    let (actor, pool) = match &token.bearer {
        Bearer::Laptop(actor) | Bearer::Automation(actor) => (Some(*actor), None),
        Bearer::Pool(pool) => (None, Some(pool.clone())),
    };
    TokenEnded {
        token: token.id,
        r#type: published(token.bearer.r#type()).into(),
        actor,
        pool,
    }
}

/// Returns `type` as it is published.
fn published(r#type: TokenType) -> Published {
    match r#type {
        TokenType::Laptop => Published::Laptop,
        TokenType::Pool => Published::Pool,
        TokenType::Automation => Published::Automation,
    }
}
