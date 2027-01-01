// SPDX-License-Identifier: Apache-2.0
//! Access's rules against the statements of `docs/spec/access.md`: a token's text and its hash; a person's address and the owners; the default roles and the relations against the list of permissions; what each kind of session declares; the check of a permission, of a turn's among them, and of a grant's giving and revoking; a grant's line read into the grant that the check is handed; the judgements of who is signed in, from the request to sign in to the member's binding and their browser's sign-in, and the opening by which `up` signs in the person who runs it; and that of a workload's identity token.

#[cfg(test)]
mod checks;
#[cfg(test)]
mod closed;
#[cfg(test)]
mod gives;
#[cfg(test)]
mod grants;
#[cfg(test)]
mod kinds;
#[cfg(test)]
mod people;
#[cfg(test)]
mod permissions;
#[cfg(test)]
mod properties;
#[cfg(test)]
mod roles;
#[cfg(test)]
mod sign_in_bindings;
#[cfg(test)]
mod sign_in_claims;
#[cfg(test)]
mod sign_in_requests;
#[cfg(test)]
mod tokens;
#[cfg(test)]
mod turns;
