// SPDX-License-Identifier: Apache-2.0
//! How the rules of ours read a module's files: as Terraform reads them, however they are laid out.

use super::{MODULE, changed, found, moduled};
use crate::tree::placed;

/// The module's file of tests.
const TESTS: &str = "terraform/greeter/tests/plan.tftest.hcl";

/// A block that is written on one line, or whose brace a comment follows, is read as any other.
///
/// Scenario: `main.tf` gains a call on one line, from an address that nothing answers, and one with a comment after its brace; and the file of tests gains a run on one line, and one with a comment after its brace.
///
/// Expected behavior:
/// - the findings are TF-002's at each call and TF-003's at each run, and no other check's.
#[test]
fn a_block_on_one_line_or_with_a_comment_is_read() {
    let tree = moduled("modules-one-line", |tree| {
        let main = format!("{MODULE}/main.tf");
        let calls = "\nmodule \"one\" { source = \"https://registry.invalid/one.zip\" }\n\nmodule \"two\" { # elsewhere\n  source = \"https://registry.invalid/two.zip\"\n}\n";
        tree.write(&main, &format!("{}{calls}", tree.read(&main)));
        let runs = "\nrun \"makes\" {}\n\nrun \"applies\" { # by default\n}\n";
        tree.write(TESTS, &format!("{}{runs}", tree.read(TESTS)));
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("TF-002 {MODULE}/main.tf:13"),
            format!("TF-002 {MODULE}/main.tf:15"),
            format!("TF-003 {TESTS}:16"),
            format!("TF-003 {TESTS}:18"),
        ],
        "{found:?}"
    );
}

/// A value ends where a comment after it begins.
///
/// Scenario: the run says why it plans, in a comment beside `command = plan`.
///
/// Expected behavior:
/// - no check finds anything.
#[test]
fn a_value_ends_at_the_comment_after_it() {
    let tree = moduled("modules-comment", |tree| {
        changed(tree, TESTS, "= plan", "= plan # it makes nothing");
    });

    let found = found(&tree);

    assert_eq!(found, Vec::<String>::new());
}

/// Files of tests that hold no run are no test, and the module is refused at its folder, by no other check.
///
/// Scenario: the module's one file of tests holds its licence's line alone.
///
/// Expected behavior:
/// - the one finding is TF-004's, at the module's folder, and says that there is no `run`.
#[test]
fn a_module_whose_tests_hold_no_run_is_refused() {
    let tree = moduled("modules-no-run", |tree| {
        tree.write(TESTS, "# SPDX-License-Identifier: Apache-2.0\n");
    });

    let found = found(&tree);

    assert_eq!(placed(&found), [format!("TF-004 {MODULE}:1")], "{found:?}");
    assert!(found[0].contains("hold no `run`"), "{found:?}");
}

/// A file in Terraform's language as JSON is refused by its name, wherever it stands, and the module that holds it is neither validated nor tested.
///
/// Scenario: the module gains a file in JSON that calls a module from an address that nothing answers, and a file of tests in JSON whose one run applies; and a folder beside it, which holds nothing else, gains a file in JSON that opens nothing.
///
/// Expected behavior:
/// - the findings are TF-005's, at each of the three files, and no other check's.
#[test]
fn a_file_in_json_is_refused() {
    let call = "{ \"module\": { \"x\": { \"source\": \"https://registry.invalid/x.zip\" } } }\n";
    let tree = moduled("modules-json", |tree| {
        tree.write(&format!("{MODULE}/calls.tf.json"), call);
        let runs = "{ \"run\": { \"makes\": {} } }\n";
        tree.write(&format!("{MODULE}/tests/makes.tftest.json"), runs);
        tree.write("terraform/other/main.tf.json", "{}\n");
    });

    let found = found(&tree);

    assert_eq!(
        placed(&found),
        [
            format!("TF-005 {MODULE}/calls.tf.json:1"),
            format!("TF-005 {MODULE}/tests/makes.tftest.json:1"),
            "TF-005 terraform/other/main.tf.json:1".to_owned(),
        ],
        "{found:?}"
    );
}

/// A file that cannot be read as Terraform's language is refused by the rule that would read it, and the module that holds it is neither validated nor tested.
///
/// Scenario: `main.tf` and the file of tests each end in a block that nothing closes; `rules` runs, and then `validate` and `test`.
///
/// Expected behavior:
/// - `rules` finds TF-002 at the one file and TF-003 at the other, each saying that the file cannot be read;
/// - `validate` and `test` find nothing.
#[test]
fn a_file_that_cannot_be_read_is_refused() {
    let tree = moduled("modules-unread", |tree| {
        for file in [&format!("{MODULE}/main.tf"), TESTS] {
            tree.write(file, &format!("{}\nmodule \"x\" {{\n", tree.read(file)));
        }
    });

    let [rules, validate, test] =
        ["rules", "validate", "test"].map(|check| tree.xtask(&format!("modules {check}")));

    let said: Vec<&str> = rules.out.lines().collect();
    assert_eq!(said.len(), 2, "{}{}", rules.out, rules.err);
    for (line, opens) in said.iter().zip(["[TF-002] ", "[TF-003] "]) {
        assert!(line.starts_with(opens), "{line}");
        assert!(
            line.contains("The file cannot be read as Terraform's language"),
            "{line}"
        );
    }
    assert_eq!(
        (rules.exit, validate.exit, test.exit),
        (Some(1), Some(0), Some(0))
    );
}
