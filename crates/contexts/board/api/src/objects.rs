// SPDX-License-Identifier: Apache-2.0
//! The configured objects over HTTP: where the reads of each collection are mounted, and what each does once its path is read.
//!
//! A read of an object, or of a page of a collection, holds the token to the organisation that its path names, as every endpoint does, and then asks the board's use case, which asks access's check for the permission that the endpoint's row of the table declares: nothing of who may read is decided here. The reads are the same for every collection: one that is listed is one line of [`endpoints`].

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use board_application::{Collected, PageAsked, Store, access, list_objects, read_object};
use firstorder_http::{Asked, answered};
use wire::Page;
use wire::access::OrganisationId;
use wire::endpoints::{
    Address, BOARD_AT, BOARDS_AT, REPOSITORIES_AT, REPOSITORY_AT, SETTINGS_AT, TAG_AT, TAGS_AT,
};
use wire::object::{BoardSpec, Object, RepositorySpec, SettingsSpec};
use wire::policy::Tag;

use crate::Stores;
use crate::answer::Stop;
use crate::mounted::{Parts, entered, mounted};
use crate::read::listed;

/// Returns the objects' endpoints alone, with no answer of their own to any other path. `parts` is what each of the board's endpoints answers on.
pub(crate) fn endpoints<S, A, M>(parts: Parts<M>) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::SignIns<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let (settings, boards, tags) = (parts.clone(), parts.clone(), parts.clone());
    Router::new()
        .merge(mounted(
            SETTINGS_AT,
            |_| "settings",
            move |asked, org, request| {
                let id = SettingsSpec::id().to_string();
                one::<SettingsSpec, _, _>(settings, asked, (org, id), request)
            },
        ))
        .merge(collection::<BoardSpec, _, _, _>(
            boards,
            (BOARDS_AT, "boards"),
            (BOARD_AT, "board"),
        ))
        .merge(collection::<Tag, _, _, _>(
            tags,
            (TAGS_AT, "tags"),
            (TAG_AT, "tag"),
        ))
        .merge(collection::<RepositorySpec, _, _, _>(
            parts,
            (REPOSITORIES_AT, "repositories"),
            (REPOSITORY_AT, "repository"),
        ))
}

/// Returns the two reads of the collection `C`: the list of it, and the read of one of its objects, each at its address with the name of the command that its answer says.
fn collection<C, S, A, M>(
    parts: Parts<M>,
    list: (Address, &'static str),
    read: (Address, &'static str),
) -> Router
where
    C: Collected + 'static,
    S: Store + Send + Sync + 'static,
    A: access::SignIns<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let reading = parts.clone();
    mounted(
        list.0,
        move |_| list.1,
        move |asked, org, request| page::<C, _, _>(parts, asked, org, request),
    )
    .merge(mounted(
        read.0,
        move |_| read.1,
        move |asked, named, request| one::<C, _, _>(reading, asked, named, request),
    ))
}

/// Reads the object of the collection `C` that `id` names, of the organisation that `org` names, and returns the answer to what was `asked`.
async fn one<C: Collected, S: Store, A: access::SignIns<Unit = S::Unit>>(
    parts: Parts<impl Fn(&OrganisationId) -> Stores<S, A>>,
    asked: Asked,
    (org, id): (String, String),
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(&parts, &asked, &org, &head.headers).await?;
    let by = entered.judged().await?;
    let object: Object<C> =
        read_object(&by.board, &by.access, &by.judging, &by.sender(), &id).await?;
    Ok(answered(&asked, object)?)
}

/// Reads the page of the collection `C` that the query of `request` names, of the organisation that `org` names, and returns the answer to what was `asked`.
async fn page<C: Collected, S: Store, A: access::SignIns<Unit = S::Unit>>(
    parts: Parts<impl Fn(&OrganisationId) -> Stores<S, A>>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(&parts, &asked, &org, &head.headers).await?;
    let (after, limit) = listed(head.uri.query())?;
    let of = PageAsked { after, limit };
    let by = entered.judged().await?;
    let page: Page<Object<C>> =
        list_objects(&by.board, &by.access, &by.judging, &by.sender(), &of).await?;
    Ok(answered(&asked, page)?)
}
