// SPDX-License-Identifier: Apache-2.0
//! A folder of one call's own, in which what is not whole yet stands.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use uuid::Uuid;

/// A folder of one call's own under a cache folder, on the same disk as the names that its files and folders are moved to, so that a move is one step. It is removed with what is left in it when the value drops; a call that is killed leaves it.
pub(crate) struct Scratch {
    /// The folder's path.
    path: PathBuf,
}

impl Scratch {
    /// Makes an empty one under `cache`, named `name`, a dot and 32 hexadecimal digits.
    pub(crate) fn new(cache: &Path, name: &str) -> io::Result<Self> {
        let path = cache.join(format!("{name}.{}", Uuid::new_v4().simple()));
        fs::create_dir(&path)?;
        Ok(Self { path })
    }

    /// Returns the folder's path.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // What cannot be removed is in no call's way, since no call takes its name.
        let _ = fs::remove_dir_all(&self.path);
    }
}
