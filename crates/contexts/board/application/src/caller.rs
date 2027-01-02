// SPDX-License-Identifier: Apache-2.0
//! Who sends a request: the token that it shows, held to what opens the endpoint and to the organisation that its address names, and the token's actor; or the person whom the browser that sends it is signed in as; either read before the board is touched; and, of a person, their role under the policy in force.

use access_application::{
    NoBearer, NoSignIn, SignInSecret, SignIns, SignedIn, Token, role, signed_in_as, signed_in_by,
};
use wire::Refusal;
use wire::access::{Caller, Surface};
use wire::endpoints::Credential;

use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Returns the token that a request shows as `shown`, of a type that `opened_by` holds, what opens the request's endpoint, as its row of the table says, and whose organisation is the one that `org`, the text of the request's address, names. It asks no store, so whose stores to ask is known from the token that it returns.
///
/// # Errors
///
/// `not_signed_in` where `shown` is none, no token of ours, or one of another type, as a pool's, whatever `org` is; `no_organisation` where it is a token of a type that is taken and `org` is not its organisation's id.
pub fn token_at(
    org: &str,
    shown: Option<&str>,
    opened_by: &[Credential],
) -> Result<Token, Box<Refusal>> {
    access_application::token_at(org, shown, opened_by).map_err(refused)
}

/// Returns whose token `token` is, where it is live, as access's [`signed_in_by`] reads it. It touches nothing of the board.
///
/// # Errors
///
/// `not_signed_in` where `token` is a pool's, where the store does not keep it or keeps it live for another type's bearer, or where its organisation was removed, whether the token is live or has ended; `token_ended` where any other has ended, by the database's clock; `no_organisation` where it is a token of another organisation than the store's; `busy` or `bug` where access's store failed, in the words of what the request does, `doing`.
pub async fn bearer<A: access_application::Store>(
    access: &A,
    token: &Token,
    doing: Doing,
) -> Result<SignedIn, Box<Refusal>> {
    match signed_in_by(access, token).await {
        Ok(signed_in) => signed_in.map_err(refused),
        Err(failure) => Err(met(access_failed(failure), doing)),
    }
}

/// Returns the person whom the browser that shows `secret` is signed in as, as access's `signed_in_as` reads them, or why it is signed in as nobody, for the door to say how to sign in again. It reads the sign-in alone, outside any unit, which is to use it, and touches nothing of the board.
///
/// # Errors
///
/// `busy` or `bug` where access's store failed, in the words of what the request does, `doing`.
pub async fn person_at_a_page<A: SignIns>(
    access: &A,
    secret: &SignInSecret,
    doing: Doing,
) -> Result<Result<SignedIn, NoSignIn>, Box<Refusal>> {
    match signed_in_as(access, secret).await {
        Ok(member) => Ok(member.map(SignedIn::Page).ok_or(NoSignIn::Gone)),
        Err(failure) => Err(met(access_failed(failure), doing)),
    }
}

/// Returns the refusal of a request that has no bearer, for the reason `why`, which access words.
fn refused(why: NoBearer) -> Box<Refusal> {
    Box::new(why.refusal())
}

/// Returns the caller that `signed_in` is under `judging`: a laptop is the person whose machine it is, and a person at a page is themselves, each with the role that `judging` gives them, and a guest's where it gives them none; and an automation is itself, for whom no policy gives a role.
#[must_use]
pub fn caller(signed_in: SignedIn, judging: &Judging) -> Caller {
    match signed_in {
        SignedIn::Laptop(actor) => Caller::Laptop {
            actor,
            role: role(&judging.roles, actor),
        },
        SignedIn::Automation(actor) => Caller::Automation { actor },
        SignedIn::Page(actor) => Caller::Person {
            actor,
            role: role(&judging.roles, actor),
            surface: Surface::Page,
        },
    }
}
