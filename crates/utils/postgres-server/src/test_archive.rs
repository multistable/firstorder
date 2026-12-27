// SPDX-License-Identifier: Apache-2.0
//! An archive that a test makes of the entries that it chooses, those that no honest maker packs among them.

use std::io::{self, Write as _};

use flate2::Compression;
use flate2::write::GzEncoder;
use tar::{Builder, EntryType, Header};

/// One entry of a test's archive, whose path is written as it is given, whatever it is.
#[derive(Clone, Copy, Debug)]
pub enum TestEntry<'a> {
    /// A folder.
    Folder {
        /// Its path in the archive.
        path: &'a str,
    },
    /// A file.
    File {
        /// Its path in the archive.
        path: &'a str,
        /// What it holds.
        text: &'a str,
        /// Its mode, as `0o644`.
        mode: u32,
    },
    /// A symbolic link.
    Link {
        /// Its path in the archive.
        path: &'a str,
        /// Where it leads, from its own folder.
        to: &'a str,
    },
    /// A hard link.
    HardLink {
        /// Its path in the archive.
        path: &'a str,
        /// The path in the archive of the file that it is a second name of.
        to: &'a str,
    },
    /// A named pipe.
    Pipe {
        /// Its path in the archive.
        path: &'a str,
    },
}

/// Returns the archive of `entries`, in their order, packed as a maker packs one.
///
/// # Errors
///
/// An error where a path is longer than 100 bytes.
pub fn packed(entries: &[TestEntry<'_>]) -> io::Result<Vec<u8>> {
    let mut archive = Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for entry in entries {
        let (kind, path, to, text, mode) = match *entry {
            TestEntry::Folder { path } => (EntryType::Directory, path, None, "", 0o755),
            TestEntry::File { path, text, mode } => (EntryType::Regular, path, None, text, mode),
            TestEntry::Link { path, to } => (EntryType::Symlink, path, Some(to), "", 0o777),
            TestEntry::HardLink { path, to } => (EntryType::Link, path, Some(to), "", 0o644),
            TestEntry::Pipe { path } => (EntryType::Fifo, path, None, "", 0o644),
        };
        let mut header = Header::new_gnu();
        header.set_entry_type(kind);
        header.set_mode(mode);
        header.set_size(u64::try_from(text.len()).map_err(io::Error::other)?);
        // The library's own setter refuses the paths that a test is about.
        (&mut header.as_old_mut().name[..]).write_all(path.as_bytes())?;
        if let Some(to) = to {
            header.set_link_name_literal(to)?;
        }
        header.set_cksum();
        archive.append(&header, text.as_bytes())?;
    }
    archive.into_inner()?.finish()
}
