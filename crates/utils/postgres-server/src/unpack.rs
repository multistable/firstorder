// SPDX-License-Identifier: Apache-2.0
//! What an archive holds, judged whole before any of it is written, and its unpacking.

use std::io::{self, Read};
use std::path::{Component, Path};

use flate2::read::GzDecoder;
use tar::Entry;

/// Returns the path of the first entry of the archive `bytes` that does not stay in the folder `name`, or `None` where each does. The library that unpacks leaves some such entries out without a word and writes the others, and writes a link wherever it leads, so this crate judges each itself.
///
/// # Errors
///
/// What the archive's reader says, where it does not read to its end.
pub(crate) fn stray(bytes: &[u8], name: &str) -> io::Result<Option<String>> {
    let mut archive = tar::Archive::new(GzDecoder::new(bytes));
    for entry in archive.entries()? {
        let entry = entry?;
        if !stays(&entry, name)? {
            return Ok(Some(
                String::from_utf8_lossy(&entry.path_bytes()).into_owned(),
            ));
        }
    }
    Ok(None)
}

/// Returns whether `entry` is a file, a folder or a link that stays in the folder `name`: its path is under it, of plain names alone; a symbolic link leads to a path of plain names alone, so to no place above the link's own folder; a hard link's file is under `name` as its own path is; and `name` itself is a folder.
fn stays<R: Read>(entry: &Entry<'_, R>, name: &str) -> io::Result<bool> {
    let kind = entry.header().entry_type();
    let path = entry.path()?;
    if !under(&path, name) {
        return Ok(false);
    }
    if path == Path::new(name) {
        return Ok(kind.is_dir());
    }
    if kind.is_file() || kind.is_dir() {
        return Ok(true);
    }
    let Some(target) = entry.link_name()? else {
        return Ok(false);
    };
    Ok((kind.is_symlink() && plain(&target)) || (kind.is_hard_link() && under(&target, name)))
}

/// Returns whether `path` is `name` or stands under it, by plain names alone.
fn under(path: &Path, name: &str) -> bool {
    plain(path) && path.starts_with(name)
}

/// Returns whether each part of `path` is a name, so that it holds no `..` and no root.
fn plain(path: &Path) -> bool {
    path.components().all(|part| match part {
        Component::Normal(_) => true,
        Component::Prefix(_) | Component::RootDir | Component::CurDir | Component::ParentDir => {
            false
        }
    })
}

/// Unpacks the archive `bytes`, of which no entry is stray, into `folder`. A file keeps whether it can be run, and no bit that would run it as another user.
///
/// # Errors
///
/// The machine's error where an entry cannot be written.
pub(crate) fn unpack(bytes: &[u8], folder: &Path) -> io::Result<()> {
    tar::Archive::new(GzDecoder::new(bytes)).unpack(folder)
}
