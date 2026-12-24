// SPDX-License-Identifier: Apache-2.0
//! A store of objects in a folder of the machine's, each object a file whose path from the folder is its key.

use std::future::Future;
use std::path::Path;

use object_store::local::LocalFileSystem;

use crate::{Failure, Key, Mode, Objects, Put, Size, through};

/// A store of objects in a folder that exists, which keeps them past its process: a second store on the same folder reads what the first wrote. A delete removes the folders that it leaves empty, up to the store's own.
///
/// One name of a folder's is a file or a folder, and not both. Where a key's name is a folder, since other keys hold objects under it, as `log/a` where `log/a/b` holds one, a put of it fails, in the library's words, and never answers that the key holds an object; a get and a head answer `None`; and a delete is no failure. A put under a key that holds an object, as `log/a/b` where `log/a` holds one, fails too. The machine's own limit on a path counts the folder's path as well as the key, and a put past it fails.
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

    /// Whether the name of `key` in the folder is a folder, and so holds no object of its own. A delete removes the folders that it leaves empty, so one that stands holds other keys' objects.
    fn is_a_folder(&self, key: &Key) -> bool {
        self.store
            .path_to_filesystem(&key.location())
            .is_ok_and(|path| path.is_dir())
    }
}

impl Objects for Folder {
    fn put(
        &self,
        key: &Key,
        bytes: Vec<u8>,
        mode: Mode,
    ) -> impl Future<Output = Result<Put, Failure>> + Send {
        async move {
            match through::write(&self.store, key, bytes, mode).await {
                Ok(()) => Ok(Put::Written),
                Err(object_store::Error::AlreadyExists { .. }) if !self.is_a_folder(key) => {
                    Ok(Put::Present)
                }
                Err(error) => Err(Failure::of(&error)),
            }
        }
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
        async move {
            match through::remove(&self.store, key).await {
                Ok(()) => Ok(()),
                Err(_) if self.is_a_folder(key) => Ok(()),
                Err(error) => Err(Failure::of(&error)),
            }
        }
    }
}
