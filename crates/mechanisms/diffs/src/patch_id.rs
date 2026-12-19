// SPDX-License-Identifier: Apache-2.0
//! A diff's patch ids, as `git patch-id --stable` and `git patch-id --verbatim` print them.
//!
//! git reads the diff line by line, as `builtin/patch-id.c` does (git 2.50):
//!
//! - Lines before the first `diff ` line, such as a commit's message, are not hashed, but for the no-newline marker below. Nor are `index` lines and hunk headers, so a line's number never counts.
//! - Every other line is hashed. The stable id hashes it with git's whitespace removed (space, tab, carriage return, newline); the verbatim id hashes it whole, newline included, so an indent is a change.
//! - The marker `\ No newline at end of file` is hashed whole by the verbatim id and not at all by the stable one.
//! - A binary file is hashed by the two blob ids of its `index` line, never by its bytes, and the `diff ` line after it is not hashed.
//! - Each file is hashed by SHA-1 on its own, and the files' sums are added into one number of 160 bits. So text files may come in any order and the id is the same.
//! - A line that opens another commit (40 hex digits, after `commit ` or `From ` or alone), or that no part of a patch can begin with, ends the patch.
//!
//! git prints one id for each patch that hashed a line. A diff here has its ids where git prints exactly one.

use std::fmt;

use sha1::{Digest, Sha1};

/// The bytes of a patch id, which is a SHA-1's length.
const ID_BYTES: usize = 20;

/// What git's `isspace` holds: no vertical tab and no form feed.
const SPACE: &[u8] = b" \t\n\r";

/// What C's `isspace` holds, which `atoi` skips: git's own [`SPACE`] with vertical tab and form feed.
const C_SPACE: &[u8] = b" \t\n\x0b\x0c\r";

/// How the marker `\ No newline at end of file` opens.
const NO_NEWLINE: &[u8] = b"\\ ";

/// A line that opens with [`NO_NEWLINE`] is the marker only when it is longer than this.
const NO_NEWLINE_LEAST: usize = 12;

/// The most hex digits of a blob id that git keeps from an `index` line.
const OID_HEX: usize = 64;

/// The hex digits of the object id that opens another commit.
const COMMIT_HEX: usize = 40;

/// One patch id: 20 bytes, written as 40 lowercase hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PatchId([u8; ID_BYTES]);

impl PatchId {
    /// Returns the id's bytes, in the order in which git prints them.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; ID_BYTES] {
        &self.0
    }
}

impl fmt::Display for PatchId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

/// A diff's two patch ids. Both are always computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PatchIds {
    /// The id that `git patch-id --stable` prints: whitespace does not count.
    pub stable: PatchId,
    /// The id that `git patch-id --verbatim` prints: every byte counts.
    pub verbatim: PatchId,
}

/// Returns the patch ids of `diff`, a diff in git's form, as bytes.
///
/// Returns `None` where git prints no id (the text holds no `diff ` line), or more than one (it holds several patches).
///
/// # Examples
///
/// ```
/// assert_eq!(firstorder_diffs::patch_ids(b"no diff here\n"), None);
/// ```
#[must_use]
pub fn patch_ids(diff: &[u8]) -> Option<PatchIds> {
    let lines: Vec<&[u8]> = lines(diff).collect();
    let mut patches = patches(&lines);
    let only = patches.next()?;
    if patches.next().is_some() {
        return None;
    }
    Some(PatchIds {
        stable: sum(&only, Spaces::Removed),
        verbatim: sum(&only, Spaces::Counted),
    })
}

/// How a hashed line's whitespace counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spaces {
    /// It is removed before the line is hashed: the stable id.
    Removed,
    /// It is hashed with the rest: the verbatim id.
    Counted,
}

/// What one line asks of the sum.
#[derive(Clone, Copy, Debug)]
enum Hash<'a> {
    /// A line of the patch: its whitespace removed for the stable id.
    Line(&'a [u8]),
    /// Bytes hashed as they are by both ids: a binary file's blob ids.
    Exact(&'a [u8]),
    /// The no-newline marker: hashed whole by the verbatim id, and not by the stable one.
    Marker(&'a [u8]),
    /// One file ends: its SHA-1 is added to the sum, and another begins.
    Flush,
}

/// Where git's reader stands in one patch.
#[derive(Clone, Copy, Debug)]
struct Cursor<'a> {
    /// Whether a line was hashed: the patch's first `diff ` line was read.
    started: bool,
    /// The lines that a hunk still owes of the old side; `-1` in a file's header.
    before: i64,
    /// The lines that a hunk still owes of the new side; `-1` in a file's header.
    after: i64,
    /// Inside a binary file, which is passed over up to the next `diff ` line.
    binary: bool,
    /// The old blob id of the last `index` line.
    pre: &'a [u8],
    /// The new blob id of the last `index` line.
    post: &'a [u8],
}

impl Cursor<'_> {
    /// Where the reader stands before a patch.
    const fn new() -> Self {
        Self {
            started: false,
            before: -1,
            after: -1,
            binary: false,
            pre: b"",
            post: b"",
        }
    }
}

/// The lines of `diff`, each with its newline, as git reads them. A NUL ends a line's text, as it does in C.
fn lines(diff: &[u8]) -> impl Iterator<Item = &[u8]> {
    diff.split_inclusive(|byte| *byte == b'\n').map(|line| {
        match line.iter().position(|byte| *byte == 0) {
            Some(nul) => line.get(..nul).unwrap_or_default(),
            None => line,
        }
    })
}

/// Each patch of `lines` that hashed a line, as what it asks of the sum.
fn patches<'a>(lines: &'a [&'a [u8]]) -> impl Iterator<Item = Vec<Hash<'a>>> {
    let mut start = 0;
    std::iter::from_fn(move || {
        while start < lines.len() {
            let mut cursor = Cursor::new();
            let mut hashes = Vec::new();
            let mut end = lines.len();
            for (at, line) in lines.iter().enumerate().skip(start) {
                if let Some(next) = step(cursor, line, &mut hashes) {
                    cursor = next;
                } else {
                    end = at + 1;
                    break;
                }
            }
            start = end;
            if cursor.started {
                return Some(hashes);
            }
        }
        None
    })
}

/// Reads one line: returns where the reader then stands, or `None` where the line ends the patch.
///
/// A line that ends the patch asks nothing of the sum.
fn step<'a>(cursor: Cursor<'a>, line: &'a [u8], hashes: &mut Vec<Hash<'a>>) -> Option<Cursor<'a>> {
    if opens_commit(line) {
        return None;
    }
    if line.starts_with(NO_NEWLINE) && line.len() > NO_NEWLINE_LEAST {
        hashes.push(Hash::Marker(line));
        return Some(cursor);
    }
    if !cursor.started && !line.starts_with(b"diff ") {
        return Some(cursor);
    }
    if cursor.before == -1 {
        return header(cursor, line, hashes);
    }
    if cursor.binary {
        if line.starts_with(b"diff ") {
            return Some(Cursor {
                binary: false,
                before: -1,
                ..cursor
            });
        }
        return Some(cursor);
    }
    if cursor.before == 0 && cursor.after == 0 {
        return boundary(cursor, line, hashes);
    }
    Some(hashed(cursor, line, hashes))
}

/// Whether `line` opens another commit: 40 hex digits, alone or after `commit ` or `From `.
fn opens_commit(line: &[u8]) -> bool {
    [
        Some(line),
        line.strip_prefix(b"commit "),
        line.strip_prefix(b"From "),
    ]
    .into_iter()
    .flatten()
    .any(|rest| {
        rest.get(..COMMIT_HEX)
            .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit))
    })
}

/// Reads a line of a file's header.
///
/// A binary file's line hashes its blob ids and ends the file; an `index` line keeps them; `--- ` opens the hunks and, like any line that opens with a letter, is hashed; any other line ends the patch.
fn header<'a>(
    cursor: Cursor<'a>,
    line: &'a [u8],
    hashes: &mut Vec<Hash<'a>>,
) -> Option<Cursor<'a>> {
    if line.starts_with(b"GIT binary patch") || line.starts_with(b"Binary files") {
        hashes.extend([
            Hash::Exact(cursor.pre),
            Hash::Exact(cursor.post),
            Hash::Flush,
        ]);
        return Some(Cursor {
            binary: true,
            before: 0,
            ..cursor
        });
    }
    if line.starts_with(b"index ") {
        return Some(indexed(cursor, line));
    }
    if line.starts_with(b"--- ") {
        let opened = Cursor {
            before: 1,
            after: 1,
            ..cursor
        };
        return Some(hashed(opened, line, hashes));
    }
    if !line.first().is_some_and(u8::is_ascii_alphabetic) {
        return None;
    }
    Some(hashed(cursor, line, hashes))
}

/// Keeps the blob ids of an `index <old>..<new>[ <mode>]` line, cut where git cuts them.
fn indexed<'a>(cursor: Cursor<'a>, line: &'a [u8]) -> Cursor<'a> {
    let Some(pre_end) = find(line, b"..", 0) else {
        return cursor;
    };
    // Without a mode, git cuts the line's last byte, which it takes for its newline.
    let post_end = find(line, b" ", pre_end).unwrap_or(line.len().saturating_sub(1));
    let pre = line.get(b"index ".len()..pre_end).unwrap_or_default();
    let post = line.get(pre_end + 2..post_end).unwrap_or_default();
    Cursor {
        pre: pre.get(..OID_HEX).unwrap_or(pre),
        post: post.get(..OID_HEX).unwrap_or(post),
        ..cursor
    }
}

/// Reads the line after a hunk: the next hunk's header, the next file, or the end of the patch.
fn boundary<'a>(
    cursor: Cursor<'a>,
    line: &'a [u8],
    hashes: &mut Vec<Hash<'a>>,
) -> Option<Cursor<'a>> {
    if line.starts_with(b"@@ -") {
        let (before, after) = hunk_counts(line, cursor.after);
        return Some(Cursor {
            before,
            after,
            ..cursor
        });
    }
    if !line.starts_with(b"diff ") {
        return None;
    }
    hashes.push(Hash::Flush);
    let next_file = Cursor {
        before: -1,
        after: -1,
        ..cursor
    };
    Some(hashed(next_file, line, hashes))
}

/// Hashes `line`, and counts it off the hunk's sides by its first byte.
fn hashed<'a>(cursor: Cursor<'a>, line: &'a [u8], hashes: &mut Vec<Hash<'a>>) -> Cursor<'a> {
    hashes.push(Hash::Line(line));
    let first = line.first().copied();
    let old = matches!(first, Some(b'-' | b' '));
    let new = matches!(first, Some(b'+' | b' '));
    Cursor {
        started: true,
        before: cursor.before - i64::from(old),
        after: cursor.after - i64::from(new),
        ..cursor
    }
}

/// The lines that a header `@@ -a,b +c,d @@` promises of each side, as git's `scan_hunk_header` reads it.
///
/// A count that is left out is 1. A header that cannot be read keeps what was read so far, and `after` as it was.
fn hunk_counts(line: &[u8], after: i64) -> (i64, i64) {
    let mut at = b"@@ -".len();
    let mut width = digits(line, at);
    let before = if line.get(at + width) == Some(&b',') {
        at += width + 1;
        let count = atoi(line.get(at..).unwrap_or_default());
        width = digits(line, at);
        count
    } else {
        1
    };
    if width == 0 || line.get(at + width..at + width + 2) != Some(b" +".as_slice()) {
        return (before, after);
    }
    at += width + 2;
    let width = digits(line, at);
    if line.get(at + width) == Some(&b',') {
        return (before, atoi(line.get(at + width + 1..).unwrap_or_default()));
    }
    (before, 1)
}

/// How many decimal digits `line` holds from `at`.
fn digits(line: &[u8], at: usize) -> usize {
    line.get(at..)
        .unwrap_or_default()
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count()
}

/// C's `atoi`: what C's `isspace` skips (vertical tab and form feed among it), a sign and digits; 0 where there are no digits.
fn atoi(text: &[u8]) -> i64 {
    let skipped = text
        .iter()
        .take_while(|byte| C_SPACE.contains(byte))
        .count();
    let text = text.get(skipped..).unwrap_or_default();
    let (negative, unsigned) = match text.split_first() {
        Some((b'-', rest)) => (true, rest),
        Some((b'+', rest)) => (false, rest),
        Some(_) | None => (false, text),
    };
    let value = unsigned
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .fold(0_i64, |value, digit| {
            value
                .saturating_mul(10)
                .saturating_add(i64::from(digit - b'0'))
        });
    if negative { -value } else { value }
}

/// Where `needle` first stands in `haystack` at or after `from`.
fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| at + from)
}

/// The sum of each file's SHA-1, as little-endian numbers modulo 2^160, in the order git prints its bytes.
fn sum(hashes: &[Hash<'_>], spaces: Spaces) -> PatchId {
    let verbatim = spaces == Spaces::Counted;
    let mut total = [0_u8; ID_BYTES];
    let mut file = Sha1::new();
    for hash in hashes {
        match *hash {
            Hash::Line(line) if verbatim => file.update(line),
            Hash::Line(line) => {
                let kept: Vec<u8> = line
                    .iter()
                    .copied()
                    .filter(|byte| !SPACE.contains(byte))
                    .collect();
                file.update(kept);
            }
            Hash::Exact(bytes) => file.update(bytes),
            Hash::Marker(line) => {
                if verbatim {
                    file.update(line);
                }
            }
            Hash::Flush => add(&mut total, &std::mem::take(&mut file).finalize()),
        }
    }
    add(&mut total, &file.finalize());
    PatchId(total)
}

/// Adds `digest` into `total`, byte by byte with carry from the first byte, and drops the last carry.
fn add(total: &mut [u8; ID_BYTES], digest: &[u8]) {
    let mut carry = 0_u16;
    for (into, byte) in total.iter_mut().zip(digest) {
        let added = u16::from(*into) + u16::from(*byte) + carry;
        *into = added.to_le_bytes()[0];
        carry = added >> 8;
    }
}
