// SPDX-License-Identifier: Apache-2.0
//! A file whose rights matter, read: it is opened, judged by what it is, by who owns it and by its rights, and only then read, by one function, [`Others::read`], so that each such file that the program is given is judged alike. What one holds, and how one is mended, whoever asks for it says; a refusal says nothing of what a file holds, nor the name that it was given where no file was opened by it, since that may be the secret itself, given in its file's place.

use std::fs::File;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use cli::Refused;
use nix::unistd::geteuid;
use serde_json::Value;

/// The user `root`, who may read and write every file, whatever its rights say.
const ROOT: u32 = 0;

/// What others than its owner may do with a file, as what it holds has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Others {
    /// Nothing, since it holds a secret; but the group of a file of root's may read it, as a cluster hands a secret to a program that is not root.
    Nothing,
    /// Read it, since what it holds is public.
    Read,
}

/// Why a file that was opened is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unfit {
    /// It is no file: it is a folder, a pipe or a device.
    NoFile,
    /// It is the file of another user than the one who runs the program, who is not root.
    Anothers,
    /// It is of the user who runs the program, and others have a right over it that they may not have.
    Shared,
    /// It is root's, who does not run the program, and others have a right over it that they may not have.
    SharedByRoot,
}

/// Why a path gave nothing.
#[derive(Debug)]
pub(crate) enum Unread {
    /// The system opened no file by it, or did not read the one that it opened, and says why.
    Closed(io::Error),
    /// A file was opened by it, and none of it was read.
    Unfit(Unfit),
}

impl Others {
    /// Returns why a program that the user `user` runs does not read a file with the rights `mode`, of the user `owner`, and nothing where it reads it. Whoever owns a file reads and writes it as they like, so that is the program's user or root alone. Then nobody else may write it, and, where others may do nothing with it, read it, but the group of a file of root's.
    pub(crate) const fn unfit(self, mode: u32, owner: u32, user: u32) -> Option<Unfit> {
        if owner != user && owner != ROOT {
            return Some(Unfit::Anothers);
        }
        let barred = match self {
            Self::Nothing if owner == ROOT => 0o037,
            Self::Nothing => 0o077,
            Self::Read => 0o022,
        };
        if mode & barred == 0 {
            None
        } else if owner == user {
            Some(Unfit::Shared)
        } else {
            Some(Unfit::SharedByRoot)
        }
    }

    /// Reads the file `path` whole, where it is one, and [`Self::unfit`] says nothing against it. Both are asked of the file that was opened, so that no other that takes its name meanwhile is read by them.
    ///
    /// # Errors
    ///
    /// [`Unread::Closed`] where the system does not open or read it, and [`Unread::Unfit`] where it is no file, is another user's, or gives others a right that they may not have.
    pub(crate) fn read(self, path: &Path) -> Result<Vec<u8>, Unread> {
        let mut file = File::open(path).map_err(Unread::Closed)?;
        let about = file.metadata().map_err(Unread::Closed)?;
        if !about.is_file() {
            return Err(Unread::Unfit(Unfit::NoFile));
        }
        if let Some(why) = self.unfit(about.mode(), about.uid(), geteuid().as_raw()) {
            return Err(Unread::Unfit(why));
        }
        let mut held = Vec::new();
        file.read_to_end(&mut held).map_err(Unread::Closed)?;
        Ok(held)
    }

    /// Returns what is wrong with a file that is not read for `why`, as a refusal says it after the file's name.
    pub(crate) const fn says(self, why: Unfit) -> &'static str {
        match (self, why) {
            (_, Unfit::NoFile) => "is a folder, a pipe or a device, and no file",
            (_, Unfit::Anothers) => {
                "is another user's: neither the user who runs this program nor root owns it"
            }
            (Self::Nothing, Unfit::Shared) => "may be read or written by others than its owner",
            (Self::Nothing, Unfit::SharedByRoot) => {
                "may be read or written by others than root and a group that reads it"
            }
            (Self::Read, Unfit::Shared | Unfit::SharedByRoot) => {
                "may be written by others than its owner"
            }
        }
    }
}

/// Returns `text`, what the file of a secret holds, without the end of its last line, where it has one, which an editor or a shell writes and nobody sees: one line feed, with the carriage return before it where there is one, and no more.
pub(crate) fn line(text: &str) -> &str {
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text)
}

/// Refuses what `flag` gives, by which no file could be read, for the system's `error`. It names the flag, and never says what it gives, which may be `text`, such as `a key`, given in its file's place.
pub(crate) fn unread(flag: &str, text: &str, error: &io::Error) -> Box<Refused> {
    Refused::usage(
        &format!("What `{flag}` names cannot be read: {error}."),
        &format!(
            "Give `{flag}` the path of a file, and never {text}'s own text: a file that the user who runs this program owns, or root, and that this user may read."
        ),
    )
    .told([("argument", Value::from(flag))])
}

/// Refuses the file `path`, which `flag` names and which was opened, for `why`, with `fix`.
pub(crate) fn refused(flag: &str, path: &Path, why: &str, fix: &str) -> Box<Refused> {
    let shown = path.display().to_string();
    let message = format!("What `{flag}` names, `{shown}`, {why}.");
    Refused::usage(&message, fix).told([("path", Value::from(shown))])
}
