// SPDX-License-Identifier: Apache-2.0
//! The configured objects over HTTP: where the reads of each collection are mounted, and what each does once its path is read, before its answer is written.
//!
//! A read of an object, or of a page of a collection, holds the token to the organisation that its path names, as every endpoint does, and then asks the board's use case, which asks access's check for the permission that the endpoint's row of the table declares: nothing of who may read is decided here. The reads are the same for every collection: one that is listed is one line of [`endpoints`].

use std::future::Future;

use axum::Router;
use axum::extract::Path;
use axum::extract::rejection::PathRejection;
use axum::http::{HeaderMap, Method, Uri};
use axum::routing::on;
use board_application::{
    Collected, Doing, PageAsked, Sender, Store, access, caller, judging, list_objects, read_object,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use wire::Page;
use wire::access::OrganisationId;
use wire::endpoints::{Address, SETTINGS_AT, TAG_AT, TAGS_AT};
use wire::object::{Object, SettingsSpec};
use wire::policy::Tag;

use crate::answer::{Stop, answered, refused};
use crate::read::listed;
use crate::{Stores, entered, filter, unread, whole};

/// Returns the objects' endpoints alone, with no answer of their own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let settings = stores.clone();
    Router::new()
        .merge(mounted(SETTINGS_AT, "settings", move |org, _, headers| {
            let id = SettingsSpec::id().to_string();
            one::<SettingsSpec, _, _>(settings, (org, id), headers)
        }))
        .merge(collection::<Tag, _, _, _>(
            stores,
            (TAGS_AT, "tags"),
            (TAG_AT, "tag"),
        ))
}

/// Returns the two reads of the collection `C`: the list of it, and the read of one of its objects, each at its address with the name of the command that its answer says.
fn collection<C, S, A, M>(
    stores: M,
    list: (Address, &'static str),
    read: (Address, &'static str),
) -> Router
where
    C: Collected + 'static,
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let (reading, at) = (stores.clone(), list.0);
    mounted(at, list.1, move |org, uri, headers| {
        page::<C, _, _>(stores, at, org, uri, headers)
    })
    .merge(mounted(read.0, read.1, move |path, _, headers| {
        one::<C, _, _>(reading, path, headers)
    }))
}

/// Returns the read at `at` alone, of an object, of a page of a collection or of the whole policy, which answers as the command `command`: `work` is given the parts of the path that a caller fills, the request's address, which holds its query, and its headers, and runs to its end.
pub(crate) fn mounted<P, R, F, W>(at: Address, command: &'static str, work: W) -> Router
where
    P: DeserializeOwned + Send + 'static,
    R: Serialize + 'static,
    F: Future<Output = Result<R, Stop>> + Send + 'static,
    W: FnOnce(P, Uri, HeaderMap) -> F + Clone + Send + Sync + 'static,
{
    let read = move |path: Result<Path<P>, PathRejection>,
                     method: Method,
                     uri: Uri,
                     headers: HeaderMap| async move {
        match path {
            Ok(Path(path)) => {
                let work = work(path, uri, headers);
                let answer = async move {
                    match work.await {
                        Ok(result) => answered(command, result),
                        Err(stop) => refused(command, at.method, stop),
                    }
                };
                whole(command.to_owned(), at.method, answer).await
            }
            Err(_) => unread(&method, &uri),
        }
    };
    Router::new().route(at.path, on(filter(at.method), read))
}

/// Reads the object of the collection `C` that `id` names, of the organisation that `org` names.
async fn one<C: Collected, S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    (org, id): (String, String),
    headers: HeaderMap,
) -> Result<Object<C>, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Reading).await?;
    let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    Ok(read_object(&stores.board, &stores.access, &judging, &sender, &id).await?)
}

/// Reads the page of the collection `C` that the query of `uri` names, of the organisation that `org` names. The collection is listed at `at`.
async fn page<C: Collected, S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    at: Address,
    org: String,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Page<Object<C>>, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Reading).await?;
    let (after, limit) = listed(uri.query())?;
    let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    let asked = PageAsked { at, after, limit };
    Ok(list_objects(&stores.board, &stores.access, &judging, &sender, &asked).await?)
}
