// SPDX-License-Identifier: Apache-2.0
//! Which members' checks ask for a pinned tool that one member alone runs.

use std::fs;

use crate::charts::bare;

/// Links each of the pinned tools of the checkout `$1` but Terraform and tflint.
const LINKS: &str = "mkdir -p target/tools
for kept in \"$1\"/target/tools/*; do
  [ \"${kept##*/}\" = bin ] || ln -s \"$kept\" target/tools/ || exit 9
done
cp -R -P \"$1\"/target/tools/bin target/tools/bin || exit 9
rm -f target/tools/bin/terraform target/tools/bin/tflint
";

/// A tool that the checks of one member alone run is asked for by that member's checks, and by no other's.
///
/// Scenario: a checkout has the repository's own members and pins, and each pinned tool in place but Terraform and tflint, which the member `terraform` alone runs. The checks that run no test are run of the member `charts`; then of the member `terraform`; then of every member; and the checkout is judged.
///
/// Expected behavior:
/// - the run of `charts` exits 0, with no finding and no failed tool;
/// - that of `terraform`, and that of every member, exit 2, and say that Terraform is not in place and what installs it;
/// - `doctor` names both tools.
#[test]
fn a_tool_of_one_member_is_asked_for_by_its_checks_alone() {
    let checkout = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let tree = bare("tools-whose");
    let pins = "tools/xtask/tools.toml";
    let pinned = fs::read_to_string(format!("{checkout}/{pins}")).unwrap();
    tree.write(pins, &pinned);
    tree.write("links.sh", LINKS);
    let linked = tree.run(&format!("sh links.sh {checkout}"));
    assert_eq!(linked.exit, Some(0), "{}", linked.err);

    let [charts, terraform, every] = [" --member charts", " --member terraform", ""]
        .map(|words| tree.xtask(&format!("verify --fast{words}")));
    let judged = tree.xtask("doctor").out;

    assert_eq!(charts.exit, Some(0), "{}", charts.err);
    let sum = "verify: no finding and no failed tool in 5 commands";
    assert!(charts.err.contains(sum), "{}", charts.err);
    for said in [terraform, every] {
        assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
        let opens = "tool `terraform` failed: `target/tools` does not hold `terraform` ";
        assert!(said.err.starts_with(opens), "{}", said.err);
        let fix = "fix: Run `cargo xtask doctor --install`.";
        assert!(said.err.contains(fix), "{}", said.err);
    }
    for tool in ["terraform", "tflint"] {
        assert!(
            judged.contains(&format!("does not hold `{tool}` ")),
            "{judged}"
        );
    }
}
