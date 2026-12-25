// SPDX-License-Identifier: Apache-2.0
//! A store of objects in a folder of the machine's, each object a file whose path from the folder is its key.

use std::fs;
use std::path::Path;

use object_store::local::LocalFileSystem;

use crate::{Failure, Key, Mode, Objects, Put, Size, through};

/// A store of objects in a folder that exists, which keeps them past its process: a second store on the same folder reads what the first wrote. A delete removes the folders that it leaves empty, up to the store's own.
///
/// One name of a folder's is a file or a folder, and not both. Where a key's name is a folder, since other keys hold objects under it, as `log/a` where `log/a/b` holds one, a put of it fails, in the library's words, and never answers that the key holds an object; a get and a head answer `None`; and a delete is no failure. Under a key that holds an object, as `log/a/b` where `log/a` holds one, a put fails too; a get and a head answer `None`, and a delete is no failure. The machine's own limit on a path counts the folder's path as well as the key, and a put past it fails.
///
/// Where a key's name is neither a file nor a folder, as a link that another program put in the folder is, a get, a head and a put each fail, and a listing leaves the key out, so that no call follows the link past the folder. A link in a folder above the key's name, and one put there between the store's look and its read or write, is followed. The folder is its machine's own, and the store defends it against no other program that writes there.
///
/// A write that dies before its file is moved into place leaves that file, named for the key with `#` and a number. No call lists it, reads it or removes it, and while it stands, the folder that holds it is no object's name.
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
    /// A [`Failure`] where no folder is at `root`, as where nothing or a file is there, or it cannot be read.
    pub fn at(root: &Path) -> Result<Self, Failure> {
        if !fs::metadata(root).is_ok_and(|found| found.is_dir()) {
            return Err(Failure::said(format!(
                "no folder is at `{}`",
                root.display()
            )));
        }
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

    /// Whether the name of `key` in the folder is neither a file nor a folder, as a link is, read without following it.
    fn is_no_file(&self, key: &Key) -> bool {
        self.store
            .path_to_filesystem(&key.location())
            .ok()
            .and_then(|path| fs::symlink_metadata(path).ok())
            .is_some_and(|found| !found.is_file() && !found.is_dir())
    }

    /// Fails where the name of `key` in the folder is neither a file nor a folder, since a read or a write there would follow it.
    fn refuse_no_file(&self, key: &Key) -> Result<(), Failure> {
        if self.is_no_file(key) {
            return Err(Failure::said(format!(
                "the name of `{}` in the folder is neither a file nor a folder",
                key.as_str()
            )));
        }
        Ok(())
    }
}

impl Objects for Folder {
    async fn put(&self, key: &Key, bytes: Vec<u8>, mode: Mode) -> Result<Put, Failure> {
        self.refuse_no_file(key)?;
        match through::write(&self.store, key, bytes, mode).await {
            Ok(()) => Ok(Put::Written),
            Err(object_store::Error::AlreadyExists { .. }) if !self.is_a_folder(key) => {
                Ok(Put::Present)
            }
            Err(error) => Err(Failure::of(&error)),
        }
    }

    async fn get(&self, key: &Key) -> Result<Option<Vec<u8>>, Failure> {
        self.refuse_no_file(key)?;
        through::get(&self.store, key).await
    }

    async fn head(&self, key: &Key) -> Result<Option<Size>, Failure> {
        self.refuse_no_file(key)?;
        through::head(&self.store, key).await
    }

    async fn list(&self, prefix: &str) -> Result<Vec<Key>, Failure> {
        let mut keys = through::list(&self.store, prefix).await?;
        keys.retain(|key| !self.is_no_file(key));
        Ok(keys)
    }

    async fn delete(&self, key: &Key) -> Result<(), Failure> {
        match through::remove(&self.store, key).await {
            Ok(()) => Ok(()),
            Err(_) if self.is_a_folder(key) => Ok(()),
            Err(error) => Err(Failure::of(&error)),
        }
    }
}
