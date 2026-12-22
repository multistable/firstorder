// SPDX-License-Identifier: Apache-2.0
//! Access's application against its store on Postgres, on the server that `cargo xtask verify` starts: the first token, and a token's bearer.

#[cfg(test)]
mod bearer;
#[cfg(test)]
mod first;
