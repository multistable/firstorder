// SPDX-License-Identifier: Apache-2.0
//! The pool that a request's token is of, judged by access, so that the endpoints of a pool's calls reach access through the flow's use cases alone.

use access_application::{NoBearer, Store, Token};
use wire::object::Id;

use crate::failure::Failure;

/// Returns the pool whose live token `token` is, as `access` keeps it, or why it signs no pool in, as access's `pool_of` says.
///
/// # Errors
///
/// [`Failure::Access`] where access's store fails.
pub(super) async fn pool_of<A: Store>(
    access: &A,
    token: &Token,
) -> Result<Result<Id, NoBearer>, Failure> {
    access_application::pool_of(access, token)
        .await
        .map_err(Failure::Access)
}
