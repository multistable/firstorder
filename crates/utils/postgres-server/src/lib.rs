// SPDX-License-Identifier: Apache-2.0
//! A Postgres server on a person's own machine, which decides nothing and knows no part of the program.
//!
//! It gets the server's programs: the maker's archive of the build for a machine, fetched once, checked against what is pinned here, and unpacked into the cache folder that the caller gives. It starts the server as a child process, on a socket alone, over the data folder that the caller gives, and ends it when the [`Server`] drops.

mod archive;
mod builds;
mod failure;
mod fetch;
mod folders;
mod platform;
mod scratch;
mod server;
#[cfg(feature = "testing")]
mod test_archive;
#[cfg(feature = "testing")]
mod test_cache;
#[cfg(feature = "testing")]
mod test_folders;
#[cfg(feature = "testing")]
mod test_host;
mod unpack;

pub use archive::Archive;
pub use failure::NotUnpacked;
pub use folders::{Folders, cache_folder};
pub use platform::{NoBuild, Platform, Processor, System};
pub use server::{NotStarted, Server};
#[cfg(feature = "testing")]
pub use test_archive::{TestEntry, packed};
#[cfg(feature = "testing")]
pub use test_cache::TestCache;
#[cfg(feature = "testing")]
pub use test_folders::{Leftover, TestFolders};
#[cfg(feature = "testing")]
pub use test_host::{Answer, TestHost};
