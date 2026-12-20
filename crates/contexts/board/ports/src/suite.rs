// SPDX-License-Identifier: Apache-2.0
//! The suite that every store is held to, the same for each database. It drives no runtime and starts no thread: a store's tests hand it fresh stores and run what it returns.

use std::future::Future;

use crate::Store;

/// What a store's tests hand the suite.
pub trait Stores {
    /// The store under test.
    type Store: Store;

    /// Returns a store over a fresh, empty database.
    fn fresh(&self) -> impl Future<Output = Self::Store> + Send;
}
