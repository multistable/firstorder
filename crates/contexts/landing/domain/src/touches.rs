// SPDX-License-Identifier: Apache-2.0
//! What an open pull touches, as laws 14 and 15 of landing's page state: what the paths of its files show, as the known paths sort them; a test that it removes or skips, as its paths and its patch show; hidden text; and a file whose text the forge did not show.

mod hidden;
mod known;
mod lines;

use std::collections::BTreeSet;

use wire::Open;
use wire::landing::{FileEdit, FilePath, PullFile, PullFiles};

pub use hidden::{HIDDEN, hides};
pub use known::{KNOWN_PATHS, KnownPath, PathPattern};
pub use lines::{Does, TEST_LINES, TestLine};

use lines::patched;

/// A touch: one thing of a closed set that a change's files show that it reaches, in the order in which a file's touches are said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Touch {
    /// A manifest or a lockfile of its dependencies.
    Dependencies,
    /// A build script, an install hook, a container file or a toolchain's pin.
    Build,
    /// A workflow of a CI.
    Ci,
    /// What an agent loads: its settings, hooks, tool servers and skills.
    Agent,
    /// What an agent is told to read.
    Guides,
    /// A test that it removes or skips.
    Tests,
    /// A binary file.
    Binary,
    /// Text that a reader does not see, as [`HIDDEN`] holds it.
    Hidden,
    /// A file whose text the forge did not show.
    Unshown,
}

impl Touch {
    /// Returns whether it is protected: whether a change that it touches waits for an engineer's sign-off, unless its repository's own file lifts it, as law 16 says. Every touch is but a binary file.
    #[must_use]
    pub const fn protected(self) -> bool {
        match self {
            Self::Dependencies
            | Self::Build
            | Self::Ci
            | Self::Agent
            | Self::Guides
            | Self::Tests
            | Self::Hidden
            | Self::Unshown => true,
            Self::Binary => false,
        }
    }
}

/// A touch, said with what shows it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Touched {
    /// A file of the pull shows it.
    File {
        /// The touch.
        touch: Touch,
        /// The file's path, as the pull leaves it.
        path: FilePath,
    },
    /// The pull's files were not read, or the forge listed only part of them, so that a file that it changes may not be shown: [`Touch::Unshown`], of the whole list.
    Unlisted,
}

impl Touched {
    /// Returns the touch.
    #[must_use]
    pub const fn touch(&self) -> Touch {
        match self {
            Self::File { touch, path: _ } => *touch,
            Self::Unlisted => Touch::Unshown,
        }
    }
}

/// Returns what an open pull whose files are `files` touches, none where they were not read: each file's touches, in the order of [`Touch`], in the order of the files; then [`Touched::Unlisted`], once, where the files were not read or the forge listed only part of them.
///
/// A file shows what its path shows, and what the path that it was renamed or copied from shows, as [`KNOWN_PATHS`] sorts them. A test file touches [`Touch::Tests`] where the pull removes it, or renames it to a path that holds no test, and any file does where its part of the patch adds a line that skips a test, or removes more lines that declare one than it adds, as [`TEST_LINES`] reads them for its extension. A file touches [`Touch::Hidden`] where either of its paths, or a line that its part of the patch adds, holds a character of [`HIDDEN`], but for a byte-order mark that opens the file's first line. A file that the pull does not remove touches [`Touch::Unshown`] where the forge left its part of the patch out, and so does a file whose edit the program does not know.
#[must_use]
pub fn touches(files: Option<&PullFiles>) -> Vec<Touched> {
    let Some(files) = files else {
        return vec![Touched::Unlisted];
    };
    files
        .listed
        .iter()
        .flat_map(|file| {
            shown(file).into_iter().map(|touch| Touched::File {
                touch,
                path: file.path.clone(),
            })
        })
        .chain((!files.whole).then_some(Touched::Unlisted))
        .collect()
}

/// Returns what `file` touches, in the order of [`Touch`].
fn shown(file: &PullFile) -> BTreeSet<Touch> {
    let paths = || std::iter::once(&file.path).chain(&file.was);
    let mut found: BTreeSet<Touch> = paths()
        .flat_map(|path| {
            KNOWN_PATHS
                .iter()
                .filter(move |known| known.touch != Touch::Tests && known.pattern.knows(path))
                .map(|known| known.touch)
        })
        .collect();
    let text = file.patch.as_deref().map_or_else(Default::default, patched);
    let name = file.path.as_str().rsplit('/').next().unwrap_or_default();
    let extension = known::extension(name).unwrap_or_default();
    let hidden = paths().any(|path| hides(path.as_str())) || text.hides();
    let removed_test = match &file.edit {
        Open::Known(FileEdit::Removed) => test(&file.path),
        Open::Known(FileEdit::Renamed) => file.was.as_ref().is_some_and(test) && !test(&file.path),
        Open::Known(FileEdit::Added | FileEdit::Modified | FileEdit::Copied) | Open::Unknown(_) => {
            false
        }
    };
    let unshown = match &file.edit {
        Open::Known(FileEdit::Removed) => false,
        Open::Known(
            FileEdit::Added | FileEdit::Modified | FileEdit::Renamed | FileEdit::Copied,
        ) => file.patch.is_none(),
        Open::Unknown(_) => true,
    };
    if removed_test || text.skips(extension) || text.loses(extension) {
        found.insert(Touch::Tests);
    }
    if hidden {
        found.insert(Touch::Hidden);
    }
    if unshown {
        found.insert(Touch::Unshown);
    }
    found
}

/// Returns whether `path` holds a test, as a known path for [`Touch::Tests`] says.
fn test(path: &FilePath) -> bool {
    KNOWN_PATHS
        .iter()
        .any(|known| known.touch == Touch::Tests && known.pattern.knows(path))
}
