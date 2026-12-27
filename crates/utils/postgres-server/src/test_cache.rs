// SPDX-License-Identifier: Apache-2.0
//! An empty cache folder of its own for each test, which the test reads by name and never names the machine to make.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use uuid::Uuid;

/// An empty cache folder of its own for one test, under the machine's folder for temporary files, named `firstorder-postgres-server-` and 32 hexadecimal digits, and removed with all that it holds when the value drops.
#[derive(Debug)]
pub struct TestCache {
    /// The folder's path.
    root: PathBuf,
}

impl TestCache {
    /// Makes a new empty cache folder.
    ///
    /// # Errors
    ///
    /// The machine's error where the folder cannot be made.
    pub fn new() -> io::Result<Self> {
        Self::at(std::env::temp_dir().join(format!(
            "firstorder-postgres-server-{}",
            Uuid::new_v4().simple()
        )))
    }

    /// Makes a new empty folder at `root`, where nothing stands.
    pub(crate) fn at(root: PathBuf) -> io::Result<Self> {
        fs::create_dir(&root)?;
        Ok(Self { root })
    }

    /// Returns the folder's path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// Writes `bytes` to the file at `name` inside the folder, over the file that stands there.
    ///
    /// # Errors
    ///
    /// The machine's error where the file cannot be written.
    pub fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        fs::write(self.root.join(name), bytes)
    }

    /// Returns what the file at `name` inside the folder holds, read through a link.
    ///
    /// # Errors
    ///
    /// The machine's error where no file stands there, or where it cannot be read.
    pub fn read(&self, name: &str) -> io::Result<Vec<u8>> {
        fs::read(self.root.join(name))
    }

    /// Returns the mode of the file at `name` inside the folder, as `0o644`.
    ///
    /// # Errors
    ///
    /// The machine's error where nothing stands there.
    pub fn mode(&self, name: &str) -> io::Result<u32> {
        Ok(fs::metadata(self.root.join(name))?.permissions().mode() & 0o7777)
    }

    /// Returns the name of each file and folder that stands in the folder itself, in the order of their bytes.
    ///
    /// # Errors
    ///
    /// The machine's error where the folder cannot be read.
    pub fn names(&self) -> io::Result<Vec<String>> {
        let mut names = fs::read_dir(&self.root)?
            .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<Vec<_>>>()?;
        names.sort();
        Ok(names)
    }
}

impl Drop for TestCache {
    fn drop(&mut self) {
        // A folder left behind is the machine's to clear, and no failure of the test's.
        let _ = fs::remove_dir_all(&self.root);
    }
}
