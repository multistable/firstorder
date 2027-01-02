// SPDX-License-Identifier: Apache-2.0
//! The files that the keys of the program's two parts, and of a pool's runner (of a pool), are read from: what others than its owner may do with each, and how one that is not read, or that holds no key, is refused. Which file is read, by what it is, by who owns it and by its rights, [`Others::read`] says, as it does of every such file of the program's. A refusal says nothing of what a file holds.

use std::path::Path;

use cli::{MAKES_ORDER_SIGNING_KEY, MAKES_SIGNING_KEY, Part, Refused};
use client::quoted;

use super::super::{ENGINE, FRONT};
use crate::machine::private::{Others, Unfit, Unread, refused, unread};

#[cfg(test)]
mod tests;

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
            Self::Front => Part::SIGNING_KEY,
            Self::Engine => Part::ORDER_SIGNING_KEY,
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

/// Who checks signatures by a public half that a file holds, each by a flag of its own and of another key.
#[derive(Clone, Copy)]
pub(super) enum Checker {
    /// The front, which takes the attempt tokens of one key more than its own.
    Front,
    /// A pool's runner (of a pool), which starts no work order that the engine's key did not sign.
    Runner,
}

impl Checker {
    /// Returns the flag that names the file of the public half.
    const fn flag(self) -> &'static str {
        match self {
            Self::Front => Part::CHECKING_KEY,
            Self::Runner => "--order-key",
        }
    }

    /// Returns what to do about a file that holds no public half: the whole command that writes one, and what its folder is to hold. The command prints nothing, and writes over no file that stands, as [`MAKES_SIGNING_KEY`] says of itself; and its file is one that its owner alone may write, whatever its reader's umask.
    const fn writes(self) -> &'static str {
        match self {
            Self::Front => {
                "Write one from the key's own file, as `(umask 022; set -C; openssl pkey -in signing-key.pem -pubout > checking-key.pem)` does in a folder that holds `signing-key.pem` and no `checking-key.pem`, and give what it writes."
            }
            Self::Runner => {
                "Write one from the file of the key that the engine signs work orders with, as `(umask 022; set -C; openssl pkey -in order-signing-key.pem -pubout > order-key.pem)` does in a folder that holds `order-signing-key.pem` and no `order-key.pem`, where that key is kept, and give what it writes."
            }
        }
    }
}

/// Which half of a key a file holds, as the flag that names the file says.
#[derive(Clone, Copy)]
pub(super) enum Half {
    /// The private one, of the key that the part signs with.
    Private(Signer),
    /// The public one, by which this checks what the key signed elsewhere.
    Public(Checker),
}

impl Half {
    /// Returns the flag that names the file.
    const fn flag(self) -> &'static str {
        match self {
            Self::Private(signer) => signer.flag(),
            Self::Public(checker) => checker.flag(),
        }
    }

    /// Returns what others than its owner may do with the file of this half: nothing with that of a private one, whose key they would hold; and read that of a public one, but not write it, since whoever writes it says which key it holds.
    const fn others(self) -> Others {
        match self {
            Self::Private(_) => Others::Nothing,
            Self::Public(_) => Others::Read,
        }
    }

    /// Reads the file `path` whole, as [`Others::read`] does.
    ///
    /// # Errors
    ///
    /// `usage` where the file cannot be read, is none, is another user's, or gives others a right that they may not have.
    pub(super) fn read(self, path: &Path) -> Result<Vec<u8>, Box<Refused>> {
        self.others().read(path).map_err(|why| match why {
            Unread::Closed(error) => unread(self.flag(), "a key", &error),
            Unread::Unfit(why) => self.barred(path, why),
        })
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
        let fix = match (self, why) {
            (_, Unfit::NoFile) => {
                format!("Give `{}` the path of the key's own file.", self.flag())
            }
            (Self::Private(signer), Unfit::Anothers) => format!(
                "The user who runs this program has to own the file, or root, since whoever owns it has its key. As the user who runs this program, make another key, in a folder that holds no `{}`, with `{}`, and give its file; or, where the file is mounted, have it mounted as root's.",
                signer.file(),
                signer.makes()
            ),
            (Self::Public(_), Unfit::Anothers) => "The user who runs this program has to own the file, or root, since whoever owns it says which key it holds. As the user who runs this program, copy it to a new file, once you know that it holds the right key, and give the copy; or, where the file is mounted, have it mounted as root's.".to_owned(),
            (Self::Private(signer), Unfit::Shared) => format!(
                "Let its owner alone read it, as `chmod 600 {shown}`; then, where others may have read it, {}.",
                another(signer)
            ),
            (Self::Private(signer), Unfit::SharedByRoot) => format!(
                "As root, let one group alone read it, as `chmod 440 {shown}`, with the user who runs this program in that group, or have it mounted so; then, where others may have read it, {}.",
                another(signer)
            ),
            (Self::Public(_), Unfit::Shared | Unfit::SharedByRoot) => {
                format!("Let its owner alone write it, as `chmod 644 {shown}`.")
            }
        };
        refused(self.flag(), path, self.others().says(why), &fix)
    }

    /// Refuses the file `path`, which was read and holds no such half. It may be the empty file of a command that failed, as where there is no `openssl`, which the same command would not write over: so its fix asks for a folder that holds no file of that name.
    pub(super) fn keyless(self, path: &Path) -> Box<Refused> {
        match self {
            Self::Private(signer) => refused(
                self.flag(),
                path,
                "holds no private key of P-256 in PEM, as PKCS#8 with its public half",
                &format!(
                    "Make one, in a folder that holds no `{}`, with `{}`, and give its file.",
                    signer.file(),
                    signer.makes()
                ),
            ),
            Self::Public(checker) => refused(
                self.flag(),
                path,
                "holds no public key of P-256 in PEM",
                checker.writes(),
            ),
        }
    }
}
