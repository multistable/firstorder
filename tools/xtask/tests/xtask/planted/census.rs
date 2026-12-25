// SPDX-License-Identifier: Apache-2.0
//! The rules that read TypeScript and CSS, beside their planted faults.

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
        (!value.starts_with("\"off\"")).then_some(rule.to_owned())
    });
    let named: Vec<String> = named.collect();

    assert_eq!(without_a_fault(here, &named), Vec::<String>::new());
    assert!(named.len() > 5, "{named:?}");
}

/// Every rule of ours that reads TypeScript has a planted fault, in the folder of its id.
///
/// Scenario: the files of `tools/xtask/rules/` whose language is TypeScript are read beside the folders of the planted faults of TypeScript, each file by its id up to its first `.`, as a finding names it.
///
/// Expected behavior:
/// - each such rule has its folder, and there are such rules.
#[test]
fn every_rule_of_ours_that_reads_typescript_has_a_planted_fault() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ids = reading(here, "tsx");

    assert_eq!(without_a_fault(here, &ids), Vec::<String>::new());
    assert!(ids.len() > 5, "{ids:?}");
}

/// Every rule of ours that reads CSS has a planted fault, in the folder of its id under `planted/css/`.
///
/// Scenario: the files of `tools/xtask/rules/` whose language is CSS are read beside the folders of the planted faults of CSS, each file by its id up to its first `.`, as a finding names it.
///
/// Expected behavior:
/// - each such rule has its folder, and the three of the design system's stylesheets are among them.
#[test]
fn every_rule_of_ours_that_reads_css_has_a_planted_fault() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ids = reading(here, "css");
    let planted = here.join("planted/css");

    let without: Vec<&String> = ids.iter().filter(|id| !planted.join(id).is_dir()).collect();

    assert_eq!(without, Vec::<&String>::new());
    let sheets = [
        "no-looping-animation",
        "shadow-on-buttons-only",
        "type-floor",
    ];
    assert!(
        sheets.iter().all(|id| ids.contains(&(*id).to_owned())),
        "{ids:?}"
    );
}

/// The ids, up to their first `.`, of the rules of `tools/xtask/rules/` whose language is `language`.
fn reading(here: &Path, language: &str) -> Vec<String> {
    let files = std::fs::read_dir(here.join("rules")).unwrap();
    let texts = files.map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap());
    let said = format!("language: {language}");
    let ours = texts.filter(|text| text.lines().any(|line| line == said));
    let ids = ours.filter_map(|text| {
        let id = text.lines().find_map(|line| line.strip_prefix("id: "))?;
        Some(id.split('.').next()?.to_owned())
    });
    ids.collect()
}

/// The rules that have no folder under `planted/typescript/`.
fn without_a_fault(here: &Path, rules: &[String]) -> Vec<String> {
    let planted = here.join("planted/typescript");
    let without = rules.iter().filter(|rule| !planted.join(rule).is_dir());
    without.cloned().collect()
}
