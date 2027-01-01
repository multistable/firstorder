// SPDX-License-Identifier: Apache-2.0
//! Access's store on Postgres, held to its port's suite and to what only Postgres shows, of its shape, of its organisations, of its automations, of its grants, of a consent and the installation (of an app) that it binds, of the routes (of an installation), of what signing in keeps and of what a caller is told of themselves, against the server that `cargo xtask verify` starts. Beside it, the issuer, held to its own port's suite against a stand-in on this machine.

#[cfg(test)]
mod apart;
#[cfg(test)]
mod automations;
#[cfg(test)]
mod browsers;
#[cfg(test)]
mod callers;
#[cfg(test)]
mod granted;
#[cfg(test)]
mod grants;
#[cfg(test)]
mod installations;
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
