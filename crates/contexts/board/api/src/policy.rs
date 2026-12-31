// SPDX-License-Identifier: Apache-2.0
//! The policy in force over HTTP, whole: where the read of it is mounted, and what it does once its path is read.
//!
//! Who may read it is the board's use case to decide, and nothing is decided here; and its files leave as the store keeps them, with none of them read here.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use board_application::{Store, access, whole_policy};
use firstorder_http::{Asked, answered};
use wire::access::OrganisationId;
use wire::endpoints::POLICY_AT;
use wire::{Code, Refusal};

use crate::Stores;
use crate::answer::Stop;
use crate::mounted::{entered, mounted};

/// The fix of `not_permitted` here, true whichever of the four permissions is the missing one. The code's own fix sends its caller to whoever holds the one that the refusal names, and an `engineer`, who holds the first, is refused this read as well.
const NOT_PERMITTED: &str = "Leave it to a person whom the policy in force lists, in its people file, as an `owner`, or who holds `admin` at the organisation: this read asks four permissions and names the first that is missing, so that whoever holds that one alone is refused too. Once this caller is such an owner or admin, ask again.";

/// Returns the policy's endpoint alone, with no answer of its own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    mounted(
        POLICY_AT,
        |_| "policy",
        move |asked, org, request| shown(stores, asked, org, request),
    )
}

/// Reads the policy in force, whole, of the organisation that `org` names, and returns the answer to what was `asked`.
async fn shown<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(stores, &asked, &org, &head.headers).await?;
    let by = entered.judged().await?;
    let policy = whole_policy(&by.board, &by.access, &by.judging, &by.sender())
        .await
        .map_err(stopped)?;
    Ok(answered(&asked, policy)?)
}

/// Returns `refusal`, of the read of the whole policy, with [`NOT_PERMITTED`] where its caller lacks a permission, and else with the fix that its code gives.
fn stopped(refusal: Box<Refusal>) -> Stop {
    if refusal.code() == Code::NotPermitted {
        return firstorder_http::Stop::of(*refusal, NOT_PERMITTED).into();
    }
    refusal.into()
}
