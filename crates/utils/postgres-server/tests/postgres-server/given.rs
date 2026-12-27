// SPDX-License-Identifier: Apache-2.0
//! The small archive that the tests serve, made as the maker packs a build: one folder of the archive's own name, with a program in its `bin/`.

use firstorder_postgres_server::{TestEntry, packed};

/// The archive's name without its ending, and the name of its one folder.
pub(crate) const NAME: &str = "postgresql-1.0.0-test";

/// The name under which a cache keeps the archive.
pub(crate) const KEPT: &str = "postgresql-1.0.0-test.tar.gz";

/// The archive's one program, by its path under a cache.
pub(crate) const PROGRAM: &str = "postgresql-1.0.0-test/bin/postgres";

/// What stands in place of the program. No test runs it.
pub(crate) const TEXT: &str = "no program";

/// The names in a cache that holds nothing.
pub(crate) const NOTHING: [&str; 0] = [];

/// Returns the archive of the one folder and its program.
pub(crate) fn archive() -> Vec<u8> {
    archive_with(&[])
}

/// Returns the archive of the one folder and its program, and then of `more`.
pub(crate) fn archive_with(more: &[TestEntry<'_>]) -> Vec<u8> {
    let build = [
        TestEntry::Folder { path: NAME },
        TestEntry::Folder {
            path: "postgresql-1.0.0-test/bin",
        },
        TestEntry::File {
            path: PROGRAM,
            text: TEXT,
            mode: 0o755,
        },
    ];
    packed(&[&build, more].concat()).unwrap()
}

/// Returns `archive` with one byte changed that no unpacking reads, so that only its digest tells: the first of the time that gzip keeps in its header.
pub(crate) fn one_byte_changed(mut archive: Vec<u8>) -> Vec<u8> {
    archive[4] ^= 1;
    archive
}
