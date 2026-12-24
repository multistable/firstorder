// SPDX-License-Identifier: Apache-2.0
//! A store of objects in memory, for a test and for whatever keeps nothing past its process.

use std::future::Future;

use object_store::memory::InMemory;

use crate::{Failure, Key, Mode, Objects, Put, Size, through};

/// A store of objects in memory, empty when it is made, and gone with it.
#[derive(Debug, Default)]
pub struct Memory {
    /// The library's store in memory.
    store: InMemory,
}

impl Memory {
    /// Returns an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Objects for Memory {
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
