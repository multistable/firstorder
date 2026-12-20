// SPDX-License-Identifier: Apache-2.0
//! Who acts on what keeps a change from merging.

/// Who must act before what was found keeps the change from merging no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhoActs {
    /// Nobody: it waits for the forge to say more.
    Nobody,
    /// The account that opened the pull, or the pulls, that it is said of.
    Author,
    /// The account that opened the thread that it is said of.
    Opener,
    /// A person who may write to the repository.
    Person,
}
