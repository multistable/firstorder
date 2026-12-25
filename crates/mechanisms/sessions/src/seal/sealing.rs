// SPDX-License-Identifier: Apache-2.0
//! The sealing (of a session): what to write for its seal, from its segments, the rules and what was found at the seal's names: the transcript and the index first, each at a name that holds its own digest, then the manifest, created only where absent.

use std::collections::BTreeSet;

use ruzstd::encoding::{CompressionLevel, compress_to_vec};

use crate::seal::{index, session};
use crate::{Digest, Manifest, Names, Rules, Segment};

/// What was found at a seal's names, as a caller read them: the names that a listing of [`Names::prefix`] gave, and the bytes at the manifest's name, or none where nothing was there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The names that a listing of the seal's prefix gave.
    pub names: BTreeSet<String>,
    /// The bytes at the manifest's name.
    pub manifest: Option<Vec<u8>>,
}

/// The sealing (of a session): what to do for its seal. Its caller applies it as it is and chooses nothing: it writes the transcript, where there is one to write, at [`Names::transcript`] of the manifest, then the index, likewise, by replace or by create, since such a name holds the same bytes whoever writes it; then it creates the manifest's [`Manifest::written`] bytes at [`Names::manifest`] only where nothing is at that name; and where that create finds a manifest there already, it lists and reads the seal's names again and asks again. A transcript or an index that no manifest names, such as a sealer's that lost to another's manifest, is no part of any seal, and is its caller's to remove.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sealing {
    /// The seal is not there yet: write these, the manifest last.
    Write {
        /// The seal's names.
        names: Names,
        /// The transcript's bytes, or none where a listing found its name.
        transcript: Option<Vec<u8>>,
        /// The index's bytes, or none where a listing found its name.
        index: Option<Vec<u8>>,
        /// The manifest, whose written bytes are to be created only where nothing is at its name, and which names the transcript and the index.
        manifest: Manifest,
    },
    /// A manifest is there, so the seal is, and nothing is to be written: a manifest is never replaced.
    Sealed(Sealed),
}

/// How a manifest that is there compares with the one that this seal would write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sealed {
    /// It is the same, byte for byte.
    Same,
    /// It is another: the seal was made from other segments, or by another compressor, and it stands as it is.
    Other,
}

/// Returns the sealing of the session that its caller names `name`, of `segments`, in any order, under `rules`, given what was `found` at its seal's names. It reads nothing and writes nothing: the same arguments always give the same sealing, byte for byte.
#[must_use]
pub fn sealing(name: &str, segments: &[Segment], rules: &Rules, found: &Found) -> Sealing {
    let session = session::read(segments, rules);
    let transcript = compress_to_vec(session.text.as_bytes(), CompressionLevel::Fastest);
    let index = index::written(&session.entries).into_bytes();
    let manifest = Manifest::new(
        rules.digest().clone(),
        session.extent,
        session.inputs,
        Digest::of(&transcript),
        Digest::of(&index),
    );
    if let Some(there) = &found.manifest {
        let same = if there.as_slice() == manifest.written().as_bytes() {
            Sealed::Same
        } else {
            Sealed::Other
        };
        return Sealing::Sealed(same);
    }
    let names = Names::of(name, rules.digest());
    // A name that holds a digest holds those bytes alone, so one that was found is written already.
    let unless_found =
        |bytes: Vec<u8>, name: String| (!found.names.contains(&name)).then_some(bytes);
    Sealing::Write {
        transcript: unless_found(transcript, names.transcript(&manifest)),
        index: unless_found(index, names.index(&manifest)),
        names,
        manifest,
    }
}
