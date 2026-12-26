// SPDX-License-Identifier: Apache-2.0
//! Access's application against its store on Postgres, on the server that `cargo xtask verify` starts: an organisation's making, the first token, a grant given and a grant revoked, with the log line of a refused check, and a token's bearer.

#[cfg(test)]
mod bearer;
#[cfg(test)]
mod check;
#[cfg(test)]
mod first;
#[cfg(test)]
mod given;
#[cfg(test)]
mod grant;
#[cfg(test)]
mod logged;
#[cfg(test)]
mod organisation;
#[cfg(test)]
mod people;
