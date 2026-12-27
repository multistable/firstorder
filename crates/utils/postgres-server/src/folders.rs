// SPDX-License-Identifier: Apache-2.0
//! The folders that a server is started in, each its caller's to give, and what the path of its socket may be.

use std::path::{Path, PathBuf};

/// The folders of one server. Its caller gives each, and the crate finds none itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    /// The cache folder, which any number of servers share.
    pub cache: PathBuf,
    /// The data folder: all that the server keeps, and the two files whose locks say who uses it. One server at a time has it.
    pub data: PathBuf,
    /// The socket folder, in which the server's socket stands while it runs. Its path is from the root, of ASCII letters, digits, `.`, `-`, `_` and `/`, and short, since the system bounds a socket's path.
    pub socket: PathBuf,
}

/// The number in the name of the server's socket. It is Postgres's own default, and no port: the server listens on none.
pub(crate) const PORT: &str = "5432";

/// The bytes that the system keeps for a socket's path, the zero that ends it among them.
const ROOM: usize = if cfg!(target_os = "macos") { 104 } else { 108 };

/// The most bytes that the path of a socket folder has, with `/.s.PGSQL.5432` and a zero to come after it.
pub(crate) const LONGEST: usize = ROOM - 1 - "/.s.PGSQL.".len() - PORT.len();

/// Returns the socket folder `folder` as the text that the server's address holds, or `None` where its path does not start at the root, holds another character than [`Folders::socket`] says, or is longer than [`LONGEST`]. Those characters need no escape in the address, and part no list of folders in the server's settings.
pub(crate) fn socket(folder: &Path) -> Option<&str> {
    let plain = |character: char| {
        character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_' | '/')
    };
    folder
        .to_str()
        .filter(|text| text.starts_with('/') && text.chars().all(plain) && text.len() <= LONGEST)
}
