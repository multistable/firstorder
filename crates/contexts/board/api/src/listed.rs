// SPDX-License-Identifier: Apache-2.0
//! The list of an organisation's open cards over HTTP: where it is mounted, and what a read of it does once its path is read.
//!
//! It holds the token to the organisation that its path names, as every endpoint does, reads its query, and then asks the board's use case, which asks access's check which cards the caller reads: nothing of who is listed what is decided here.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use board_application::{Store, access, list_cards};
use firstorder_http::{Asked, answered};
use wire::access::OrganisationId;
use wire::endpoints::CARDS_AT;

use crate::Stores;
use crate::answer::Stop;
use crate::mounted::{entered, mounted};
use crate::read::cards;

/// Returns the endpoint of the list alone, with no answer of its own to any other path or method, a create at its own path among them. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    mounted(
        CARDS_AT,
        |_| "cards",
        move |asked, org, request| page(stores, asked, org, request),
    )
}

/// Reads the page of the open cards that the query of `request` names, of the organisation that `org` names, with the counts beside it, and returns the answer to what was `asked`.
async fn page<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(stores, &asked, &org, &head.headers).await?;
    let of = cards(head.uri.query())?;
    let by = entered.judged().await?;
    let page = list_cards(&by.board, &by.access, &by.judging, &by.sender(), &of).await?;
    Ok(answered(&asked, page)?)
}
