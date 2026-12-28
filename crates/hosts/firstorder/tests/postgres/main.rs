// SPDX-License-Identifier: Apache-2.0
//! The Postgres of a person's own machine, started from a build that its maker published: what only a run of that build shows of its arguments, its messages and its end, and a person's first run of the built program on it. It is a test program of its own, since it starts programs that somebody else compiled: `cargo xtask verify` runs its tests only where `FIRSTORDER_TEST_POSTGRES_SERVER` is `yes`, and by any other command each fails where it is not. That they do is what the tests of `unasked` hold, which alone start no server, and which every run of the crate's tests takes. No test fetches the build: each fails where the cache folder holds none, and names the command that puts it there.

#[cfg(test)]
mod first_run;
#[cfg(test)]
mod killed;
#[cfg(test)]
mod nouns;
#[cfg(test)]
mod place;
#[cfg(test)]
mod server;
#[cfg(test)]
#[path = "../shared/shaped.rs"]
mod shaped;
#[cfg(test)]
mod unasked;
