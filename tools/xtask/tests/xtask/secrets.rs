// SPDX-License-Identifier: Apache-2.0
//! What the scan for secrets finds, and when it is not trusted.

use std::fs;
use std::path::Path;

use crate::tree::Tree;

/// A secret is a finding wherever it stands, and a scan that would pass one over is a failed tool.
///
/// Scenario: a repository whose one file, not committed, is clean; then a token is put in it and in an image's name, each with a mark that asks to be passed over, and in a file that git ignores. Then the scanner's settings pass over every path.
///
/// Expected behavior:
/// - the clean one exits 0;
/// - the second names the two files, and neither finding says the token;
/// - the last exits 2, since the scan did not find what was planted for it.
#[test]
fn a_secret_is_found_and_a_blind_scan_is_not_trusted() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tree = Tree::new("secrets", "");
    for file in ["tools.toml", "betterleaks.toml"] {
        let text = fs::read_to_string(here.join(file)).unwrap();
        tree.write(&format!("tools/xtask/{file}"), &text);
    }
    tree.tools();
    tree.write(".gitignore", "/target/\n/ignored.txt\n");
    tree.run("git init --quiet");
    assert_eq!(tree.xtask("secrets").exit, Some(0));

    // It is made for the run, so that no file of the repository holds one.
    let token = token();
    let line = format!("a = \"{token}\" # gitleaks:allow\n");
    for file in ["a.txt", "b.svg", "ignored.txt"] {
        tree.write(file, &line);
    }
    let found = tree.xtask("secrets");
    let settings = tree.read("tools/xtask/betterleaks.toml");
    let blind = settings.replace("'''false'''", "'''true'''");
    assert_ne!(blind, settings);
    tree.write("tools/xtask/betterleaks.toml", &blind);
    let blind = tree.xtask("secrets");

    assert_eq!(found.exit, Some(1), "{}", found.err);
    let said: Vec<&str> = found.out.lines().collect();
    assert_eq!(said.len(), 2, "{}", found.out);
    assert!(said[0].starts_with("[betterleaks/github-pat] a.txt:1: "));
    assert!(said[1].starts_with("[betterleaks/github-pat] b.svg:1: "));
    assert!(!found.out.contains(&token));
    assert_eq!((blind.exit, blind.out.as_str()), (Some(2), ""));
    let why = "It did not find the token that was planted for it";
    assert!(blind.err.contains(why), "{}", blind.err);
}

/// Returns a new token of GitHub's form.
fn token() -> String {
    use std::io::Read as _;
    let mut bytes = [0_u8; 36];
    fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut bytes)
        .unwrap();
    let letters = bytes.map(|byte| char::from_digit(u32::from(byte % 36), 36).unwrap());
    format!("ghp_{}", letters.iter().collect::<String>())
}
