// SPDX-License-Identifier: Apache-2.0
//! The rules that read TypeScript, beside their planted faults.

use std::path::Path;

use super::places;

/// Every rule that oxlint's settings switch on by name has a planted fault.
///
/// Scenario: the lines of `.oxlintrc.jsonc` that name a rule, and set it to anything but `off`, are read beside the folders of the planted faults of each family that the places put beside code, `ui/`'s among them.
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
        (!value.starts_with("\"off\"")).then_some(rule.to_owned())
    });
    let named: Vec<String> = named.collect();

    assert_eq!(without_a_fault(here, &named), Vec::<String>::new());
    assert!(named.len() > 5, "{named:?}");
}

/// Every rule of ours that reads TypeScript has a planted fault, in the folder of its id.
///
/// Scenario: the files of `tools/xtask/rules/` whose language is TypeScript are read beside the folders of the planted faults of each family that the places put beside code, each file by its id up to its first `.`, as a finding names it.
///
/// Expected behavior:
/// - each such rule has its folder, and there are such rules.
#[test]
fn every_rule_of_ours_that_reads_typescript_has_a_planted_fault() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = std::fs::read_dir(here.join("rules")).unwrap();
    let texts = files.map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
    let ours = texts.filter(|text| text.lines().any(|line| line == "language: tsx"));
    let ids = ours.filter_map(|text| {
        let id = text.lines().find_map(|line| line.strip_prefix("id: "))?;
        Some(id.split('.').next()?.to_owned())
    });
    let ids: Vec<String> = ids.collect();

    assert_eq!(without_a_fault(here, &ids), Vec::<String>::new());
    assert!(ids.len() > 5, "{ids:?}");
}

/// The rules that have no folder under the planted faults of any family that the places put beside code.
fn without_a_fault(here: &Path, rules: &[String]) -> Vec<String> {
    let planted = here.join("planted");
    let families = places::families();
    let faulted = |rule: &&String| {
        families
            .iter()
            .any(|faults| planted.join(faults).join(rule).is_dir())
    };
    let without = rules.iter().filter(|rule| !faulted(rule));
    without.cloned().collect()
}
