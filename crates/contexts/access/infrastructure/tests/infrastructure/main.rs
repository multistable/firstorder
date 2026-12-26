// SPDX-License-Identifier: Apache-2.0
//! Access's store on Postgres, held to its port's suite and to what only Postgres shows, of its shape, of its organisations and of its grants, against the server that `cargo xtask verify` starts.

#[cfg(test)]
mod apart;
#[cfg(test)]
mod grants;
#[cfg(test)]
mod organisations;
#[cfg(test)]
mod shape;
#[cfg(test)]
mod suite;
