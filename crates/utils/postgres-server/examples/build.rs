// SPDX-License-Identifier: Apache-2.0
//! Puts the build of Postgres for this machine in the cache folder of the program `firstorder`, where a run that may fetch nothing then finds it, and prints the build's folder.
//!
//! Run from anywhere in the repository:
//!
//! - `cargo run --locked --package firstorder-postgres-server --example build` fetches the archive where the cache folder holds none, checks it and unpacks it. It starts no program of the build.

use std::env;
use std::error::Error;
use std::io::Write as _;
use std::path::Path;

use firstorder_postgres_server::{Archive, Platform, cache_folder};

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that opens the example's output"
)]
fn main() -> Result<(), Box<dyn Error>> {
    let cache = cache_folder(
        "firstorder",
        env::consts::OS,
        env::var_os("XDG_CACHE_HOME").as_deref().map(Path::new),
        env::var_os("HOME").as_deref().map(Path::new),
    )
    .ok_or("The environment names no folder for a cache: set `HOME`.")?;
    let build = Archive::of(Platform::here()?).unpacked(&cache)?;
    writeln!(std::io::stdout(), "{}", build.display())?;
    Ok(())
}
