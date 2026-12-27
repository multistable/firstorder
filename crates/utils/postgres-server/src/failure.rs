// SPDX-License-Identifier: Apache-2.0
//! Why a build of Postgres does not stand unpacked in a cache folder.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::{Path, PathBuf};

/// Why an archive was not unpacked. In each case the cache folder holds no folder of the build, and no archive that does not fit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotUnpacked {
    /// Nothing answered with the archive at its address, or the answer ended before its end.
    NotFetched {
        /// Where it was asked for.
        address: String,
        /// Why, in this crate's own words. Where the environment names a proxy, they hold nothing of its address, which may hold a name and a password.
        why: String,
    },
    /// What was fetched is not of the pinned size.
    AnotherSize {
        /// Where it was fetched.
        address: String,
        /// The pinned size in bytes.
        pinned: u64,
    },
    /// What was fetched is of the pinned size, and not of the pinned digest.
    AnotherDigest {
        /// Where it was fetched.
        address: String,
        /// The pinned SHA-256.
        pinned: String,
        /// The SHA-256 of what was fetched.
        found: String,
    },
    /// The archive fits what is pinned, and does not read as one.
    Unread {
        /// Where it is fetched.
        address: String,
        /// What its reader said of it.
        why: String,
    },
    /// The archive holds an entry that could leave the archive's own folder, or that is no file, folder or link.
    Stray {
        /// Where it is fetched.
        address: String,
        /// The entry's path in the archive.
        entry: String,
    },
    /// The machine did not let the cache folder be read or written.
    Cache {
        /// The cache folder.
        folder: PathBuf,
        /// What the machine said of it.
        why: String,
    },
}

impl NotUnpacked {
    /// Returns the failure of a read or a write in the cache folder `folder`.
    pub(crate) fn cache(folder: &Path, error: &io::Error) -> Self {
        Self::Cache {
            folder: folder.to_owned(),
            why: said(error),
        }
    }

    /// Returns the failure to read the archive fetched at `address`.
    pub(crate) fn unread(address: &str, error: &io::Error) -> Self {
        Self::Unread {
            address: address.to_owned(),
            why: said(error),
        }
    }
}

/// Returns what `error` says, and then what each error under it says, since the reader of an archive names the file in the first and the cause in the next.
fn said(error: &io::Error) -> String {
    let mut words = error.to_string();
    let mut under = error.source();
    while let Some(cause) = under {
        words = format!("{words}: {cause}");
        under = cause.source();
    }
    words
}

impl Display for NotUnpacked {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFetched { address, why } => write!(
                formatter,
                "The archive of Postgres at `{address}` was not fetched: {why}."
            ),
            Self::AnotherSize { address, pinned } => write!(
                formatter,
                "What `{address}` gave was refused: it is not the {pinned} bytes that this program pins."
            ),
            Self::AnotherDigest {
                address,
                pinned,
                found,
            } => write!(
                formatter,
                "What `{address}` gave was refused: its SHA-256 is `{found}`, and this program pins `{pinned}`."
            ),
            Self::Unread { address, why } => write!(
                formatter,
                "The archive of Postgres from `{address}` does not read: {why}."
            ),
            Self::Stray { address, entry } => write!(
                formatter,
                "The archive of Postgres from `{address}` was refused: its entry {entry:?} is no file, folder or link that stays in the archive's own folder."
            ),
            Self::Cache { folder, why } => write!(
                formatter,
                "The cache folder `{}` could not be used: {why}.",
                folder.display()
            ),
        }
    }
}

impl Error for NotUnpacked {}
