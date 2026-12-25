// SPDX-License-Identifier: Apache-2.0
//! The sealing (of a session): what to write for its seal, from its segments, the rules and what was found at the seal's names: the transcript and the index first, then the manifest, created only where absent.

use ruzstd::encoding::{CompressionLevel, compress_to_vec};

use crate::seal::{index, session};
use crate::{Digest, Manifest, Names, Rules, Segment};

/// What was found at a seal's three names, as a caller read it: each one's bytes, or none where nothing was there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The bytes at the transcript's name.
    pub transcript: Option<Vec<u8>>,
    /// The bytes at the index's name.
    pub index: Option<Vec<u8>>,
    /// The bytes at the manifest's name.
    pub manifest: Option<Vec<u8>>,
}

/// The sealing (of a session): what to do for its seal. Its caller applies it as it is and chooses nothing: it writes the transcript, where there is one to write, then the index, likewise, each replacing whatever is at its name; then it creates the manifest only where nothing is at its name; and where that create finds a manifest there already, it reads the seal's names again and asks again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sealing {
    /// The seal is not there yet: write these, the manifest last.
    Write {
        /// The seal's names.
        names: Names,
        /// The transcript's bytes, or none where they are what was found.
        transcript: Option<Vec<u8>>,
        /// The index's bytes, or none where they are what was found.
        index: Option<Vec<u8>>,
        /// The manifest's bytes, to be created only where nothing is at its name; [`Manifest::read`] reads what they say.
        manifest: Vec<u8>,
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
    let manifest = manifest.written().into_bytes();
    if let Some(there) = &found.manifest {
        let same = if *there == manifest {
            Sealed::Same
        } else {
            Sealed::Other
        };
        return Sealing::Sealed(same);
    }
    // What is there already counts as written only where it is these bytes.
    let unless_found =
        |bytes: Vec<u8>, there: &Option<Vec<u8>>| (there.as_ref() != Some(&bytes)).then_some(bytes);
    Sealing::Write {
        names: Names::of(name, rules.digest()),
        transcript: unless_found(transcript, &found.transcript),
        index: unless_found(index, &found.index),
        manifest,
    }
}
