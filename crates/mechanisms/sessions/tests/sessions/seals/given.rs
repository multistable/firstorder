// SPDX-License-Identifier: Apache-2.0
//! What the seals' tests are given: a map that stands for a store, a session's segments, and a sealing applied as its caller applies it.
//!
//! The credential below is made up for a test, put together while the test runs.

use std::collections::BTreeMap;

use firstorder_sessions::{Found, Manifest, Names, Rules, Sealing, Segment, sealing};
use ruzstd::encoding::{CompressionLevel, compress_to_vec};

/// What stands for a store: the bytes written at each name.
pub(super) type Store = BTreeMap<String, Vec<u8>>;

/// The caller's name for the seal in every test.
pub(super) const NAME: &str = "sessions/one";

/// Returns the segment numbered `number` that holds `text`.
pub(super) fn segment(number: u64, text: &str) -> Segment {
    Segment::numbered(
        number,
        compress_to_vec(text.as_bytes(), CompressionLevel::Fastest),
    )
}

/// Returns a made-up GitHub token.
pub(super) fn token() -> String {
    let body: String = "MadeUpForATest".chars().cycle().take(36).collect();
    format!("{}{body}", "gh".to_owned() + "p_")
}

/// Returns a whole session of two segments: an item with a made-up credential and another item, then an end.
pub(super) fn whole() -> Vec<Segment> {
    let first = format!("{{\"item\":\"{}\"}}\n{{\"item\":2}}\n", token());
    vec![
        segment(1, &first),
        segment(2, "{\"end\":{\"why\":\"closed\"}}\n"),
    ]
}

/// Returns what `store` holds at the seal's names under `rules`: the names under its prefix, as a listing gives them, and the bytes at its manifest's name.
pub(super) fn found(store: &Store, rules: &Rules) -> Found {
    let names = Names::of(NAME, rules.digest());
    let prefix = names.prefix();
    Found {
        names: store
            .keys()
            .filter(|name| name.starts_with(prefix))
            .cloned()
            .collect(),
        manifest: store.get(&names.manifest()).cloned(),
    }
}

/// Returns the writes that `asked` asks for, in its order: each name, its bytes, and whether it is created only where absent.
pub(super) fn writes(asked: &Sealing) -> Vec<(String, Vec<u8>, bool)> {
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
        writes.push((names.transcript(manifest), bytes.clone(), false));
    }
    if let Some(bytes) = index {
        writes.push((names.index(manifest), bytes.clone(), false));
    }
    let written = manifest.written().into_bytes();
    writes.push((names.manifest(), written, true));
    writes
}

/// Applies `asked` to `store` as its caller does, making at most `count` writes, and returns how many it made.
pub(super) fn apply(store: &mut Store, asked: &Sealing, count: usize) -> usize {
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
pub(super) fn seal(store: &mut Store, segments: &[Segment], rules: &Rules) -> Sealing {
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
pub(super) fn manifest(asked: &Sealing) -> Manifest {
    match asked {
        Sealing::Write {
            names: _,
            transcript: _,
            index: _,
            manifest,
        } => Manifest::read(manifest.written().as_bytes()).unwrap(),
        Sealing::Sealed(sealed) => panic!("the seal is there already: {sealed:?}"),
    }
}
