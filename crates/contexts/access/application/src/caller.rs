// SPDX-License-Identifier: Apache-2.0
//! Who calls, told to the caller alone: by a token, a laptop's or an automation's, or by the browser that they are signed in from, their organisation, their sort, their actor, a person's own name and address, and when the credential that they showed ends.
//!
//! Whose the credential is, and that it is live, is judged by the same use cases as at every other endpoint, first; and all that is read after is read of that one actor, of that one credential and of the organisation that the credential names, so that nothing here can be asked of anybody else.

use std::future::Future;

use access_domain::sign_in::SignInSecret;
use access_domain::{Email, Token, TokenType};
use access_ports::{CallerFacts, Callers, Failure, Store};
use wire::access::{CallerSort, CallerView, CallersOrganisation, OrganisationId};
use wire::board::ActorId;
use wire::policy::Settings;

use crate::bearer::{NoBearer, actor_of, automation_of};
use crate::browser::{NoSignIn, signed_in_as};

/// Who a request is known to come from at an endpoint that people and automations call, before any policy is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignedIn {
    /// The person whose laptop's token it shows, by their actor.
    Laptop(ActorId),
    /// The automation whose token it shows, by its own actor.
    Automation(ActorId),
    /// The person whose browser sent it from a page, by their actor.
    Page(ActorId),
}

/// Returns whom `token` signs in at such an endpoint, where it is live: an automation by its own actor, as [`automation_of`] reads it, and a person by theirs, as [`actor_of`] does; or why it signs in nobody, a pool's among them, which stands for no caller who asks. It reads the token alone, by its hash, outside any unit.
///
/// # Errors
///
/// The store's failure.
pub async fn signed_in_by<S: Store>(
    store: &S,
    token: &Token,
) -> Result<Result<SignedIn, NoBearer>, Failure> {
    Ok(match token.r#type() {
        TokenType::Laptop => actor_of(store, token).await?.map(SignedIn::Laptop),
        TokenType::Automation => automation_of(store, token).await?.map(SignedIn::Automation),
        TokenType::Pool => Err(NoBearer::Unknown),
    })
}

/// What the policy in force of one organisation calls it, and calls one of its people. Access keeps no policy, so a context above, which does, meets this.
pub trait Names: Send + Sync {
    /// Returns what the policy in force calls the organisation, and the person at the address `person`, where there is one to name. It gives nothing of any other person.
    ///
    /// # Errors
    ///
    /// The failure of the store that keeps the policy: [`Failure::Busy`] and [`Failure::Lost`] as access's own, and [`Failure::AnotherStore`], by that store's code, where it keeps none, or one that does not read.
    fn called(
        &self,
        person: Option<&Email>,
    ) -> impl Future<Output = Result<Called, Failure>> + Send;
}

/// What the policy in force of an organisation calls it and one person, for that person to be told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Called {
    /// The organisation's name; none where its settings write none.
    pub organisation: Option<String>,
    /// Its time zone, by its name in the time zone database; none where its settings write none.
    pub zone: Option<String>,
    /// The person's name; none where the policy lists nobody at their address, or nobody was asked for.
    pub person: Option<String>,
}

/// Returns who calls, to whoever shows `token`, where it is live, by `store` and by what `names` gives of the policy in force; or why the token signs nobody in, as [`signed_in_by`] says. It writes nothing.
///
/// # Errors
///
/// The failure of the store, or of the one that keeps the policy.
pub async fn caller_by_token<S: Callers, N: Names>(
    store: &S,
    names: &N,
    token: &Token,
) -> Result<Result<CallerView, NoBearer>, Failure> {
    let (sort, actor) = match signed_in_by(store, token).await? {
        Ok(SignedIn::Laptop(actor)) => (CallerSort::Laptop, actor),
        Ok(SignedIn::Automation(actor)) => (CallerSort::Automation, actor),
        Ok(SignedIn::Page(actor)) => (CallerSort::Page, actor),
        Err(why) => return Ok(Err(why)),
    };
    // None where the token was taken away between the two reads.
    let Some(facts) = store.of_token(&token.hash()).await? else {
        return Ok(Err(NoBearer::Unknown));
    };
    let told = told(names, token.organisation(), sort, actor, facts).await?;
    Ok(Ok(told))
}

/// Returns who calls, to the browser that shows `secret`, the secret of a sign-in of `organisation`, as [`own_sign_in`](crate::own_sign_in) reads the two of what it shows; or why it is signed in as nobody. To ask is to use the sign-in, as at every endpoint, and the end that is told is the one that this use leaves.
///
/// # Errors
///
/// As [`caller_by_token`]'s.
pub async fn caller_by_sign_in<S: Callers, N: Names>(
    store: &S,
    names: &N,
    organisation: &OrganisationId,
    secret: &SignInSecret,
) -> Result<Result<CallerView, NoSignIn>, Failure> {
    if !store.is_of(organisation) {
        return Ok(Err(NoSignIn::Elsewhere));
    }
    let Some(member) = signed_in_as(store, secret).await? else {
        return Ok(Err(NoSignIn::Gone));
    };
    // None where the browser was signed out between the two reads.
    let Some(facts) = store.of_sign_in(secret.digest()).await? else {
        return Ok(Err(NoSignIn::Gone));
    };
    let told = told(names, organisation, CallerSort::Page, member, facts).await?;
    Ok(Ok(told))
}

/// Returns what the caller of `sort` whose actor is `actor` is told of themselves, in `organisation`: what the store keeps of them, `facts`, and what `names` gives for the address that is among them. An organisation that writes no zone goes by the program's own; one that writes no name is told as one that has none, since who reads this shows its id.
///
/// # Errors
///
/// The failure of the store that keeps the policy.
async fn told<N: Names>(
    names: &N,
    organisation: &OrganisationId,
    sort: CallerSort,
    actor: ActorId,
    facts: CallerFacts,
) -> Result<CallerView, Failure> {
    let CallerFacts { address, ends } = facts;
    let person = address.as_ref().map(Email::read);
    let called = names.called(person.as_ref()).await?;
    let zone = called
        .zone
        .unwrap_or_else(|| Settings::of_the_program(organisation).zone);
    Ok(CallerView {
        organisation: CallersOrganisation {
            id: organisation.clone(),
            name: called.organisation,
            zone,
        },
        sort: sort.into(),
        actor,
        name: called.person,
        address,
        ends,
    })
}
