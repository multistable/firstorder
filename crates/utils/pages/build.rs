// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's `crates/utils/ui-files/build.rs` at d1a5293, by The kinegraph Authors; adapted.
//! Picks the files that the crate embeds, and writes the table of them.
//!
//! They are those of the bundle, which is built outside Cargo into `ui/bundle/files/`. Where there is none, a debug build embeds one page that says so, and a release build fails: both give the commands that build it. What a bundle must hold is judged in `build/bundle.rs`, which the crate's tests read too.

#[path = "build/bundle.rs"]
mod bundle;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = embedded() {
        println!("cargo::error={error}");
    }
}

/// Writes the table of the files that the crate embeds to `files.rs`, in Cargo's folder for what a script writes.
///
/// # Errors
///
/// Where a release build finds no bundle, where the bundle is not whole ([`bundle::whole`]) or holds a file of no known type, and where a file is not read or written.
fn embedded() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    // Cargo runs a script that was compiled in another checkout, where the two share a `target/` or one is a copy of the other. So the script asks where it runs, and not where it was compiled. And the watched path goes through the crate's own folder: Cargo then sees that it is another checkout's, and runs the script again.
    let around = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("../../../ui/bundle");
    // The folder around the files is in the repository, so it is always there. While a path that it watches is missing, Cargo runs the script again at every build.
    println!("cargo::rerun-if-changed={}", around.display());
    let folder = around.join("files");
    let files = if folder.join("index.html").is_file() {
        let files = files(&folder)?;
        bundle::whole(&fs::read_to_string(folder.join("index.html"))?, &files)?;
        files
    } else if std::env::var("PROFILE")? == "release" {
        return Err(bundle::missing().into());
    } else {
        let folder = out.join("no-bundle");
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("index.html"), bundle::no_bundle())?;
        files(&folder)?
    };
    fs::write(out.join("files.rs"), bundle::table(&files)?)?;
    Ok(())
}

/// Returns every file under `folder`, in the order of their names: its path from there, and its place on the disk.
fn files(folder: &Path) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let mut places = Vec::new();
    walk(folder, &mut places)?;
    places.sort();
    let mut files = Vec::new();
    for place in places {
        let path = text(place.strip_prefix(folder)?)?.to_owned();
        files.push((path, text(&place)?.to_owned()));
    }
    Ok(files)
}

/// Returns `path` as text.
fn text(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("the path {} is no text", path.display()))
}

/// Adds every file under `folder`, at any depth, to `places`.
fn walk(folder: &Path, places: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let place = entry?.path();
        if place.is_dir() {
            walk(&place, places)?;
        } else {
            places.push(place);
        }
    }
    Ok(())
}
