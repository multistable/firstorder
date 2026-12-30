// SPDX-License-Identifier: Apache-2.0
//! A browser signed in: a request to sign in, asked and then returned, once; and, for the member whom [`admit`](crate::admit) signs in by what their issuer said for it, the browser's sign-in, made, known at each request from then on, and signed out of.

use access_domain::sign_in::{
    self, Admitted, Asked, Draws, InvitationCode, NotReturned, Return, Returned, Secret, SignIn,
    SignInSecret,
};
use access_ports::{Failure, SignIns};
use wire::Refusal;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::bearer::no_organisation;

/// Asks to sign in to `organisation`, the store's, in `unit`, a unit of the board's store that its caller began, for a person who showed `invitation`, the code of their invitation, where they showed one: keeps the request, asked at the unit's time, and returns it with what goes to the issuer and what the browser keeps, each value written from `draws`, bytes that its caller drew at random. Nothing is said of the code, since whether it is the member's is judged once the issuer has said who the person is.
///
/// Where the store keeps no such organisation, or it was removed, nothing is kept, and the answer is [`no_organisation`], the same for both.
///
/// # Errors
///
/// [`Failure::Misused`] where `organisation` is another than the store's; and the store's failure, as each of its calls says. The unit is then dropped, as where the answer is a refusal, and keeps nothing.
pub async fn ask<S: SignIns>(
    store: &S,
    unit: S::Unit,
    organisation: &OrganisationId,
    invitation: Option<&InvitationCode>,
    draws: &Draws,
) -> Result<Result<(S::Unit, Asked), Refusal>, Failure> {
    let (unit, now) = store.now(unit).await?;
    let asked = sign_in::ask(organisation, invitation, draws, now);
    let (unit, kept) = store.keep_request(unit, &asked.request).await?;
    if kept {
        Ok(Ok((unit, asked)))
    } else {
        Ok(Err(no_organisation()))
    }
}

/// Returns the request that `back` is the return of, once it is judged to be its own, at the unit's time: what the claims of an identity token are judged for, and what [`admit`](crate::admit) then takes. Of all the returns of a request, one at the most is answered so.
///
/// `unit` is a unit that its caller began for this alone. It is kept here, before the return is judged, so that a return that brings the request's own secret has used it whatever comes after: whether it is refused, whether its person is then signed in, and whether its caller goes on at all. So the caller asks the issuer only once it is answered, and holds no unit as it does.
///
/// A return whose state names another organisation than the store's is refused before the store is asked anything, and one whose state no request there has is refused as [`NotReturned::State`]. Whoever is refused is told one thing for every case, which its caller sees to.
///
/// # Errors
///
/// The store's failure, as each of its calls says. Where it is the finishing that fails, the request may have been used.
pub async fn returned<S: SignIns>(
    store: &S,
    unit: S::Unit,
    back: &Return,
) -> Result<Result<Returned, NotReturned>, Failure> {
    if !store.is_of(back.state.organisation()) {
        return Ok(Err(NotReturned::Organisation));
    }
    let secret = back.secret.as_ref().map(Secret::digest);
    let (unit, taken) = store
        .take_request(unit, back.state.digest(), secret)
        .await?;
    let (unit, now) = store.now(unit).await?;
    store.finish(unit).await?;
    let Some((request, used)) = taken else {
        return Ok(Err(NotReturned::State));
    };
    Ok(request.returned(used, back, now))
}

/// Signs in, from one browser, the member whom `admitted` says, in `unit`, the unit in which [`admit`](crate::admit) judged them: keeps the browser's sign-in, made at the unit's time, and returns its secret, written from `random`, 32 bytes that its caller drew at random. The secret is answered this once, for that browser alone, and nothing answers it again.
///
/// # Errors
///
/// The store's failure, as `SignIns::keep_sign_in` says: [`Failure::Misused`] among them, where the unit has not locked the tokens, as [`admit`](crate::admit) does.
pub async fn signed_in<S: SignIns>(
    store: &S,
    unit: S::Unit,
    admitted: &Admitted,
    random: &[u8; 32],
) -> Result<(S::Unit, SignInSecret), Failure> {
    let (sign_in, secret) = SignIn::made(random, admitted);
    let unit = store.keep_sign_in(unit, &sign_in).await?;
    Ok((unit, secret))
}

/// Returns the member whom the browser that shows `secret` is signed in as, outside any unit, by the database's clock; none where it is signed in as nobody: for a secret that was never a sign-in's, a sign-in that has ended, in whichever way, and an organisation that was removed alike, so that its caller cannot tell one from another. To ask is to use the sign-in, whose last use the store renews once a minute.
///
/// # Errors
///
/// The store's failure, as `SignIns::sign_in` says.
pub async fn signed_in_as<S: SignIns>(
    store: &S,
    secret: &SignInSecret,
) -> Result<Option<ActorId>, Failure> {
    store.sign_in(secret.digest()).await
}

/// Signs out the browser that shows `secret`, in `unit`, a unit of the board's store that its caller began: its sign-in ends, and no other of its member's does. Where there is none, the browser is signed out already, and that is no refusal.
///
/// # Errors
///
/// The store's failure, as `SignIns::end_sign_in` says.
pub async fn sign_out<S: SignIns>(
    store: &S,
    unit: S::Unit,
    secret: &SignInSecret,
) -> Result<S::Unit, Failure> {
    store.end_sign_in(unit, secret.digest()).await
}
