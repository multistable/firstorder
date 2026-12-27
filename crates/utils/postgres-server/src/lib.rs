// SPDX-License-Identifier: Apache-2.0
//! A Postgres server on a person's own machine, which decides nothing and knows no part of the program.
//!
//! It gets the server's programs, and starts none yet: the maker's archive of the build for a machine, fetched once, checked against what is pinned here, and unpacked into the cache folder that the caller gives.

mod archive;
mod builds;
mod failure;
mod fetch;
mod platform;
mod scratch;
#[cfg(feature = "testing")]
mod test_archive;
#[cfg(feature = "testing")]
mod test_cache;
#[cfg(feature = "testing")]
mod test_host;
mod unpack;

pub use archive::Archive;
pub use failure::NotUnpacked;
pub use platform::{NoBuild, Platform, Processor, System};
#[cfg(feature = "testing")]
pub use test_archive::{TestEntry, packed};
#[cfg(feature = "testing")]
pub use test_cache::TestCache;
#[cfg(feature = "testing")]
pub use test_host::{Answer, TestHost};
