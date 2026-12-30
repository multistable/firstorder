// SPDX-License-Identifier: Apache-2.0
//! The list of an organisation's open cards over HTTP: where it is mounted, and what a read of it does once its path is read.
//!
//! It holds the token to the organisation that its path names, as every endpoint does, reads its query, and then asks the board's use case, which asks access's check which cards the caller reads: nothing of who is listed what is decided here.

use axum::Router;
use axum::http::{HeaderMap, Uri};
use board_application::{Doing, Sender, Store, access, caller, judging, list_cards};
use wire::access::OrganisationId;
use wire::board::CardsPage;
use wire::endpoints::CARDS_AT;

use crate::answer::Stop;
use crate::objects::mounted;
use crate::read::cards;
use crate::{Stores, entered};

/// Returns the endpoint of the list alone, with no answer of its own to any other path or method, a create at its own path among them. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    mounted(CARDS_AT, "cards", move |org, uri, headers| {
        page(stores, org, uri, headers)
    })
}

/// Reads the page of the open cards that the query of `uri` names, of the organisation that `org` names, with the counts beside it.
async fn page<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    uri: Uri,
    headers: HeaderMap,
) -> Result<CardsPage, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Reading).await?;
    let asked = cards(uri.query())?;
    let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    Ok(list_cards(&stores.board, &stores.access, &judging, &sender, &asked).await?)
}
