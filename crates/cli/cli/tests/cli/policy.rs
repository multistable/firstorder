// SPDX-License-Identifier: Apache-2.0
//! `policy check` as the command line reads its words, with judgements that stand in for the contexts'. What it answers of a folder is held by the built program's tests, in `crates/hosts/firstorder/`, which may read the disk.

use firstorder_cli::run;
use serde_json::Value;

use crate::stand_ins::{NoJudgements, NoRules};

/// Runs the words of `line`, parted by a space, with `judgements`, and returns the exit status and the one line printed, parsed.
fn answered(line: &str, judgements: &NoJudgements) -> (u8, Value) {
    let words: Vec<_> = line.split(' ').map(Into::into).collect();
    let mut output = Vec::new();
    let exit = run(
        &words,
        "1.2.3",
        &NoRules,
        judgements,
        std::io::empty(),
        &mut output,
    )
    .unwrap();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (exit, serde_json::from_str(&text).unwrap())
}

/// A line that gives `policy check` no folder, or more than one, is refused as a wrong command line, before anything is read.
///
/// Scenario: `policy check` is given no word, and then two.
///
/// Expected behavior:
/// - each is refused `usage`, naming `policy check` as the command, with no argument;
/// - what each offers to run next is `describe`, and each exits 2;
/// - the contexts were asked nothing.
#[test]
fn a_line_that_names_no_one_folder_is_refused_before_anything_is_read() {
    let judgements = NoJudgements::default();

    let met = [
        answered("policy check", &judgements),
        answered("policy check policy other", &judgements),
    ];

    for (exit, said) in met {
        assert_eq!(said["error"]["code"], "usage", "{said}");
        assert_eq!(said["command"], "firstorder policy check");
        assert!(said.get("args").is_none(), "{said}");
        assert_eq!(said["next_actions"][0]["command"], "firstorder describe");
        assert_eq!(exit, 2);
    }
    assert_eq!(judgements.asked.get(), 0);
}
