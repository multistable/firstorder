// SPDX-License-Identifier: Apache-2.0
//! A store of objects in a folder of the machine's, each object a file whose path from the folder is its key.

use std::future::Future;
use std::path::Path;

use object_store::local::LocalFileSystem;

use crate::{Failure, Key, Mode, Objects, Put, Size, through};

/// A store of objects in a folder that exists, which keeps them past its process: a second store on the same folder reads what the first wrote. A delete removes the folders that it leaves empty, up to the store's own.
///
/// What a folder holds otherwise than memory: a key whose whole segment is another's key, as `log/a` is of `log/a/b`, cannot hold an object while the other does, since one name of the folder's is a file or a folder and not both; and the machine bounds a file's name and path, which a put that passes them answers with a [`Failure`].
#[derive(Debug)]
pub struct Folder {
    /// The library's store, rooted at the folder.
    store: LocalFileSystem,
}

impl Folder {
    /// Returns a store of the objects in the folder at `root`.
    ///
    /// # Errors
    ///
    /// A [`Failure`] where no folder is at `root`, or it cannot be read.
    pub fn at(root: &Path) -> Result<Self, Failure> {
        let store = LocalFileSystem::new_with_prefix(root).map_err(|error| Failure::of(&error))?;
        Ok(Self {
            store: store.with_automatic_cleanup(true),
        })
    }
}

impl Objects for Folder {
    fn put(
        &self,
        key: &Key,
        bytes: Vec<u8>,
        mode: Mode,
    ) -> impl Future<Output = Result<Put, Failure>> + Send {
        through::put(&self.store, key, bytes, mode)
    }

    fn get(&self, key: &Key) -> impl Future<Output = Result<Option<Vec<u8>>, Failure>> + Send {
        through::get(&self.store, key)
    }

    fn head(&self, key: &Key) -> impl Future<Output = Result<Option<Size>, Failure>> + Send {
        through::head(&self.store, key)
    }

    fn list(&self, prefix: &str) -> impl Future<Output = Result<Vec<Key>, Failure>> + Send {
        through::list(&self.store, prefix)
    }

    fn delete(&self, key: &Key) -> impl Future<Output = Result<(), Failure>> + Send {
        through::delete(&self.store, key)
    }
}
