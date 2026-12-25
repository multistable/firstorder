// SPDX-License-Identifier: Apache-2.0
//! A manifest, read as it was written.

use firstorder_sessions::{Found, Manifest, NotAManifest, Rules, sealing};

use super::given::{NAME, manifest, whole};

/// A manifest is read as it was written, a field it does not know passed over, and bytes that are no manifest are none.
///
/// Scenario: a whole session's manifest, as written, and with a field more; then no JSON, a manifest without its index, one whose digest is not lower-case hexadecimal, one whose digest is a digit short, one whose digest is a digit long, and one of an unknown extent.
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
        written.replace(&digest, &digest.chars().skip(1).collect::<String>()),
        written.replace(&digest, &format!("{digest}0")),
        written.replace("\"whole\"", "\"most\""),
    ] {
        assert_eq!(
            Manifest::read(broken.as_bytes()),
            Err(NotAManifest),
            "{broken}"
        );
    }
}
