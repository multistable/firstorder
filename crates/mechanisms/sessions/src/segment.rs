// SPDX-License-Identifier: Apache-2.0
//! A segment (of a session's lines): lines, each ended by a newline, compressed as Zstandard frames; and why one is not read.

use ruzstd::decoding::{BlockDecodingStrategy, FrameDecoder};

use crate::Line;

/// A segment (of a session's lines): its number in its session, counted from 1, and its bytes as they were found, not yet read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Its number in its session.
    number: u64,
    /// Its bytes.
    bytes: Vec<u8>,
}

/// Why a segment's bytes are not read as lines. A segment is read whole or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// Its bytes are not one Zstandard frame or more, each whole, whose checksum, where it carries one, is right.
    Unopened,
    /// They open to more than [`Segment::LONGEST`] bytes.
    Oversized,
    /// Its line of this number, counted from 1, holds more than [`Line::LONGEST`] bytes.
    LineOversized(u64),
    /// Its line of this number, counted from 1, is not UTF-8, or is no [`Line`].
    NotALine(u64),
}

/// How many bytes are opened at a time, so that a frame is opened a little at a time and a segment that opens to too much is stopped soon.
const STEP: usize = 1 << 20;

impl Segment {
    /// The most bytes that one segment opens to: 64 mebibytes, so that a segment written to open to much more, as a hostile writer may, is refused before it fills the reader's memory, while a segment of an honest writer, written every few seconds, stays far under it.
    pub const LONGEST: usize = 64 << 20;

    /// Returns the segment numbered `number` whose bytes are `bytes`.
    #[must_use]
    pub const fn numbered(number: u64, bytes: Vec<u8>) -> Self {
        Self { number, bytes }
    }

    /// Returns its number.
    #[must_use]
    pub const fn number(&self) -> u64 {
        self.number
    }

    /// Returns its bytes, as they were found.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns its lines, in order. Its last line may lack its newline; an empty segment holds no frame, and is not read.
    ///
    /// # Errors
    ///
    /// [`Unread`] where its bytes are not read as lines.
    pub fn lines(&self) -> Result<Vec<Line>, Unread> {
        let opened = opened(&self.bytes)?;
        let mut texts: Vec<&[u8]> = opened.split(|byte| *byte == b'\n').collect();
        // What follows the last newline is a line only where it holds something.
        if texts.last().is_some_and(|last| last.is_empty()) {
            texts.pop();
        }
        (1..)
            .zip(texts)
            .map(|(number, text)| {
                if text.len() > Line::LONGEST {
                    return Err(Unread::LineOversized(number));
                }
                let text = str::from_utf8(text).map_err(|_| Unread::NotALine(number))?;
                Line::read(text).map_err(|_| Unread::NotALine(number))
            })
            .collect()
    }
}

/// Returns what `bytes` open to: each Zstandard frame of them, in order, whose checksum is checked where it carries one.
fn opened(mut bytes: &[u8]) -> Result<Vec<u8>, Unread> {
    if bytes.is_empty() {
        return Err(Unread::Unopened);
    }
    let mut decoder = FrameDecoder::new();
    // A frame that asks the reader to keep more than a segment may open to is refused before the reader makes room for it.
    decoder.set_max_window_size(Segment::LONGEST as u64);
    let mut opened = Vec::new();
    while !bytes.is_empty() {
        decoder.init(&mut bytes).map_err(|_| Unread::Unopened)?;
        loop {
            let step = BlockDecodingStrategy::UptoBytes(STEP);
            let finished = decoder.decode_blocks(&mut bytes, step);
            let finished = finished.map_err(|_| Unread::Unopened)?;
            decoder
                .collect_to_writer(&mut opened)
                .map_err(|_| Unread::Unopened)?;
            if opened.len() > Segment::LONGEST {
                return Err(Unread::Oversized);
            }
            if finished && decoder.is_finished() {
                break;
            }
        }
        let read = decoder.get_checksum_from_data();
        if read.is_some() && read != decoder.get_calculated_checksum() {
            return Err(Unread::Unopened);
        }
    }
    Ok(opened)
}
