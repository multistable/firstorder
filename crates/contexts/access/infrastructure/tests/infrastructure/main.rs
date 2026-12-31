// SPDX-License-Identifier: Apache-2.0
//! Access's store on Postgres, held to its port's suite and to what only Postgres shows, of its shape, of its organisations, of its automations, of its grants, of the routes (of an installation) and of what signing in keeps, against the server that `cargo xtask verify` starts. Beside it, the issuer, held to its own port's suite against a stand-in on this machine.

#[cfg(test)]
mod apart;
#[cfg(test)]
mod automations;
#[cfg(test)]
mod browsers;
#[cfg(test)]
mod granted;
#[cfg(test)]
mod grants;
#[cfg(test)]
mod issuer;
#[cfg(test)]
mod organisations;
#[cfg(test)]
mod requests;
#[cfg(test)]
mod routes;
#[cfg(test)]
mod shape;
#[cfg(test)]
mod sign_in;
#[cfg(test)]
mod suite;
