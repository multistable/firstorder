// SPDX-License-Identifier: Apache-2.0
//! The catalogue check, which reads from Postgres's catalogue whether a role that a row rule is to bind may pass it by, and whether the database's own tables, views, functions, domains, rewrite rules and triggers keep each key's rows apart.

mod across;
mod calls;
mod compared;
mod depends;
mod gap;
mod keys;
mod objects;
mod policies;
mod sets;
mod standing;
mod tables;

pub use across::Across;
pub use gap::Gap;
pub use keys::{keyed, keyed_across};
pub use standing::{Flaw, catalogue};
