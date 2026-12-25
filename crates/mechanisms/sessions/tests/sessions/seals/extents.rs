// SPDX-License-Identifier: Apache-2.0
//! How much of a session its seal holds: whole, partial or empty, and what its transcript and its index then say.

use firstorder_sessions::{
    Digest, Extent, Found, Manifest, Names, Rules, Sealed, Sealing, Segment, sealing,
};

use super::given::{NAME, Store, apply, manifest, seal, segment, whole};

/// A whole session is sealed whole: its redacted lines in its transcript, where each segment's lines stand in its index, and what it is in its manifest.
///
/// Scenario: a session of two segments, numbered 1 and 2, the first with an item that holds a made-up credential, the second with the session's one end; sealed under the binary's rules.
///
/// Expected behavior:
/// - the transcript, the index and the manifest are written, under the caller's name and the rules' digest, the transcript and the index each at a name that holds its digest;
/// - the transcript that the manifest names reads as the session's lines, the credential blanked;
/// - the index says that segment 1 holds lines 1 and 2 from byte 0, and segment 2 line 3 from the byte after them;
/// - the manifest says the rules' digest, `whole`, each segment's digest, and the digests of the transcript and the index, in that order.
#[test]
fn a_whole_session_is_sealed_whole() {
    let (rules, segments) = (Rules::binary(), whole());
    let mut store = Store::new();

    let asked = seal(&mut store, &segments, &rules);

    let names = Names::of(NAME, rules.digest());
    let read = Manifest::read(&store[&names.manifest()]).unwrap();
    let transcript = &store[&names.transcript(&read)];
    let lines: Vec<String> = Segment::numbered(1, transcript.clone())
        .lines()
        .unwrap()
        .iter()
        .map(firstorder_sessions::Line::written)
        .collect();
    let first = "{\"item\":\"[redacted:github-token]\"}\n{\"item\":2}\n";
    let index = format!(
        "{{\"segments\":[{{\"number\":1,\"first\":1,\"count\":2,\"offset\":0}},{{\"number\":2,\"first\":3,\"count\":1,\"offset\":{}}}]}}",
        first.len()
    );
    let manifest = format!(
        "{{\"rules\":\"{}\",\"extent\":\"whole\",\"inputs\":[{{\"number\":1,\"digest\":\"{}\"}},{{\"number\":2,\"digest\":\"{}\"}}],\"transcript\":\"{}\",\"index\":\"{}\"}}",
        rules.digest(),
        Digest::of(segments[0].bytes()),
        Digest::of(segments[1].bytes()),
        Digest::of(transcript),
        Digest::of(index.as_bytes()),
    );
    let prefix = format!("sessions/one/{}/", rules.digest());
    assert_eq!(asked, Sealing::Sealed(Sealed::Same));
    assert_eq!(
        store.keys().cloned().collect::<Vec<_>>(),
        [
            format!("{prefix}index-{}.json", Digest::of(index.as_bytes())),
            format!("{prefix}manifest.json"),
            format!("{prefix}transcript-{}.jsonl.zst", Digest::of(transcript)),
        ]
    );
    assert_eq!(
        lines,
        [
            "{\"item\":\"[redacted:github-token]\"}",
            "{\"item\":2}",
            "{\"end\":{\"why\":\"closed\"}}"
        ]
    );
    assert_eq!(String::from_utf8_lossy(&store[&names.index(&read)]), index);
    assert_eq!(String::from_utf8_lossy(&store[&names.manifest()]), manifest);
}

/// A seal of a part of a session is partial.
///
/// Scenario: sessions with a segment missing between two; with the first missing; with one number given twice; with no end; with its end before its last line; with two ends; of one segment that does not open; of one segment of no line.
///
/// Expected behavior:
/// - each seal is partial: a session of which a segment was found is never empty, though no line of it was read.
#[test]
fn a_seal_of_a_part_is_partial() {
    let (item, end) = ("{\"item\":1}\n", "{\"end\":{\"why\":\"time\"}}\n");
    let sessions = [
        vec![segment(1, item), segment(3, end)],
        vec![segment(2, end)],
        vec![segment(1, item), segment(1, end)],
        vec![segment(1, item)],
        vec![segment(1, end), segment(2, item)],
        vec![segment(1, end), segment(2, end)],
        vec![Segment::numbered(1, b"no frame".to_vec())],
        vec![segment(1, "")],
    ];

    for (place, session) in sessions.iter().enumerate() {
        let asked = sealing(NAME, session, &Rules::binary(), &Found::default());
        assert_eq!(
            manifest(&asked).extent(),
            Extent::Partial,
            "session {place}"
        );
    }
}

/// A number given twice is sealed alike in either order: the segments are put in order by their numbers, then by their digests.
///
/// Scenario: two segments of one number, each with another item, given in one order and then in the other.
///
/// Expected behavior:
/// - the two sealings are the same, byte for byte;
/// - the seal is partial, and its inputs are in the order of their digests.
#[test]
fn a_number_given_twice_is_sealed_alike_in_either_order() {
    let (a, b) = (
        segment(1, "{\"item\":\"a\"}\n"),
        segment(1, "{\"item\":\"b\"}\n"),
    );
    let rules = Rules::binary();

    let one = sealing(NAME, &[a.clone(), b.clone()], &rules, &Found::default());
    let two = sealing(NAME, &[b.clone(), a.clone()], &rules, &Found::default());

    let mut digests = [Digest::of(a.bytes()), Digest::of(b.bytes())];
    digests.sort();
    let read = manifest(&one);
    let inputs: Vec<Digest> = read
        .inputs()
        .iter()
        .map(|input| input.digest.clone())
        .collect();
    assert_eq!(one, two);
    assert_eq!(read.extent(), Extent::Partial);
    assert_eq!(inputs, digests);
}

/// A segment that does not parse makes the seal partial, never a failure, and the index says which and why.
///
/// Scenario: a session whose first segment holds an item and whose second holds a line of no kind, then a third with the end.
///
/// Expected behavior:
/// - the seal is partial;
/// - its transcript holds the first and the third segments' lines;
/// - its index says that segment 2 was not read, at its line 1, as no line.
#[test]
fn a_segment_that_does_not_parse_makes_the_seal_partial() {
    let rules = Rules::binary();
    let session = [
        segment(1, "{\"item\":1}\n"),
        segment(2, "{\"note\":1}\n"),
        segment(3, "{\"end\":{\"why\":\"failed\"}}\n"),
    ];
    let mut store = Store::new();

    let asked = sealing(NAME, &session, &rules, &Found::default());
    apply(&mut store, &asked, usize::MAX);

    let (names, read) = (Names::of(NAME, rules.digest()), manifest(&asked));
    let transcript = store[&names.transcript(&read)].clone();
    let lines = Segment::numbered(1, transcript).lines();
    let index = "{\"segments\":[{\"number\":1,\"first\":1,\"count\":1,\"offset\":0},{\"number\":2,\"unread\":\"not_a_line\",\"line\":1},{\"number\":3,\"first\":2,\"count\":1,\"offset\":11}]}";
    assert_eq!(read.extent(), Extent::Partial);
    assert_eq!(lines.map(|lines| lines.len()), Ok(2));
    assert_eq!(String::from_utf8_lossy(&store[&names.index(&read)]), index);
}

/// A seal of nothing is empty, with a transcript of no line and an index of no segment.
///
/// Scenario: a session of which no segment was found.
///
/// Expected behavior:
/// - the seal is empty, from no input;
/// - its transcript reads as no line, and its index lists no segment.
#[test]
fn a_seal_of_nothing_is_empty() {
    let rules = Rules::binary();
    let mut store = Store::new();

    let asked = sealing(NAME, &[], &rules, &Found::default());
    apply(&mut store, &asked, usize::MAX);

    let (names, read) = (Names::of(NAME, rules.digest()), manifest(&asked));
    let lines = Segment::numbered(1, store[&names.transcript(&read)].clone()).lines();
    assert_eq!(read.extent(), Extent::Empty);
    assert_eq!(read.inputs(), []);
    assert_eq!(lines, Ok(vec![]));
    assert_eq!(
        String::from_utf8_lossy(&store[&names.index(&read)]),
        "{\"segments\":[]}"
    );
}
