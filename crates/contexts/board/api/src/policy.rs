// SPDX-License-Identifier: Apache-2.0
//! The policy in force over HTTP, whole: where the read of it is mounted, and what it does once its path is read, before its answer is written.
//!
//! Who may read it is the board's use case to decide, and nothing is decided here; and its files leave as the store keeps them, with none of them read here.

use axum::Router;
use axum::http::HeaderMap;
use board_application::{Doing, Sender, Store, access, caller, judging, whole_policy};
use wire::access::OrganisationId;
use wire::endpoints::POLICY_AT;
use wire::policy::PolicyWhole;
use wire::{Code, Open, Refusal};

use crate::answer::Stop;
use crate::objects::mounted;
use crate::{Stores, entered};

/// The fix of `not_permitted` here, true whichever of the four permissions is the missing one. The code's own fix sends its caller to whoever holds the one that the refusal names, and an `engineer`, who holds the first, is refused this read as well.
const NOT_PERMITTED: &str = "Leave it to a person whom the policy in force lists, in its people file, as an `owner`, or who holds `admin` at the organisation: this read asks four permissions and names the first that is missing, so that whoever holds that one alone is refused too. Once this caller is such an owner or admin, ask again.";

/// Returns the policy's endpoint alone, with no answer of its own to any other path. `stores` makes an organisation's stores, as [`endpoints`](crate::endpoints) says.
pub(crate) fn endpoints<S, A, M>(stores: M) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::Store<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    mounted(POLICY_AT, "policy", move |org, _, headers| {
        shown(stores, org, headers)
    })
}

/// Reads the policy in force, whole, of the organisation that `org` names.
async fn shown<S: Store, A: access::Store<Unit = S::Unit>>(
    stores: impl Fn(&OrganisationId) -> Stores<S, A>,
    org: String,
    headers: HeaderMap,
) -> Result<PolicyWhole, Stop> {
    let (signed_in, organisation, stores) = entered(stores, &org, &headers, Doing::Reading).await?;
    let judging = judging(&stores.board, &stores.access, Doing::Reading).await?;
    let sender = Sender {
        organisation: &organisation,
        caller: &caller(signed_in, &judging),
    };
    whole_policy(&stores.board, &stores.access, &judging, &sender)
        .await
        .map_err(stopped)
}

/// Returns `refusal`, of the read of the whole policy, with [`NOT_PERMITTED`] where its caller lacks a permission, and else with the fix that its code gives.
fn stopped(refusal: Box<Refusal>) -> Stop {
    let lacks = refusal.code() == Open::Known(Code::NotPermitted);
    Stop {
        refusal,
        fix: lacks.then(|| NOT_PERMITTED.to_owned()),
    }
}
