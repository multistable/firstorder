// SPDX-License-Identifier: Apache-2.0
//! The region for which the program signs a login by a token, in the chart's rendered copies: which workloads are given it, held to the variable that the program reads first.

use serde_json::Value;

use super::health::RENDERED;
use super::keys::{containers, listed, passed, pods};

/// The host's own source, which names the variables that it reads the region from.
const LOGIN: &str =
    include_str!("../../../../../../../crates/hosts/firstorder/src/database/login.rs");

/// What stands in `login.rs` before the first of those variables.
const OPENING: &str = "const REGION_VARIABLES: [&str; 2] = [\"";

/// Returns the first variable that `login.rs` names, where it names one.
fn first() -> Option<&'static str> {
    let (_, after) = LOGIN.split_once(OPENING)?;
    after.split_once('"').map(|(variable, _)| variable)
}

/// Returns the text that a container of `pod` is given as the variable `name`.
fn given<'a>(pod: &'a Value, name: &str) -> Option<&'a str> {
    containers(pod)
        .flat_map(|container| listed(container, "env"))
        .find(|variable| variable["name"] == name)
        .and_then(|variable| variable["value"].as_str())
}

/// The front, the engine and the job before a roll-out are each given the region that the values name, by the variable that the program reads first, whether one of them logs in by a token or all three do; and none is where the values name none.
///
/// Scenario: the first of the variables that the host's `login.rs` names, and the three workloads of each rendered copy of the chart: that of the values by which all three log in by a token, that by which the job alone does, the chart's own, which name no region, and those whose region is a word that YAML reads as nothing, and by which none logs in so.
///
/// Expected behavior:
/// - `login.rs` names a variable, and the test says so where none is found;
/// - in each copy whose values name a region, each of the three workloads is given it whole, as a text;
/// - in the copy of the chart's own values, none is given that variable;
/// - as many workloads of each copy log in by a token as its values say.
#[test]
fn each_workload_is_given_the_region_that_the_values_name() {
    let variable = first();
    let copies = RENDERED.map(|(name, copy)| (name, pods(copy)));

    let variable = variable.expect("`login.rs` names no variable in `REGION_VARIABLES`");
    for ((name, pods), (region, by_token)) in copies.iter().zip([
        (Some("eu-west-2"), 3),
        (Some("us-east-1"), 1),
        (None, 0),
        (Some("null"), 0),
    ]) {
        let pods = pods.as_deref();
        let pods = pods.unwrap_or_else(|| panic!("`{name}` does not read as YAML"));
        let regions: Vec<_> = pods.iter().map(|pod| given(pod, variable)).collect();
        assert_eq!(regions, [region; 3], "`{name}`: `{variable}`");
        let token = |pod: &&Value| passed(pod, "--database-login") == Some("token");
        assert_eq!(pods.iter().filter(token).count(), by_token, "`{name}`");
    }
}
