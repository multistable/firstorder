// SPDX-License-Identifier: Apache-2.0
//! What the tool says of each other tool's report.
//!
//! `tests/reports/<name>.txt` is what a tool printed of faults that were planted in this repository, with `{root}` in place of its folder and `/opt` in place of a person's own, and `<name>.findings.txt` is what is to be said of it.

use std::fs;

use crate::tree::Tree;

/// Each report: its name, the form and the other keys of its check, and the stream that it was printed on.
const REPORTS: [(&str, &str, u8); 6] = [
    ("clippy", "cargo\"", 1),
    ("rustdoc", "cargo\"", 1),
    ("cargo-lint", "cargo\"", 2),
    ("cargo-test", "cargo\"\nkind = \"test\"", 1),
    ("files", "files\"", 1),
    ("zizmor", "zizmor\"", 1),
];

/// What each tool prints of a fault becomes one finding, and nothing else that it prints does.
///
/// Scenario: each report is printed by a check that ends badly. Among the faults are a test that fails by an error that it returns, and for want of a panic; an example in the documentation; a file that does not parse; and a finding of zizmor whose primary place is not its first. Beside them stand warnings, sums, and lines that look like a fault's.
///
/// Expected behavior:
/// - the run exits 1, with the findings that are written beside the report: each at the file and the line that the tool names, or at the member where it names none, and with the tool's own help as its fix where it gives any, and first the help that gives the code to write.
#[test]
fn what_a_tool_prints_of_a_fault_becomes_a_finding() {
    for (name, form, stream) in REPORTS {
        let run = format!("run = \"sh says.sh said.txt 1 {stream}\"\nreport = \"{form}");
        let tree = Tree::new(
            &format!("report-{name}"),
            &format!(
                "[member.one]\nholds = \"\"\n[member.one.check.its]\n{run}\nfix = \"See `{{code}}`.\"\n"
            ),
        );
        let [report, findings] = ["txt", "findings.txt"].map(|kind| {
            let reports = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/reports");
            fs::read_to_string(format!("{reports}/{name}.{kind}")).unwrap()
        });
        tree.write("said.txt", &report);
        for file in [
            "crates/wire/src/lib.rs",
            "typescript/firstorder/generate.ts",
        ] {
            tree.write(file, "");
        }

        let said = tree.xtask("verify");

        assert_eq!(
            (said.exit, said.out),
            (Some(1), findings),
            "{name}: {}",
            said.err
        );
    }
}
