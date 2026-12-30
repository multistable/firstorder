// SPDX-License-Identifier: Apache-2.0
//! The pool that a request's token is of, judged by access, so that the endpoints of a pool's calls reach access through the flow's use cases alone.

use access_application::{NoBearer, Store, Token, TokenType, token_at};
use wire::object::Id;

use crate::failure::Failure;

/// Returns the token of a pool's that a request shows as `shown`, where the organisation that its text names is `org`, the text that the request's address gives for its organisation; or why it signs no pool in. A laptop's token, or an automation's, is as unknown here as one that is none of ours. It asks no store.
///
/// # Errors
///
/// [`NoBearer::Unknown`] and [`NoBearer::Elsewhere`], as access's `token_at` says.
pub fn pool_token_at(org: &str, shown: Option<&str>) -> Result<Token, NoBearer> {
    token_at(org, shown, &[TokenType::Pool])
}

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
