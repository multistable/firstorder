// SPDX-License-Identifier: Apache-2.0
//! The line that the chart of a pool passes the program, as the program's own reader takes it and as the command runs by it: it is read from the chart's rendered copies, which the repository keeps beside the chart.

use std::collections::BTreeSet;
use std::ffi::OsString;

use firstorder_cli::testing::{answered_json, program, words};
use serde_json::{Value, json};

/// What the chart of a pool renders for two pools that each prove themselves by their pool's token.
const BY_TOKEN: [&str; 2] = [
    include_str!("../../../../../../charts/firstorder-pool/ci/rendered/example.yaml"),
    include_str!("../../../../../../charts/firstorder-pool/ci/rendered/yaml-words.yaml"),
];

/// What it renders from its own `values.yaml`, for a pool that proves itself by a token that its cluster issues.
const BY_CLUSTER: &str =
    include_str!("../../../../../../charts/firstorder-pool/ci/rendered/values.yaml");

/// Returns the words of the one list of `args` that `rendered` gives a container, in their order, and each word with no quotes around it.
fn passed(rendered: &str) -> Vec<OsString> {
    let lists: Vec<&str> = rendered.split(" args:\n").skip(1).collect();
    let [list] = lists.as_slice() else {
        panic!("{} lists of `args`, and not one", lists.len());
    };
    let word = |line: &str| Some(line.trim().strip_prefix("- ")?.trim_matches('"').into());
    list.lines().map_while(word).collect()
}

/// Returns each flag among `line`.
fn flags(line: &[OsString]) -> BTreeSet<&str> {
    let words = line.iter().map(|word| word.to_str().unwrap());
    words.filter(|word| word.starts_with("--")).collect()
}

/// Runs the words of `line` as the program's command, with a part that refuses `bug` where it is reached, and returns what it answers.
fn answered(line: &[OsString]) -> Value {
    let (_, said) = answered_json(&program(), line, std::io::empty()).unwrap();
    said
}

/// `pool run` starts by the line that its chart passes it, and takes no flag that the chart never passes; and a chart that renamed one would be told.
///
/// Scenario: the `args` of the runner are read from what the chart renders for two pools that give a pool's token, and from what it renders for one that its cluster proves, and each is run as a command, with a part that refuses `bug` once it is asked to run; the flags of the three together are held to those that `describe pool run` says; and the first is run again with `--sessions` written as `--session-values`.
///
/// Expected behavior:
/// - each of the first two reaches the part, which refuses it `bug`;
/// - the third is refused `usage` for `--identity-token`, which the program takes not yet, and for nothing else;
/// - the chart passes every flag that the command takes, and no other;
/// - with `--sessions` renamed, the line is refused `usage`, and the part is not reached.
#[test]
fn pool_run_starts_by_the_line_that_its_chart_passes_it() {
    let [first, second] = BY_TOKEN.map(passed);
    let third = passed(BY_CLUSTER);
    let renamed = passed(&BY_TOKEN[0].replace("--sessions", "--session-values"));

    for line in [&first, &second] {
        assert_eq!(answered(line)["error"]["code"], json!("bug"), "{line:?}");
    }

    let untaken = answered(&third);
    assert_eq!(untaken["error"]["code"], json!("usage"), "{untaken}");
    let argument = &untaken["error"]["details"]["argument"];
    assert_eq!(argument, &json!("--identity-token"), "{untaken}");

    let told = answered(&words("describe pool run"));
    let taken = told["result"]["command"]["flags"].as_array().unwrap();
    let taken: BTreeSet<&str> = taken
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    let charted: BTreeSet<&str> = flags(&first).union(&flags(&third)).copied().collect();
    assert_eq!(charted, taken);

    let refused = answered(&renamed);
    assert_eq!(refused["error"]["code"], json!("usage"), "{refused}");
}
