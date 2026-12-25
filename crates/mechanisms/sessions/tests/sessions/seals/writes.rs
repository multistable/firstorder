// SPDX-License-Identifier: Apache-2.0
//! What a sealing writes, under which names and in which order, and what it leaves as it is: the manifest last and only where absent, and the sealing asked again after any write.

use firstorder_sessions::{Found, Manifest, Names, Rule, Rules, Sealed, Sealing, Segment, sealing};

use super::given::{NAME, Store, apply, found, seal, segment, whole, writes};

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
