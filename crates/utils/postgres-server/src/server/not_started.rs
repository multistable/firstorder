// SPDX-License-Identifier: Apache-2.0
//! Why a server was not started.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::{Path, PathBuf};

use crate::failure::{NotUnpacked, said};
use crate::platform::NoBuild;

/// Why a server was not started, from a closed set. Each case has a next step of its own, which is the caller's to give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotStarted {
    /// This program runs as root, as which Postgres refuses to run.
    Root,
    /// No build is made for this machine.
    NoBuild(NoBuild),
    /// The build's archive was not unpacked.
    NotUnpacked(NotUnpacked),
    /// The path of the socket folder is not one that a socket's address can hold.
    SocketFolder {
        /// The socket folder.
        folder: PathBuf,
        /// The most bytes that its path may have on this machine.
        longest: usize,
    },
    /// Another major version of Postgres wrote the data folder, which is left as it was.
    AnotherMajor {
        /// The data folder.
        folder: PathBuf,
        /// The major version that wrote it, as it says.
        written: String,
        /// The major version that this program pins.
        pinned: String,
    },
    /// Another caller uses the data folder, or something that a killed one left has not ended yet.
    InUse {
        /// The data folder.
        folder: PathBuf,
    },
    /// The machine did not let the data folder or the socket folder be read or written.
    Folder {
        /// The folder.
        folder: PathBuf,
        /// What the machine said of it.
        why: String,
    },
    /// The build stands, and could not be run here, or is not the pinned version. The build may be whole: the machine may be at a limit of its own, as of open files or of processes.
    NotRun {
        /// The build's folder. Where it is broken, the kept archive is unpacked again once the folder is removed.
        folder: PathBuf,
        /// What was seen of it.
        why: String,
    },
    /// A program of the build started, and ended before its work was done.
    Ended {
        /// The program: `initdb`, which makes a cluster, or `postgres`, the server.
        program: &'static str,
        /// How it ended.
        status: String,
        /// The last lines that it said, 20 at most.
        words: String,
    },
}

impl NotStarted {
    /// Returns the failure of a read or a write in the folder `folder`.
    pub(crate) fn folder(folder: &Path, error: &io::Error) -> Self {
        Self::Folder {
            folder: folder.to_owned(),
            why: said(error),
        }
    }
}

impl Display for NotStarted {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root => {
                formatter.write_str("Postgres does not run as root, and this program runs as root.")
            }
            Self::NoBuild(why) => why.fmt(formatter),
            Self::NotUnpacked(why) => why.fmt(formatter),
            Self::SocketFolder { folder, longest } => write!(
                formatter,
                "The folder `{}` cannot hold the socket of Postgres: its path must start at the root, hold ASCII letters, digits, `.`, `-`, `_` and `/` alone, and have at most {longest} bytes.",
                folder.display()
            ),
            Self::AnotherMajor {
                folder,
                written,
                pinned,
            } => write!(
                formatter,
                "The data folder `{}` was written by version {written} of Postgres, and this program runs version {pinned}. The folder is left as it was.",
                folder.display()
            ),
            Self::InUse { folder } => write!(
                formatter,
                "The data folder `{}` is in use: another program runs its Postgres, or what one that was killed left there has not ended yet.",
                folder.display()
            ),
            Self::Folder { folder, why } => write!(
                formatter,
                "The folder `{}` could not be used: {why}.",
                folder.display()
            ),
            Self::NotRun { folder, why } => write!(
                formatter,
                "The build of Postgres in `{}` could not be run here: {why}.",
                folder.display()
            ),
            Self::Ended {
                program,
                status,
                words,
            } => write!(
                formatter,
                "The program `{program}` of Postgres ended with {status} before its work was done. Its last words: {words:?}."
            ),
        }
    }
}

impl Error for NotStarted {}
