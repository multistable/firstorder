// SPDX-License-Identifier: Apache-2.0
//! A session's sealing, applied to a map that stands for a store, as its caller applies it: the transcript and the index written in order, the manifest last and only where absent, and the sealing asked again after any write.
//!
//! The credential below is made up for a test, put together while the test runs.

use std::collections::BTreeMap;

use firstorder_sessions::{
    Digest, Extent, Found, Manifest, Names, NotAManifest, Rule, Rules, Sealed, Sealing, Segment,
    sealing,
};
use ruzstd::encoding::{CompressionLevel, compress_to_vec};

/// What stands for a store: the bytes written at each name.
type Store = BTreeMap<String, Vec<u8>>;

/// The caller's name for the seal in every test.
const NAME: &str = "sessions/one";

/// Returns the segment numbered `number` that holds `text`.
fn segment(number: u64, text: &str) -> Segment {
    Segment::numbered(
        number,
        compress_to_vec(text.as_bytes(), CompressionLevel::Fastest),
    )
}

/// Returns a made-up GitHub token.
fn token() -> String {
    let body: String = "MadeUpForATest".chars().cycle().take(36).collect();
    format!("{}{body}", "gh".to_owned() + "p_")
}

/// Returns a whole session of two segments: an item with a made-up credential and another item, then an end.
fn whole() -> Vec<Segment> {
    let first = format!("{{\"item\":\"{}\"}}\n{{\"item\":2}}\n", token());
    vec![
        segment(1, &first),
        segment(2, "{\"end\":{\"why\":\"closed\"}}\n"),
    ]
}

/// Returns what `store` holds at the seal's names under `rules`.
fn found(store: &Store, rules: &Rules) -> Found {
    let names = Names::of(NAME, rules.digest());
    Found {
        transcript: store.get(names.transcript()).cloned(),
        index: store.get(names.index()).cloned(),
        manifest: store.get(names.manifest()).cloned(),
    }
}

/// Returns the writes that `asked` asks for, in its order: each name, its bytes, and whether it is created only where absent.
fn writes(asked: &Sealing) -> Vec<(String, Vec<u8>, bool)> {
    let (names, transcript, index, manifest) = match asked {
        Sealing::Write {
            names,
            transcript,
            index,
            manifest,
        } => (names, transcript, index, manifest),
        Sealing::Sealed(_) => return vec![],
    };
    let mut writes = vec![];
    if let Some(bytes) = transcript {
        writes.push((names.transcript().to_owned(), bytes.clone(), false));
    }
    if let Some(bytes) = index {
        writes.push((names.index().to_owned(), bytes.clone(), false));
    }
    writes.push((names.manifest().to_owned(), manifest.clone(), true));
    writes
}

/// Applies `asked` to `store` as its caller does, making at most `count` writes, and returns how many it made.
fn apply(store: &mut Store, asked: &Sealing, count: usize) -> usize {
    let mut made = 0;
    for (name, bytes, only_where_absent) in writes(asked).into_iter().take(count) {
        if only_where_absent && store.contains_key(&name) {
            continue;
        }
        store.insert(name, bytes);
        made += 1;
    }
    made
}

/// Asks and applies until the seal is there, and returns the last sealing, which says it is.
fn seal(store: &mut Store, segments: &[Segment], rules: &Rules) -> Sealing {
    loop {
        let asked = sealing(NAME, segments, rules, &found(store, rules));
        match asked {
            Sealing::Sealed(_) => return asked,
            Sealing::Write {
                names: _,
                transcript: _,
                index: _,
                manifest: _,
            } => apply(store, &asked, usize::MAX),
        };
    }
}

/// Returns the manifest that a sealing that writes would write, as a reader reads it.
fn manifest(asked: &Sealing) -> Manifest {
    match asked {
        Sealing::Write {
            names: _,
            transcript: _,
            index: _,
            manifest,
        } => Manifest::read(manifest).unwrap(),
        Sealing::Sealed(sealed) => panic!("the seal is there already: {sealed:?}"),
    }
}

/// A whole session is sealed whole: its redacted lines in its transcript, where each segment's lines stand in its index, and what it is in its manifest.
///
/// Scenario: a session of two segments, numbered 1 and 2, the first with an item that holds a made-up credential, the second with the session's one end; sealed under the binary's rules.
///
/// Expected behavior:
/// - the transcript, the index and the manifest are written, under the caller's name and the rules' digest;
/// - the transcript reads as the session's lines, the credential blanked;
/// - the index says that segment 1 holds lines 1 and 2 from byte 0, and segment 2 line 3 from the byte after them;
/// - the manifest says the rules' digest, `whole`, each segment's digest, and the digests of the transcript and the index, in that order.
#[test]
fn a_whole_session_is_sealed_whole() {
    let (rules, segments) = (Rules::binary(), whole());
    let mut store = Store::new();

    let asked = seal(&mut store, &segments, &rules);

    let names = Names::of(NAME, rules.digest());
    let transcript = &store[names.transcript()];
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
    assert_eq!(asked, Sealing::Sealed(Sealed::Same));
    assert_eq!(
        store.keys().cloned().collect::<Vec<_>>(),
        [names.index(), names.manifest(), names.transcript()]
    );
    assert_eq!(
        lines,
        [
            "{\"item\":\"[redacted:github-token]\"}",
            "{\"item\":2}",
            "{\"end\":{\"why\":\"closed\"}}"
        ]
    );
    assert_eq!(String::from_utf8_lossy(&store[names.index()]), index);
    assert_eq!(String::from_utf8_lossy(&store[names.manifest()]), manifest);
}

/// A seal's names come from its caller's name and its rules' digest alone.
///
/// Scenario: the names of the seal `sessions/one` under a set of rules.
///
/// Expected behavior:
/// - they are the name, the digest and `transcript.jsonl.zst`, `index.json` and `manifest.json`, joined by `/`.
#[test]
fn a_seals_names_come_from_its_name_and_its_rules() {
    let rules = Rules::binary();

    let names = Names::of(NAME, rules.digest());

    let digest = rules.digest();
    assert_eq!(
        names.transcript(),
        format!("sessions/one/{digest}/transcript.jsonl.zst")
    );
    assert_eq!(names.index(), format!("sessions/one/{digest}/index.json"));
    assert_eq!(
        names.manifest(),
        format!("sessions/one/{digest}/manifest.json")
    );
}

/// A seal of a part of a session is partial.
///
/// Scenario: sessions with a segment missing between two; with the first missing; with one number given twice; with no end; with its end before its last line; with two ends.
///
/// Expected behavior:
/// - each seal is partial.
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

    let names = Names::of(NAME, rules.digest());
    let lines = Segment::numbered(1, store[names.transcript()].clone()).lines();
    let index = "{\"segments\":[{\"number\":1,\"first\":1,\"count\":1,\"offset\":0},{\"number\":2,\"unread\":\"not_a_line\",\"line\":1},{\"number\":3,\"first\":2,\"count\":1,\"offset\":11}]}";
    assert_eq!(manifest(&asked).extent(), Extent::Partial);
    assert_eq!(lines.map(|lines| lines.len()), Ok(2));
    assert_eq!(String::from_utf8_lossy(&store[names.index()]), index);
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

    let names = Names::of(NAME, rules.digest());
    let lines = Segment::numbered(1, store[names.transcript()].clone()).lines();
    assert_eq!(manifest(&asked).extent(), Extent::Empty);
    assert_eq!(manifest(&asked).inputs(), []);
    assert_eq!(lines, Ok(vec![]));
    assert_eq!(
        String::from_utf8_lossy(&store[names.index()]),
        "{\"segments\":[]}"
    );
}

/// The transcript and the index are written first, in that order, and the manifest last, only where absent.
///
/// Scenario: a whole session, of which nothing is sealed yet.
///
/// Expected behavior:
/// - the sealing replaces the transcript and then the index, and creates the manifest, under the seal's names.
#[test]
fn the_manifest_is_written_last() {
    let rules = Rules::binary();

    let asked = sealing(NAME, &whole(), &rules, &Found::default());

    let names = Names::of(NAME, rules.digest());
    let written: Vec<(String, bool)> = writes(&asked)
        .into_iter()
        .map(|(name, _, only_where_absent)| (name, only_where_absent))
        .collect();
    assert_eq!(
        written,
        [
            (names.transcript().to_owned(), false),
            (names.index().to_owned(), false),
            (names.manifest().to_owned(), true),
        ]
    );
}

/// A sealer stopped after any one of its writes finishes at its next try, with the same bytes, and until then there is no seal.
///
/// Scenario: for each count of writes from none to three, a sealer that makes that many and stops; then a sealer that asks again and goes on to the end.
///
/// Expected behavior:
/// - until the manifest is written, what is found has no manifest;
/// - each store ends holding the same bytes at the same names as a sealer that was never stopped.
#[test]
fn a_sealer_stopped_after_any_write_finishes_with_the_same_bytes() {
    let (rules, segments) = (Rules::binary(), whole());
    let mut never_stopped = Store::new();
    seal(&mut never_stopped, &segments, &rules);

    for writes in 0..=3 {
        let mut store = Store::new();
        let asked = sealing(NAME, &segments, &rules, &found(&store, &rules));
        let made = apply(&mut store, &asked, writes);

        assert_eq!(made, writes, "after {writes}");
        assert_eq!(
            found(&store, &rules).manifest.is_some(),
            writes == 3,
            "after {writes}"
        );
        seal(&mut store, &segments, &rules);
        assert_eq!(store, never_stopped, "after {writes}");
    }
}

/// What is there with other bytes is written again, and what is there with this seal's bytes is not.
///
/// Scenario: a store whose transcript's name holds other bytes, and whose index's name holds this seal's own index.
///
/// Expected behavior:
/// - the sealing writes the transcript, and then the manifest, and not the index;
/// - once applied, the store is as a seal from nothing leaves it.
#[test]
fn what_is_there_is_kept_only_where_it_is_this_seals() {
    let (rules, segments) = (Rules::binary(), whole());
    let mut clean = Store::new();
    seal(&mut clean, &segments, &rules);
    let names = Names::of(NAME, rules.digest());
    let mut store = Store::new();
    store.insert(names.transcript().to_owned(), b"other bytes".to_vec());
    store.insert(names.index().to_owned(), clean[names.index()].clone());

    let asked = sealing(NAME, &segments, &rules, &found(&store, &rules));
    apply(&mut store, &asked, usize::MAX);

    let written: Vec<String> = writes(&asked)
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    assert_eq!(written, [names.transcript(), names.manifest()]);
    assert_eq!(store, clean);
}

/// A second seal of the same session under the same rules writes nothing.
///
/// Scenario: a whole session, sealed; then sealed again, with its segments given in another order.
///
/// Expected behavior:
/// - the second sealing is that the seal is there, the same;
/// - the store is unchanged.
#[test]
fn a_second_seal_writes_nothing() {
    let (rules, segments) = (Rules::binary(), whole());
    let mut store = Store::new();
    seal(&mut store, &segments, &rules);
    let before = store.clone();
    let reversed: Vec<Segment> = segments.into_iter().rev().collect();

    let asked = sealing(NAME, &reversed, &rules, &found(&store, &rules));
    apply(&mut store, &asked, usize::MAX);

    assert_eq!(asked, Sealing::Sealed(Sealed::Same));
    assert_eq!(store, before);
}

/// A manifest that is there stands, though it is not what this seal would write, and nothing is written.
///
/// Scenario: a session sealed while it held one segment, then asked for again once a second segment is found.
///
/// Expected behavior:
/// - the sealing is that the seal is there, and another;
/// - the store is unchanged.
#[test]
fn a_manifest_there_stands_though_it_is_another() {
    let rules = Rules::binary();
    let mut store = Store::new();
    seal(&mut store, &[segment(1, "{\"item\":1}\n")], &rules);
    let before = store.clone();

    let asked = sealing(NAME, &whole(), &rules, &found(&store, &rules));
    apply(&mut store, &asked, usize::MAX);

    assert_eq!(asked, Sealing::Sealed(Sealed::Other));
    assert_eq!(store, before);
}

/// A seal under new rules stands beside the seal under the old, which it leaves as it was.
///
/// Scenario: a whole session sealed under the binary's rules, then under a set of one rule more.
///
/// Expected behavior:
/// - the store holds both seals, at six names;
/// - the old seal's three names hold what they held;
/// - the new manifest names the new rules' digest.
#[test]
fn a_seal_under_new_rules_stands_beside_the_old() {
    let (old, segments) = (Rules::binary(), whole());
    let mut rules = Rules::BINARY.to_vec();
    rules.push(Rule::new("added", "added_[a-z]{8}"));
    let new = Rules::of(&rules).unwrap();
    let mut store = Store::new();
    seal(&mut store, &segments, &old);
    let before = store.clone();

    seal(&mut store, &segments, &new);

    let names = Names::of(NAME, new.digest());
    let manifest = Manifest::read(&store[names.manifest()]).unwrap();
    assert_eq!(store.len(), 6);
    assert!(
        before
            .iter()
            .all(|(name, bytes)| store.get(name) == Some(bytes))
    );
    assert_eq!(manifest.rules(), new.digest());
    assert_ne!(new.digest(), old.digest());
}

/// A manifest is read as it was written, a field it does not know passed over, and bytes that are no manifest are none.
///
/// Scenario: a whole session's manifest, as written, and with a field more; then no JSON, a manifest without its index, one whose digest is not hexadecimal, and one of an unknown extent.
///
/// Expected behavior:
/// - the first two read as the manifest that was asked for;
/// - each of the others is no manifest.
#[test]
fn a_manifest_is_read_as_it_was_written() {
    let asked = sealing(NAME, &whole(), &Rules::binary(), &Found::default());
    let asked_for = manifest(&asked);
    let written = asked_for.written();
    let grown = written.replacen('{', "{\"later\":true,", 1);
    let digest = asked_for.index().to_string();

    assert_eq!(Manifest::read(written.as_bytes()), Ok(asked_for.clone()));
    assert_eq!(Manifest::read(grown.as_bytes()), Ok(asked_for));
    for broken in [
        "not json".to_owned(),
        written.replace(&format!(",\"index\":\"{digest}\""), ""),
        written.replace(&digest, &digest.to_uppercase()),
        written.replace("\"whole\"", "\"most\""),
    ] {
        assert_eq!(
            Manifest::read(broken.as_bytes()),
            Err(NotAManifest),
            "{broken}"
        );
    }
}
