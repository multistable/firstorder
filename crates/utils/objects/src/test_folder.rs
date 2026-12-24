// SPDX-License-Identifier: Apache-2.0
//! An empty folder of its own for each test, which the test reaches as a store and never names the machine to make.

use std::io;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::{Failure, Folder};

/// An empty folder of its own for one test, under the machine's folder for temporary files, named `firstorder-objects-` and 32 hexadecimal digits, and removed with all that it holds when the value drops.
#[derive(Debug)]
pub struct TestFolder {
    /// The folder's path.
    root: PathBuf,
}

impl TestFolder {
    /// Makes a new empty folder.
    ///
    /// # Errors
    ///
    /// The machine's error where the folder cannot be made.
    pub fn new() -> io::Result<Self> {
        let root =
            std::env::temp_dir().join(format!("firstorder-objects-{}", Uuid::new_v4().simple()));
        std::fs::create_dir(&root)?;
        Ok(Self { root })
    }

    /// Returns the folder's path, for a second store on it, or for a path inside it.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// Writes `bytes` to a file at `name` inside the folder, as another program would, with no store's call, and returns its path.
    ///
    /// # Errors
    ///
    /// The machine's error where the file cannot be written.
    pub fn file(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.root.join(name);
        std::fs::write(&path, bytes)?;
        Ok(path)
    }

    /// Puts a symbolic link at `name` inside the folder, which leads to `target`, as another program would.
    ///
    /// # Errors
    ///
    /// The machine's error where the link cannot be made.
    pub fn link(&self, name: &str, target: &Path) -> io::Result<()> {
        std::os::unix::fs::symlink(target, self.root.join(name))
    }

    /// Returns a store of the objects in the folder.
    ///
    /// # Errors
    ///
    /// A [`Failure`] where the folder cannot be read.
    pub fn store(&self) -> Result<Folder, Failure> {
        Folder::at(&self.root)
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        // A folder left behind is the machine's to clear, and no failure of the test's.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
