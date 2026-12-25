// SPDX-License-Identifier: Apache-2.0
//! A segment read as lines, or why it is not. The files under `zstd/` were written once by the zstd tool (1.6.0), from the lines that each test names, so that a segment is read as Zstandard's own tool writes one; no test runs the tool.

use firstorder_sessions::{Line, Segment, Unread, Why};
use ruzstd::encoding::{CompressionLevel, compress_to_vec};
use serde_json::json;

/// `{"item":{"text":"one"}}` and `{"end":{"why":"closed"}}`, each with its newline, at level 19 with a checksum.
const TWO_LINES: &[u8] = include_bytes!("zstd/two-lines.jsonl.zst");

/// Two frames, one after the other: `{"item":1}` and `{"heartbeat":{}}`, each with its newline.
const TWO_FRAMES: &[u8] = include_bytes!("zstd/two-frames.jsonl.zst");

/// `{"item":1}` and its newline, in a frame that asks its reader to keep a window of 128 MiB (`--long=27`).
const WIDE_WINDOW: &[u8] = include_bytes!("zstd/wide-window.jsonl.zst");

/// One line `{"item":"aa…a"}` of 1,048,576 bytes before its newline: as long as a line may be.
const LINE_LONGEST: &[u8] = include_bytes!("zstd/line-longest.jsonl.zst");

/// One line like [`LINE_LONGEST`]'s, of a byte more.
const LINE_OVER: &[u8] = include_bytes!("zstd/line-over.jsonl.zst");

/// 64 lines `{"item":"aa…a"}`, each of 1,048,576 bytes with its newline: 67,108,864 bytes, as much as a segment may open to.
const FULL: &[u8] = include_bytes!("zstd/full.jsonl.zst");

/// [`FULL`]'s lines and one newline more: a byte past what a segment may open to.
const OVER: &[u8] = include_bytes!("zstd/over.jsonl.zst");

/// Returns the segment numbered 1 that holds `text` in one frame, as this crate's compressor writes it.
fn segment(text: &str) -> Segment {
    let bytes = compress_to_vec(text.as_bytes(), CompressionLevel::Fastest);
    Segment::numbered(1, bytes)
}

/// A segment that the zstd tool wrote is read as its lines, in order.
///
/// Scenario: [`TWO_LINES`], an item and an end, compressed by the zstd tool with a checksum.
///
/// Expected behavior:
/// - it reads as the item, then the end, closed, with its object whole.
#[test]
fn a_segment_that_the_zstd_tool_wrote_is_read_as_its_lines() {
    let lines = Segment::numbered(1, TWO_LINES.to_vec()).lines();

    let end = json!({ "why": "closed" });
    let end = end.as_object().cloned().unwrap();
    assert_eq!(
        lines,
        Ok(vec![
            Line::Item(json!({ "text": "one" })),
            Line::End {
                why: Why::Closed,
                value: end
            },
        ])
    );
}

/// Frames that follow one another are read as one run of lines.
///
/// Scenario: [`TWO_FRAMES`], two frames that the zstd tool wrote, one after the other.
///
/// Expected behavior:
/// - it reads as the first frame's item, then the second's heartbeat.
#[test]
fn frames_that_follow_one_another_are_read_in_order() {
    let lines = Segment::numbered(1, TWO_FRAMES.to_vec()).lines();

    assert_eq!(
        lines,
        Ok(vec![Line::Item(json!(1)), Line::Heartbeat(json!({}))])
    );
}

/// A segment's number is the one that it was given.
///
/// Scenario: a segment numbered 7.
///
/// Expected behavior:
/// - its number is 7, and its bytes are those that it was given.
#[test]
fn a_segment_keeps_its_number_and_its_bytes() {
    let segment = Segment::numbered(7, TWO_LINES.to_vec());

    assert_eq!(segment.number(), 7);
    assert_eq!(segment.bytes(), TWO_LINES);
}

/// Bytes that are no whole frame are not read.
///
/// Scenario: no bytes; bytes that are no frame; [`TWO_LINES`] cut short by a byte; [`TWO_LINES`] with its checksum's last byte changed; and [`TWO_LINES`] with a byte after it that begins no frame.
///
/// Expected behavior:
/// - each is unopened.
#[test]
fn bytes_that_are_no_whole_frame_are_not_read() {
    let cut = TWO_LINES[..TWO_LINES.len() - 1].to_vec();
    let mut summed = TWO_LINES.to_vec();
    *summed.last_mut().unwrap() ^= 1;
    let mut trailed = TWO_LINES.to_vec();
    trailed.push(0);

    for bytes in [vec![], b"not zstd".to_vec(), cut, summed, trailed] {
        let lines = Segment::numbered(1, bytes.clone()).lines();
        assert_eq!(lines, Err(Unread::Unopened), "{bytes:?}");
    }
}

/// A frame that asks for a window wider than a segment may open to is not read.
///
/// Scenario: [`WIDE_WINDOW`], whose frame asks for a window of 128 MiB, past the 64 MiB of [`Segment::LONGEST`].
///
/// Expected behavior:
/// - it is unopened.
#[test]
fn a_frame_that_asks_for_too_wide_a_window_is_not_read() {
    let lines = Segment::numbered(1, WIDE_WINDOW.to_vec()).lines();

    assert_eq!(lines, Err(Unread::Unopened));
}

/// A segment may open to as much as its bound, and to no byte more.
///
/// Scenario: [`FULL`], which opens to 64 MiB of lines, and [`OVER`], which opens to a byte more.
///
/// Expected behavior:
/// - [`FULL`] reads as its 64 lines;
/// - [`OVER`] is oversized.
#[test]
fn a_segment_opens_to_its_bound_and_no_more() {
    let full = Segment::numbered(1, FULL.to_vec()).lines();
    let over = Segment::numbered(1, OVER.to_vec()).lines();

    assert_eq!(Segment::LONGEST, 64 * 1024 * 1024);
    assert_eq!(full.map(|lines| lines.len()), Ok(64));
    assert_eq!(over, Err(Unread::Oversized));
}

/// Returns a Zstandard frame of `blocks` blocks of one byte repeated 128 KiB times, behind a window of a mebibyte and with no checksum, as Zstandard's format states one: its magic number, a header that names only its window, and each block's header of three bytes, the last block marked, then its one byte.
fn repeated(blocks: usize) -> Vec<u8> {
    let mut frame = vec![0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x50];
    for at in 1..=blocks {
        let last = u32::from(at == blocks);
        let header = ((128 * 1024) << 3) | (1 << 1) | last;
        frame.extend_from_slice(&header.to_le_bytes()[..3]);
        frame.push(b'a');
    }
    frame
}

/// A segment that opens to more than its bound is refused as it opens, never once it has opened.
///
/// Scenario: a segment of 131,072 blocks that each repeat one byte 128 KiB times: half a mebibyte that opens to 16 GiB. A reader that held what it opened and judged it after the last frame would fill memory for longer than a test may run.
///
/// Expected behavior:
/// - it is oversized, refused once it has opened to a little more than [`Segment::LONGEST`].
#[test]
fn a_segment_is_refused_as_it_opens_past_its_bound() {
    let bytes = repeated(128 * 1024);

    let lines = Segment::numbered(1, bytes.clone()).lines();

    assert_eq!(bytes.len(), 6 + 4 * 128 * 1024);
    assert_eq!(lines, Err(Unread::Oversized));
}

/// A line may be as long as its bound, and no byte longer.
///
/// Scenario: [`LINE_LONGEST`], a line of a mebibyte before its newline, and [`LINE_OVER`], of a byte more.
///
/// Expected behavior:
/// - the first reads as one item;
/// - the second is oversized at its line 1.
#[test]
fn a_line_is_as_long_as_its_bound_and_no_longer() {
    let longest = Segment::numbered(1, LINE_LONGEST.to_vec()).lines();
    let over = Segment::numbered(1, LINE_OVER.to_vec()).lines();

    assert_eq!(Line::LONGEST, 1024 * 1024);
    assert_eq!(longest.map(|lines| lines.len()), Ok(1));
    assert_eq!(over, Err(Unread::LineOversized(1)));
}

/// A last line without its newline is read, and a segment of no lines reads as none.
///
/// Scenario: a segment whose last line has no newline, and one that opens to nothing.
///
/// Expected behavior:
/// - the first reads as its two items;
/// - the second reads as no line.
#[test]
fn a_last_line_may_lack_its_newline() {
    let unended = segment("{\"item\":1}\n{\"item\":2}").lines();
    let none = segment("").lines();

    assert_eq!(
        unended,
        Ok(vec![Line::Item(json!(1)), Line::Item(json!(2))])
    );
    assert_eq!(none, Ok(vec![]));
}

/// A line that does not parse leaves the whole segment unread, and says which line.
///
/// Scenario: segments whose second line is empty, is no JSON, is not UTF-8, and is no line.
///
/// Expected behavior:
/// - each is no line at its line 2.
#[test]
fn a_line_that_does_not_parse_leaves_the_segment_unread() {
    let not_text = compress_to_vec(&b"{\"item\":1}\n\xff\n"[..], CompressionLevel::Fastest);
    let segments = [
        segment("{\"item\":1}\n\n{\"item\":2}\n"),
        segment("{\"item\":1}\nnot json\n"),
        Segment::numbered(1, not_text),
        segment("{\"item\":1}\n{\"note\":1}\n"),
    ];

    for one in segments {
        assert_eq!(one.lines(), Err(Unread::NotALine(2)), "{one:?}");
    }
}
