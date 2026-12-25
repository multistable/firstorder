// SPDX-License-Identifier: Apache-2.0
//! A session (of lines) read for its seal: its segments in the order of their numbers and then of their digests, each redacted line written once, what the index says of each segment, and how much of the session there is.

use crate::seal::index::Entry;
use crate::{Digest, Extent, Input, Line, Rules, Segment};

/// A session (of lines), read and redacted.
pub(crate) struct Session {
    /// The transcript's lines, each written and ended by a newline.
    pub(crate) text: String,
    /// What the index says of each segment.
    pub(crate) entries: Vec<Entry>,
    /// Each segment's number and digest.
    pub(crate) inputs: Vec<Input>,
    /// How much of the session there is.
    pub(crate) extent: Extent,
}

/// Returns the session of `segments`, in any order, redacted by `rules`: they are read in the order of their numbers, and those of one number in the order of their digests, so that the order in which they are given changes nothing.
pub(crate) fn read(segments: &[Segment], rules: &Rules) -> Session {
    let mut ordered: Vec<(&Segment, Digest)> = segments
        .iter()
        .map(|segment| (segment, Digest::of(segment.bytes())))
        .collect();
    ordered
        .sort_by(|(one, its), (other, theirs)| (one.number(), its).cmp(&(other.number(), theirs)));
    // From 1 with no gap and none twice: a missing first segment, or two writers of one session, make a part.
    let numbers = ordered.iter().map(|(segment, _)| segment.number());
    let numbered = numbers.eq(1..=ordered.len() as u64);
    let (mut text, mut entries, mut lines) = (String::new(), Vec::new(), 0_u64);
    let (mut all_read, mut ends, mut ends_last) = (true, 0_u64, false);
    for (segment, _) in &ordered {
        let number = segment.number();
        match segment.lines() {
            Ok(read) => {
                let offset = text.len() as u64;
                let count = read.len() as u64;
                for line in read {
                    let line = line.redacted(rules);
                    ends_last = is_end(&line);
                    ends += u64::from(ends_last);
                    text.push_str(&line.written());
                    text.push('\n');
                }
                entries.push(Entry::Read {
                    number,
                    first: lines + 1,
                    count,
                    offset,
                });
                lines += count;
            }
            Err(why) => {
                all_read = false;
                entries.push(Entry::Unread { number, why });
            }
        }
    }
    let extent = if ordered.is_empty() {
        Extent::Empty
    } else if numbered && all_read && ends == 1 && ends_last {
        Extent::Whole
    } else {
        Extent::Partial
    };
    let inputs = ordered.into_iter().map(|(segment, digest)| Input {
        number: segment.number(),
        digest,
    });
    Session {
        text,
        entries,
        inputs: inputs.collect(),
        extent,
    }
}

/// Returns whether `line` is an end.
const fn is_end(line: &Line) -> bool {
    match line {
        Line::End { why: _, value: _ } => true,
        Line::Item(_) | Line::Heartbeat(_) => false,
    }
}
