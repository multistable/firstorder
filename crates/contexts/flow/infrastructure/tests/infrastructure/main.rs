// SPDX-License-Identifier: Apache-2.0
//! The flow's store on Postgres, held to its port's suite and to what only Postgres shows, against the server that `cargo xtask verify` starts.

#[cfg(test)]
mod apart;
#[cfg(test)]
mod attempts;
#[cfg(test)]
mod claims;
#[cfg(test)]
mod dropped;
#[cfg(test)]
mod empty;
#[cfg(test)]
mod granted;
#[cfg(test)]
mod locks;
#[cfg(test)]
mod numbers;
#[cfg(test)]
mod pools;
#[cfg(test)]
mod roles;
#[cfg(test)]
mod shape;
#[cfg(test)]
mod suite;
#[cfg(test)]
mod taken;
#[cfg(test)]
mod times;
