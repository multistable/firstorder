// SPDX-License-Identifier: Apache-2.0
//! A folder of an archive that is installed whole, with the program that stands in it: its files, and the one digest that holds them all, a row's `tree`.
//!
//! The digest is the SHA-256 of a text that says each file of the folder, at any depth, in the order of the bytes of their paths: `<mode> <SHA-256> <path>` and a zero byte, which no path holds, so that no two folders are said alike. The mode is in octal, with no zero before it, such as `755`; the path is from the folder, with `/` between its parts. So a file more, a file less, and one whose bytes, mode or name are others each give another digest. A folder that holds no file is not seen.

use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::sums;

/// The bits of a mode that say who may do what with a file, without those that say of what kind it is.
const MODE: u32 = 0o7777;

/// A file of the folder, as it stands on the disk.
pub(super) struct Held {
    /// Its path, from the folder.
    path: PathBuf,
    /// Its mode.
    mode: u32,
    /// The SHA-256 of its bytes.
    sum: String,
}

impl Held {
    /// Whether it is the file at `path`, from the folder, of the SHA-256 `sum`.
    pub(super) fn is(&self, path: &str, sum: &str) -> bool {
        self.path == Path::new(path) && self.sum == sum
    }
}

/// Returns the path of each file of `folder`, at any depth, in the order of their bytes, or why there is no such list: `folder` is itself no folder, as a link to one is not, or something there cannot be read, or is neither a file nor a folder, as a link is, whose bytes stand elsewhere.
fn files(folder: &Path) -> Result<Vec<PathBuf>, String> {
    // A file of `target/tools` that cannot be read is said in words of its own, since the caller puts them into another sentence.
    let unread =
        |at: &Path, error: &io::Error| format!("`{}` cannot be read: {error}", at.display());
    // `read_dir` follows a link, and would list files that stand elsewhere; and so does a path that ends in `/`, so the folder is named by its parts alone.
    let folder: PathBuf = folder.components().collect();
    let itself = fs::symlink_metadata(&folder).map_err(|error| unread(&folder, &error))?;
    if !itself.is_dir() {
        return Err(format!("`{}` is no folder", folder.display()));
    }
    let (mut folders, mut files, mut others) = (vec![folder], vec![], vec![]);
    while let Some(at) = folders.pop() {
        let unlisted = |error: io::Error| unread(&at, &error);
        for entry in fs::read_dir(&at).map_err(unlisted)? {
            let entry = entry.map_err(unlisted)?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|error| unread(&path, &error))?;
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                files.push(path);
            } else {
                others.push(path);
            }
        }
    }
    // A path's own order is by its parts, and puts `a/b` before `a-b`.
    files.sort_by(|one, other| one.as_os_str().as_bytes().cmp(other.as_os_str().as_bytes()));
    others.sort();
    others.first().map_or(Ok(files), |other| {
        Err(format!(
            "`{}` is neither a file nor a folder",
            other.display()
        ))
    })
}

/// Gives each file of `folder` the mode 755, where its owner may run it, and 644 where not: so the digest is the same whatever the machine takes from the mode of a new file.
pub(crate) fn settle(folder: &Path) -> Result<(), String> {
    for file in files(folder)? {
        let unset = |error: io::Error| format!("`{}` takes no mode: {error}", file.display());
        let mode = fs::metadata(&file).map_err(unset)?.permissions().mode();
        let settled = if mode & 0o100 == 0 { 0o644 } else { 0o755 };
        fs::set_permissions(&file, fs::Permissions::from_mode(settled)).map_err(unset)?;
    }
    Ok(())
}

/// Returns each file of `folder` as it stands there, in the order of the bytes of their paths, or why it cannot be read.
pub(super) fn held(folder: &Path) -> Result<Vec<Held>, String> {
    let files = files(folder)?;
    let sums = sums(&format!("`{}`", folder.display()), &files, b"")?;
    let held = files.into_iter().zip(sums).map(|(file, sum)| {
        let unread =
            |error: &dyn std::fmt::Display| format!("`{}` cannot be read: {error}", file.display());
        let mode = fs::metadata(&file).map_err(|error| unread(&error))?;
        let path = file.strip_prefix(folder).map_err(|error| unread(&error))?;
        Ok(Held {
            path: path.to_owned(),
            mode: mode.permissions().mode() & MODE,
            sum,
        })
    });
    held.collect()
}

/// Returns the one digest of a folder that holds `held`, in their order.
pub(super) fn digest(held: &[Held]) -> Result<String, String> {
    let mut said = Vec::new();
    for Held { path, mode, sum } in held {
        said.extend_from_slice(format!("{mode:o} {sum} ").as_bytes());
        said.extend_from_slice(path.as_os_str().as_bytes());
        said.push(0);
    }
    let what = "the list of a folder's files";
    let mut digest = sums(what, &[PathBuf::from("-")], &said)?;
    digest.pop().ok_or_else(|| format!("{what} has no SHA-256"))
}
