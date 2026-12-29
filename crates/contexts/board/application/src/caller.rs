// SPDX-License-Identifier: Apache-2.0
//! Who sends a request: the token that it shows, a laptop's, held to the organisation that its address names; the token's actor, read before the board is touched; and their role under the policy in force.

use access_application::{Bearer, NoBearer, Token, TokenType, role};
use wire::Refusal;
use wire::access::Caller;
use wire::board::ActorId;

use crate::failed::before_finish;
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Returns the laptop's token that a request shows as `shown`, whose organisation is the one that `org`, the text of the request's address, names. It asks no store, so whose stores to ask is known from the token that it returns.
///
/// # Errors
///
/// `not_signed_in` where `shown` is none, no token of ours, or one of another type, as a pool's, whatever `org` is; `no_organisation` where it is a laptop's token and `org` is not its organisation's id.
pub fn token_at(org: &str, shown: Option<&str>) -> Result<Token, Box<Refusal>> {
    access_application::token_at(org, shown, TokenType::Laptop).map_err(refused)
}

/// Returns the actor whose laptop's token `token` is, where the token is live. It reads the token alone, by its hash, outside any unit, and touches nothing of the board.
///
/// # Errors
///
/// `not_signed_in` where the store does not keep the token for an actor, or its organisation was removed, whether the token is live or has ended; `token_ended` where any other has ended, by the database's clock; `no_organisation` where it is a token of another organisation than the store's; `busy` or `bug` where access's store failed.
pub async fn bearer<A: access_application::Store>(
    access: &A,
    token: &Token,
) -> Result<ActorId, Box<Refusal>> {
    match access_application::bearer(access, token).await {
        Ok(Ok(Bearer::Laptop(actor))) => Ok(actor),
        Ok(Ok(Bearer::Pool(_))) => Err(refused(NoBearer::Unknown)),
        Ok(Err(why)) => Err(refused(why)),
        Err(failure) => Err(Box::new(before_finish(access_failed(failure)))),
    }
}

/// Returns the refusal of a request that has no bearer, for the reason `why`, which access words.
fn refused(why: NoBearer) -> Box<Refusal> {
    Box::new(why.refusal())
}

/// Returns the caller that `actor`, whose laptop's token a request shows, is under `judging`: the person whose machine it is, with the role that `judging` gives them, and a guest's where it gives them none.
#[must_use]
pub fn caller(actor: ActorId, judging: &Judging) -> Caller {
    Caller::Laptop {
        actor,
        role: role(&judging.roles, actor),
    }
}
