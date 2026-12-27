// SPDX-License-Identifier: Apache-2.0
//! The Postgres of a person's own machine, started from a build that its maker published: what only a run of that build shows of its arguments, its messages and its end. It is a test program of its own, which `cargo xtask verify` runs only where `FIRSTORDER_TEST_POSTGRES_SERVER` is set, since it starts programs that somebody else compiled. No test fetches the build: each fails where the cache folder holds none, and names the command that puts it there.

#[cfg(test)]
mod killed;
#[cfg(test)]
mod place;
#[cfg(test)]
mod server;
#[cfg(test)]
#[path = "../shared/shaped.rs"]
mod shaped;
