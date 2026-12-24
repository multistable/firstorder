// SPDX-License-Identifier: Apache-2.0
//! A store of objects, each by its key, which decides nothing and knows no part of the program: put, which overwrites or creates only where the key is absent; get; head; list, in the order of the keys; and delete; in memory.
//!
//! No write replaces an object only where it is unchanged, so that whatever needs no more runs on every store alike: a folder of the machine's can create where absent and do no more.

mod failure;
mod key;
mod memory;
mod objects;
mod through;

pub use failure::Failure;
pub use key::{Key, NoKey};
pub use memory::Memory;
pub use objects::{Mode, Objects, Put, Size};
