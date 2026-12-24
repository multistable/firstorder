// SPDX-License-Identifier: Apache-2.0
//! What every store of objects answers: five calls, each object by its key.

use std::future::Future;

use crate::{Failure, Key};

/// A store of objects: it puts, gets, heads, lists and deletes objects (of a store), each by its key (of an object).
///
/// A put overwrites, or creates only where the key holds no object. No write replaces an object only where it is unchanged: every store can create where absent, and a folder can do no more, so code that needs no more runs on each store alike. A lost race is an answer: a create that finds the key taken says so and changes nothing. What is absent is an answer too. Only what the store could not do is a [`Failure`].
pub trait Objects {
    /// Writes `bytes` whole under `key`, as `mode` says, and answers whether it wrote them.
    ///
    /// # Errors
    ///
    /// [`Failure`] where the store did not do what it was asked.
    fn put(
        &self,
        key: &Key,
        bytes: Vec<u8>,
        mode: Mode,
    ) -> impl Future<Output = Result<Put, Failure>> + Send;

    /// Returns the object that `key` holds, whole, or `None` where it holds none.
    ///
    /// # Errors
    ///
    /// [`Failure`] where the store did not do what it was asked.
    fn get(&self, key: &Key) -> impl Future<Output = Result<Option<Vec<u8>>, Failure>> + Send;

    /// Returns the size of the object that `key` holds, or `None` where it holds none.
    ///
    /// # Errors
    ///
    /// [`Failure`] where the store did not do what it was asked.
    fn head(&self, key: &Key) -> impl Future<Output = Result<Option<Size>, Failure>> + Send;

    /// Returns every key whose text begins with `prefix`, in the order of their bytes, the least first. The prefix is text, and may end inside a segment: `turns/a-` finds `turns/a-1/record.json`. A text that holds `/` where no key could still finds none.
    ///
    /// # Errors
    ///
    /// [`Failure`] where the store did not do what it was asked.
    fn list(&self, prefix: &str) -> impl Future<Output = Result<Vec<Key>, Failure>> + Send;

    /// Leaves `key` holding no object. A key that held none is no failure, and the answer is the same, since a bucket answers the same either way.
    ///
    /// # Errors
    ///
    /// [`Failure`] where the store did not do what it was asked.
    fn delete(&self, key: &Key) -> impl Future<Output = Result<(), Failure>> + Send;
}

/// How a put writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// It replaces the object that the key holds, if it holds one.
    Overwrite,
    /// It writes only where the key holds no object, and changes nothing where it holds one. Of two creates of one key at once, one writes.
    Create,
}

/// What a put did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Put {
    /// The bytes are the object that the key holds.
    Written,
    /// A create found that the key held an object already, and changed nothing.
    Present,
}

/// The size of an object, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Size(u64);

impl Size {
    /// Returns the size given in bytes.
    #[must_use]
    pub const fn of(bytes: u64) -> Self {
        Self(bytes)
    }

    /// Returns the number of bytes.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }
}
