// SPDX-License-Identifier: Apache-2.0
//! What a sealing writes, under which names and in which order, and what it leaves as it is: the manifest last and only where absent, and the sealing asked again after any write.

use firstorder_sessions::{
    Digest, Found, Manifest, Names, Rule, Rules, Sealed, Sealing, Segment, sealing,
};

use super::given::{NAME, Store, apply, found, manifest, seal, segment, whole, writes};

/// A seal's names come from its caller's name and its rules' digest, and its transcript's and its index's from their own digests, which its manifest holds.
///
/// Scenario: the names of the seal `sessions/one` under a set of rules, of a whole session's manifest.
///
/// Expected behavior:
/// - every name begins with the caller's name and the rules' digest, each followed by `/`;
/// - the manifest's is `manifest.json` after them, the transcript's `transcript-`, its digest and `.jsonl.zst`, and the index's `index-`, its digest and `.json`.
#[test]
fn a_seals_names_come_from_its_name_and_its_rules() {
    let rules = Rules::binary();
    let read = manifest(&sealing(NAME, &whole(), &rules, &Found::default()));

    let names = Names::of(NAME, rules.digest());

    let digest = rules.digest();
    assert_eq!(names.prefix(), format!("sessions/one/{digest}/"));
    assert_eq!(
        names.manifest(),
        format!("sessions/one/{digest}/manifest.json")
    );
    assert_eq!(
        names.transcript(&read),
        format!(
            "sessions/one/{digest}/transcript-{}.jsonl.zst",
            read.transcript()
        )
    );
    assert_eq!(
        names.index(&read),
        format!("sessions/one/{digest}/index-{}.json", read.index())
    );
}

/// The same segments name the same transcript and index, and other segments other ones, under one manifest's name.
///
/// Scenario: a whole session sealed twice, its segments given in two orders, and a part of it sealed once, under one set of rules, with nothing there.
///
/// Expected behavior:
/// - the two sealings of the whole name the same transcript and the same index;
/// - the sealing of the part names another transcript and another index;
/// - all three name the same manifest.
#[test]
fn the_same_segments_name_the_same_objects_and_others_other_ones() {
    let rules = Rules::binary();
    let reversed: Vec<Segment> = whole().into_iter().rev().collect();
    let part = [segment(1, "{\"item\":1}\n")];
    let named = |segments: &[Segment]| -> Vec<String> {
        let asked = sealing(NAME, segments, &rules, &Found::default());
        writes(&asked)
            .into_iter()
            .map(|(name, _, _)| name)
            .collect()
    };

    let (one, two, other) = (named(&whole()), named(&reversed), named(&part));

    assert_eq!(one, two);
    assert_ne!(one[0], other[0]);
    assert_ne!(one[1], other[1]);
    assert_eq!(one[2], other[2]);
}

/// The transcript and the index are written first, in that order, and the manifest last, only where absent.
///
/// Scenario: a whole session, of which nothing is sealed yet.
///
/// Expected behavior:
/// - the sealing writes the transcript and then the index, at the names that its manifest gives them, and creates the manifest.
#[test]
fn the_manifest_is_written_last() {
    let rules = Rules::binary();

    let asked = sealing(NAME, &whole(), &rules, &Found::default());

    let (names, read) = (Names::of(NAME, rules.digest()), manifest(&asked));
    let written: Vec<(String, bool)> = writes(&asked)
        .into_iter()
        .map(|(name, _, only_where_absent)| (name, only_where_absent))
        .collect();
    assert_eq!(
        written,
        [
            (names.transcript(&read), false),
            (names.index(&read), false),
            (names.manifest(), true),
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

/// What is there at this seal's own names is not written again, and what is there of another seal's counts for nothing.
///
/// Scenario: a store that holds, under the seal's prefix, another sealing's transcript and index, of a part of the session; and this seal's own index in one store, its own transcript in another.
///
/// Expected behavior:
/// - where its own index is there, the sealing writes the transcript and then the manifest, and not the index;
/// - where its own transcript is there, it writes the index and then the manifest, and not the transcript;
/// - once applied, each store is as a seal from nothing leaves it, beside the other sealing's two objects, which no manifest names.
#[test]
fn what_is_there_is_kept_only_where_it_is_this_seals() {
    let (rules, segments) = (Rules::binary(), whole());
    let mut clean = Store::new();
    seal(&mut clean, &segments, &rules);
    let (names, read) = (
        Names::of(NAME, rules.digest()),
        manifest(&sealing(NAME, &segments, &rules, &Found::default())),
    );
    let (transcript, index) = (names.transcript(&read), names.index(&read));
    let other = sealing(
        NAME,
        &[segment(1, "{\"item\":1}\n")],
        &rules,
        &Found::default(),
    );
    let others: Store = writes(&other)
        .into_iter()
        .filter(|(name, _, only_where_absent)| {
            !only_where_absent && name.starts_with(names.prefix())
        })
        .map(|(name, bytes, _)| (name, bytes))
        .collect();

    for (kept, rewritten) in [(&index, &transcript), (&transcript, &index)] {
        let mut store = others.clone();
        store.insert(kept.clone(), clean[kept].clone());

        let asked = sealing(NAME, &segments, &rules, &found(&store, &rules));
        apply(&mut store, &asked, usize::MAX);

        let written: Vec<String> = writes(&asked)
            .into_iter()
            .map(|(name, _, _)| name)
            .collect();
        let mut expected = clean.clone();
        expected.extend(others.clone());
        assert_eq!(others.len(), 2);
        assert_eq!(written, [rewritten.clone(), names.manifest()], "{kept}");
        assert_eq!(store, expected, "{kept}");
    }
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
    let manifest = Manifest::read(&store[&names.manifest()]).unwrap();
    assert_eq!(store.len(), 6);
    assert!(
        before
            .iter()
            .all(|(name, bytes)| store.get(name) == Some(bytes))
    );
    assert_eq!(manifest.rules(), new.digest());
    assert_ne!(new.digest(), old.digest());
}

/// Of two sealers at once, the manifest that is there names a transcript and an index that are there, each as it says.
///
/// Scenario: one sealer finds one segment of a session and another finds the whole session; each asks before either writes, then the first applies its sealing, then the second.
///
/// Expected behavior:
/// - the first's manifest is there, and the second's create of a manifest writes nothing;
/// - the transcript and the index that the manifest names hold bytes of the digests that it says;
/// - asked again, the first is sealed, the same, and the second sealed, another.
#[test]
fn of_two_sealers_at_once_the_manifest_there_names_what_is_there() {
    let (rules, all) = (Rules::binary(), whole());
    let part = [segment(1, "{\"item\":1}\n")];
    let mut store = Store::new();
    let first = sealing(NAME, &part, &rules, &found(&store, &rules));
    let second = sealing(NAME, &all, &rules, &found(&store, &rules));

    apply(&mut store, &first, usize::MAX);
    apply(&mut store, &second, usize::MAX);

    let names = Names::of(NAME, rules.digest());
    let read = Manifest::read(&store[&names.manifest()]).unwrap();
    let (transcript, index) = (names.transcript(&read), names.index(&read));
    let again = |segments: &[Segment]| sealing(NAME, segments, &rules, &found(&store, &rules));
    assert_eq!(read.inputs().len(), 1);
    assert_eq!(&Digest::of(&store[&transcript]), read.transcript());
    assert_eq!(&Digest::of(&store[&index]), read.index());
    assert_eq!(again(&part), Sealing::Sealed(Sealed::Same));
    assert_eq!(again(&all), Sealing::Sealed(Sealed::Other));
}
