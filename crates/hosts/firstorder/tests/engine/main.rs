// SPDX-License-Identifier: Apache-2.0
//! The engine's use cases, which run over two contexts' stores on one database: a test program of its own, apart from the built program's, so that the runner's allowance for a started program is the other's alone.

#[cfg(test)]
mod engine;
#[cfg(test)]
#[path = "../shared/policy.rs"]
mod policy;
#[cfg(test)]
#[path = "../shared/shaped.rs"]
mod shaped;
