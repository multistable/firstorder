// SPDX-License-Identifier: Apache-2.0
//! The rules that oxlint's settings name, beside their planted faults.

use std::path::Path;

/// Every rule that oxlint's settings switch on by name has a planted fault.
///
/// Scenario: the lines of `.oxlintrc.jsonc` that name a rule, and set it to anything but `off`, are read beside the folders of the planted faults of TypeScript.
///
/// Expected behavior:
/// - each such rule has its folder, and there are such rules.
#[test]
fn every_rule_that_oxlint_switches_on_by_name_has_a_planted_fault() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let settings = std::fs::read_to_string(here.join("../../.oxlintrc.jsonc")).unwrap();
    let named = settings.lines().filter_map(|line| {
        let (rule, value) = line.trim().strip_prefix('"')?.split_once("\": ")?;
        let (_, rule) = rule.split_once('/')?;
        (!value.starts_with("\"off\"")).then_some(rule)
    });
    let named: Vec<&str> = named.collect();

    let without: Vec<&&str> = named
        .iter()
        .filter(|rule| !here.join("planted/typescript").join(rule).is_dir())
        .collect();

    assert_eq!(without, Vec::<&&str>::new());
    assert!(named.len() > 5, "{named:?}");
}
