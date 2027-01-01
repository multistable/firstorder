// SPDX-License-Identifier: Apache-2.0
//! How each of the board's endpoints is mounted, and who calls it: what every handler of the board's takes, whichever thing it reads or sends.
//!
//! A handler asks [`entered`] whose the credential is as its first step, reads what is its own of the request, and then, by [`Entered::judged`], has the policy in force read and the caller judged under it. The two are apart since a request that is refused by its form is refused before the policy is read.

use std::future::Future;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use board_application::access::{NoBearer, NoSignIn, sign_in_at};
use board_application::{
    Doing, Judging, Sender, SignedIn, Store, access, bearer, caller, judging, person_at_a_page,
    token_at,
};
use firstorder_http::{
    Asked, NOT_SIGNED_IN, PublicAddress, Shown, endpoint, shown, shows_nothing,
    signed_in_as_nobody, whole,
};
use serde::de::DeserializeOwned;
use wire::access::{Caller, OrganisationId};
use wire::endpoints::{
    ASKS_AT, Address, BOARD_AT, BOARDS_AT, CARD_AT, CARDS_AT, COMMAND_AT, CREATE_AT, FEED_AT,
    POLICY_AT, REPOSITORIES_AT, REPOSITORY_AT, SETTINGS_AT, TAG_AT, TAGS_AT,
};

use crate::Stores;
use crate::answer::{Stop, doing};

/// Returns the endpoint at `at` alone, as [`endpoint`] mounts one: `name` says which command it asks for, by what its path names, and `work` is given what was asked, what the path names and the request. The work runs to its end, as [`whole`] says, and what it refuses is answered with the fix that the refusal has at this endpoint.
pub(crate) fn mounted<P, N, F, W>(at: Address, name: N, work: W) -> Router
where
    P: DeserializeOwned + Send + 'static,
    N: Fn(&P) -> &str + Clone + Send + Sync + 'static,
    F: Future<Output = Result<Response, Stop>> + Send + 'static,
    W: FnOnce(Asked, P, Request) -> F + Clone + Send + Sync + 'static,
{
    endpoint(at, name, unread, move |asked, named, request| {
        let work = work(asked.clone(), named, request);
        whole(asked, async move {
            work.await.map_err(|stop| stop.fixed(at.method))
        })
    })
}

/// Answers a path that an endpoint holds, whose `{org}`, `{card}`, `{board}`, `{tag}`, `{repository}` or command is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}`, a `{card}`, a `{board}`, a `{tag}`, a `{repository}` or a command",
        &format!(
            "Name the organisation by its id, the card by its id or its key, the board, the tag and the repository by their ids, and the command by its name, as `{CARDS_AT}`, `{CREATE_AT}`, `{COMMAND_AT}`, `{CARD_AT}`, `{ASKS_AT}`, `{FEED_AT}`, `{SETTINGS_AT}`, `{BOARDS_AT}`, `{BOARD_AT}`, `{TAGS_AT}`, `{TAG_AT}`, `{REPOSITORIES_AT}`, `{REPOSITORY_AT}` and `{POLICY_AT}` take them."
        ),
    )
}

/// What each of the board's endpoints answers on.
#[derive(Clone)]
pub(crate) struct Parts<M> {
    /// Makes the stores of one organisation, as [`endpoints`](crate::endpoints) says.
    pub(crate) stores: M,
    /// The address at which people's browsers reach the program; none where nobody signs in to it from one.
    pub(crate) public: Option<PublicAddress>,
}

/// Whose a request is, by its credential, before any policy judges them.
pub(crate) struct Entered<S, A> {
    /// Who signed in.
    signed_in: SignedIn,
    /// The organisation that the path and the credential both name.
    organisation: OrganisationId,
    /// That organisation's stores.
    stores: Stores<S, A>,
    /// What the request does, by its endpoint's method.
    doing: Doing,
}

/// Returns whose the one credential is that `headers` show, a token or a browser's sign-in, its organisation, and that organisation's stores, which `parts` makes. What the request does is read of the endpoint that was `asked`. The credential is held to `org`, the text of the path's `{org}`, before any store is made, and is the one thing that the stores are asked here.
///
/// # Errors
///
/// `bad_request` where `headers` show two credentials, or a browser's in a request that does not come from a page of the program's own; `not_signed_in` where they show no token of ours, one of a type that is not taken here, as a pool's, one that is not kept, or one of an organisation that was removed, live or ended, and where they show a browser's sign-in that is no more; `no_organisation` where it is a credential of ours and `org` is not its organisation's id; `token_ended` where any other token has ended; `busy` or `bug` where access's store failed.
pub(crate) async fn entered<S: Store, A: access::SignIns>(
    parts: &Parts<impl Fn(&OrganisationId) -> Stores<S, A>>,
    asked: &Asked,
    org: &str,
    headers: &HeaderMap,
) -> Result<Entered<S, A>, Stop> {
    let doing = doing(asked.at().method);
    let (signed_in, organisation, stores) = match shown(headers, parts.public.as_ref())? {
        Shown::SignIn(browser) => {
            let held = browser.held()?;
            let (organisation, secret) = sign_in_at(org, held).map_err(nobody)?;
            let stores = (parts.stores)(&organisation);
            let member = person_at_a_page(&stores.access, &secret, doing).await?;
            (member.map_err(nobody)?, organisation, stores)
        }
        Shown::Token(text) => {
            let token = token_at(org, Some(text))?;
            let organisation = token.organisation().clone();
            let stores = (parts.stores)(&organisation);
            let bearer = bearer(&stores.access, &token, doing).await?;
            (bearer, organisation, stores)
        }
        Shown::Nothing => {
            let refusal = NoBearer::Unknown.refusal();
            return Err(shows_nothing(refusal, NOT_SIGNED_IN, parts.public.as_ref()).into());
        }
    };
    Ok(Entered {
        signed_in,
        organisation,
        stores,
        doing,
    })
}

/// Returns the refusal of a browser that is signed in as nobody at the address that it asks, for the reason `why`, which access words. Its fix is no token's, so it is not the one that its code gives.
fn nobody(why: NoSignIn) -> Stop {
    signed_in_as_nobody(why.refusal()).into()
}

impl<S: Store, A: access::SignIns<Unit = S::Unit>> Entered<S, A> {
    /// Reads the policy in force, from the store for this request alone, and returns the caller judged under it. It is asked once the request is read whole.
    ///
    /// # Errors
    ///
    /// `busy` or `bug` where a store failed.
    pub(crate) async fn judged(self) -> Result<Judged<S, A>, Stop> {
        let Stores { board, access } = self.stores;
        let judging = judging(&board, &access, self.doing).await?;
        let caller = caller(self.signed_in, &judging);
        Ok(Judged {
            board,
            access,
            judging,
            organisation: self.organisation,
            caller,
        })
    }
}

/// Who calls, under the policy in force, with what each of the board's use cases takes first.
pub(crate) struct Judged<S, A> {
    /// The board's store.
    pub(crate) board: S,
    /// Access's store.
    pub(crate) access: A,
    /// What the policy in force says, by which the request is judged.
    pub(crate) judging: Judging,
    /// The caller's organisation.
    organisation: OrganisationId,
    /// The caller, in the role that the policy gives them.
    caller: Caller,
}

impl<S, A> Judged<S, A> {
    /// Returns the caller, as a use case takes them.
    pub(crate) const fn sender(&self) -> Sender<'_> {
        Sender {
            organisation: &self.organisation,
            caller: &self.caller,
        }
    }
}
