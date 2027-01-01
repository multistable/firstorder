// SPDX-License-Identifier: Apache-2.0
//! Access's application against its store on Postgres, on the server that `cargo xtask verify` starts: an organisation's making, the first token, a grant given and a grant revoked, with the log line of a refused check, the check of a command's caller, a member invited, signed in and unbound, a member invited with no caller to judge, an automation made, a browser signed in, a token's bearer, a token ended by its id, an installation (of an app) bound, and whose one is; and, on no store, whether whoever calls is the workload that is expected.

#[cfg(test)]
mod automations;
#[cfg(test)]
mod bearer;
#[cfg(test)]
mod browser;
/// What a logger writes, kept in a test's memory: one file, which every test that reads log lines reaches.
#[cfg(test)]
#[path = "../../../../../utils/pg/tests/shared/captured.rs"]
mod captured;
#[cfg(test)]
mod check;
#[cfg(test)]
mod first;
#[cfg(test)]
mod given;
#[cfg(test)]
mod grant;
#[cfg(test)]
mod installation;
#[cfg(test)]
mod logged;
#[cfg(test)]
mod organisation;
#[cfg(test)]
mod people;
#[cfg(test)]
mod permitted;
#[cfg(test)]
mod sign_in;
#[cfg(test)]
mod unjudged;
