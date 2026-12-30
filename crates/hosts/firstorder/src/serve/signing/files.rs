// SPDX-License-Identifier: Apache-2.0
//! The files that the keys of the program's two parts are read from: which of them is read, by what it is, by who owns it and by its rights, and how each other is refused. A refusal says nothing of what a file holds; nor does it say the name that it was given where no file was opened by it, since that may be a key's own text, given in its file's place.

use std::fs::File;
use std::io::{self, Read};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use cli::{MAKES_ORDER_SIGNING_KEY, MAKES_SIGNING_KEY, Refused};
use client::quoted;
use nix::unistd::geteuid;
use serde_json::Value;

use super::super::{ENGINE, FRONT};

#[cfg(test)]
mod tests;

/// The command that writes the public half of the key in `signing-key.pem` to a file, whole, as the fix that asks for one gives it. It prints nothing, and writes over no file that stands, as [`MAKES_SIGNING_KEY`] says of itself; and its file is one that its owner alone may write, whatever its reader's umask.
const WRITES_CHECKING_KEY: &str =
    "(umask 022; set -C; openssl pkey -in signing-key.pem -pubout > checking-key.pem)";

/// The user `root`, who may read and write every file, whatever its rights say.
const ROOT: u32 = 0;

/// Which of the program's two parts signs with a key, each by a flag of its own and in a file of its own name, so that neither is taken for the other's.
#[derive(Clone, Copy)]
pub(in crate::serve) enum Signer {
    /// The front, which signs attempt tokens.
    Front,
    /// The engine, which signs work orders.
    Engine,
}

impl Signer {
    /// Returns the part's name, as a refusal and a log line give it.
    pub(super) const fn part(self) -> &'static str {
        match self {
            Self::Front => FRONT,
            Self::Engine => ENGINE,
        }
    }

    /// Returns the flag that names the file of the part's private key.
    const fn flag(self) -> &'static str {
        match self {
            Self::Front => "--signing-key",
            Self::Engine => "--order-signing-key",
        }
    }

    /// Returns the name of the file that [`Self::makes`] makes.
    const fn file(self) -> &'static str {
        match self {
            Self::Front => "signing-key.pem",
            Self::Engine => "order-signing-key.pem",
        }
    }

    /// Returns the whole command that makes the part's key.
    const fn makes(self) -> &'static str {
        match self {
            Self::Front => MAKES_SIGNING_KEY,
            Self::Engine => MAKES_ORDER_SIGNING_KEY,
        }
    }
}

/// Which half of a key a file holds, as the flag that names the file says.
#[derive(Clone, Copy)]
pub(super) enum Half {
    /// The private one, of the key that the part signs with.
    Private(Signer),
    /// The public one, of a key that signs nothing.
    Public,
}

/// Why a file that was opened is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unfit {
    /// It is no file: it is a folder, a pipe or a device.
    NoFile,
    /// It is the file of another user than the one who runs the program, who is not root.
    Anothers,
    /// It is of the user who runs the program, and others have a right over it that they may not have.
    Shared,
    /// It is root's, who does not run the program, and others have a right over it that they may not have.
    SharedByRoot,
}

impl Half {
    /// Returns the flag that names the file.
    const fn flag(self) -> &'static str {
        match self {
            Self::Private(signer) => signer.flag(),
            Self::Public => "--checking-key",
        }
    }

    /// Returns why a program that the user `user` runs does not read a file with the rights `mode`, of the user `owner`, and nothing where it reads it. Whoever owns a file reads and writes it as they like, so that is the program's user or root alone. Then, of a private half, nobody else may read or write it, but the group of a file of root's, which may read it, as a cluster hands a secret to a program that is not root; and of a public one, nobody else may write it.
    const fn unfit(self, mode: u32, owner: u32, user: u32) -> Option<Unfit> {
        if owner != user && owner != ROOT {
            return Some(Unfit::Anothers);
        }
        let barred = match self {
            Self::Private(_) if owner == ROOT => 0o037,
            Self::Private(_) => 0o077,
            Self::Public => 0o022,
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
    /// `usage` where the file cannot be read, is none, is another user's, or gives others a right that they may not have.
    pub(super) fn read(self, path: &Path) -> Result<Vec<u8>, Box<Refused>> {
        let read = || -> io::Result<Result<Vec<u8>, Unfit>> {
            let mut file = File::open(path)?;
            let about = file.metadata()?;
            if !about.is_file() {
                return Ok(Err(Unfit::NoFile));
            }
            if let Some(why) = self.unfit(about.mode(), about.uid(), geteuid().as_raw()) {
                return Ok(Err(why));
            }
            let mut held = Vec::new();
            file.read_to_end(&mut held)?;
            Ok(Ok(held))
        };
        read()
            .map_err(|error| self.unread(&error))?
            .map_err(|why| self.barred(path, why))
    }

    /// Refuses what the flag gives, by which no file could be read, for the system's `error`. It names the flag, and never says what it gives.
    fn unread(self, error: &io::Error) -> Box<Refused> {
        let flag = self.flag();
        Refused::usage(
            &format!("What `{flag}` names cannot be read: {error}."),
            &format!(
                "Give `{flag}` the path of a file, and never a key's own text: a file that the user who runs this program owns, or root, and that this user may read."
            ),
        )
        .told([("argument", Value::from(flag))])
    }

    /// Refuses the file `path`, which was opened and is not read for `why`. Followed as it is written, no fix leads to the same refusal again, nor to one that came before it.
    fn barred(self, path: &Path, why: Unfit) -> Box<Refused> {
        let shown = quoted(&path.display().to_string());
        let another = |signer: Signer| {
            let (file, makes) = (signer.file(), signer.makes());
            format!(
                "make another key as the user who runs this program, in a folder that holds no `{file}`, with `{makes}`, and give its file"
            )
        };
        let (why, fix) = match (self, why) {
            (_, Unfit::NoFile) => (
                "is a folder, a pipe or a device, and no file",
                format!("Give `{}` the path of the key's own file.", self.flag()),
            ),
            (Self::Private(signer), Unfit::Anothers) => (
                "is another user's: neither the user who runs this program nor root owns it",
                format!(
                    "The user who runs this program has to own the file, or root, since whoever owns it has its key. As the user who runs this program, make another key, in a folder that holds no `{}`, with `{}`, and give its file; or, where the file is mounted, have it mounted as root's.",
                    signer.file(),
                    signer.makes()
                ),
            ),
            (Self::Public, Unfit::Anothers) => (
                "is another user's: neither the user who runs this program nor root owns it",
                "The user who runs this program has to own the file, or root, since whoever owns it says which key it holds. As the user who runs this program, copy it to a new file, once you know that it holds the right key, and give the copy; or, where the file is mounted, have it mounted as root's.".to_owned(),
            ),
            (Self::Private(signer), Unfit::Shared) => (
                "may be read or written by others than its owner",
                format!(
                    "Let its owner alone read it, as `chmod 600 {shown}`; then, where others may have read it, {}.",
                    another(signer)
                ),
            ),
            (Self::Private(signer), Unfit::SharedByRoot) => (
                "may be read or written by others than root and a group that reads it",
                format!(
                    "As root, let one group alone read it, as `chmod 440 {shown}`, with the user who runs this program in that group, or have it mounted so; then, where others may have read it, {}.",
                    another(signer)
                ),
            ),
            (Self::Public, Unfit::Shared | Unfit::SharedByRoot) => (
                "may be written by others than its owner",
                format!("Let its owner alone write it, as `chmod 644 {shown}`."),
            ),
        };
        self.refused(path, why, &fix)
    }

    /// Refuses the file `path`, which was read and holds no such half. It may be the empty file of a command that failed, as where there is no `openssl`, which the same command would not write over: so its fix asks for a folder that holds no file of that name.
    pub(super) fn keyless(self, path: &Path) -> Box<Refused> {
        match self {
            Self::Private(signer) => self.refused(
                path,
                "holds no private key of P-256 in PEM, as PKCS#8 with its public half",
                &format!(
                    "Make one, in a folder that holds no `{}`, with `{}`, and give its file.",
                    signer.file(),
                    signer.makes()
                ),
            ),
            Self::Public => self.refused(
                path,
                "holds no public key of P-256 in PEM",
                &format!(
                    "Write one from the key's own file, as `{WRITES_CHECKING_KEY}` does in a folder that holds `signing-key.pem` and no `checking-key.pem`, and give what it writes."
                ),
            ),
        }
    }

    /// Refuses the file `path`, which was opened, for `why`, with `fix`.
    fn refused(self, path: &Path, why: &str, fix: &str) -> Box<Refused> {
        let shown = path.display().to_string();
        let message = format!("What `{}` names, `{shown}`, {why}.", self.flag());
        Refused::usage(&message, fix).told([("path", Value::from(shown))])
    }
}
