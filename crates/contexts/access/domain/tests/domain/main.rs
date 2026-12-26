// SPDX-License-Identifier: Apache-2.0
//! Access's rules against the statements of `docs/spec/access.md`: a token's text and its hash, a person's address and the owners, the default roles and the relations against the list of permissions, the check of a permission and of a grant's giving and revoking, and a grant's line read into the grant that the check is handed.

#[cfg(test)]
mod checks;
#[cfg(test)]
mod gives;
#[cfg(test)]
mod grants;
#[cfg(test)]
mod people;
#[cfg(test)]
mod permissions;
#[cfg(test)]
mod properties;
#[cfg(test)]
mod roles;
#[cfg(test)]
mod sign_in_claims;
#[cfg(test)]
mod sign_in_requests;
#[cfg(test)]
mod tokens;
#[cfg(test)]
mod turns;
