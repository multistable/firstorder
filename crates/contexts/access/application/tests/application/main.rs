// SPDX-License-Identifier: Apache-2.0
//! Access's application against its store on Postgres, on the server that `cargo xtask verify` starts: an organisation's making, the first token, and a token's bearer.

#[cfg(test)]
mod bearer;
#[cfg(test)]
mod first;
#[cfg(test)]
mod given;
#[cfg(test)]
mod organisation;
