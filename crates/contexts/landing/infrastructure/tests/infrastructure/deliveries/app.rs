// SPDX-License-Identifier: Apache-2.0
//! The manifest of the program's app at the forge, held to the events that the program reads, to the rights that the app may ask for, and to the one host that stands for its reader's.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::bodies::EVENTS;

/// The manifest, from which whoever runs the program registers an app.
const MANIFEST: &str = include_str!("../../../../../../../packaging/app/manifest.json");

/// The events that the forge sends to every app, and that none can ask for.
const UNASKED: [&str; 2] = ["installation", "installation_repositories"];

/// Each right that the app may ask for, with its level. Every team that installs the app approves the whole list, and is asked again for a right that is added or widened later.
const RIGHTS: [&str; 8] = [
    "actions: read",
    "checks: read",
    "contents: write",
    "deployments: read",
    "issues: read",
    "metadata: read",
    "pull_requests: write",
    "statuses: write",
];

/// Returns the manifest, read.
fn manifest() -> Value {
    serde_json::from_str(MANIFEST).unwrap()
}

/// Asserts that `those` holds each of `these`, and says of any that it lacks what `mend` says.
fn assert_each_is_in(these: &BTreeSet<String>, those: &BTreeSet<String>, mend: &str) {
    let lacking: Vec<&String> = these.difference(those).collect();
    assert!(lacking.is_empty(), "{lacking:?}: {mend}");
}

/// The app asks for each event that the program reads, and for no other.
///
/// Scenario: the events that the manifest asks for are held to those that the program reads, less the two that the forge sends to every app and that none can ask for; and then those to these.
///
/// Expected behavior:
/// - each event that is asked for is one that the program reads and must ask for;
/// - each event that the program reads and must ask for is asked for.
#[test]
fn the_app_asks_for_the_events_that_the_program_reads_and_for_no_other() {
    let manifest = manifest();
    let asked = manifest["default_events"].as_array().unwrap();
    let asked = asked.iter().map(|event| event.as_str().unwrap().to_owned());
    let asked: BTreeSet<String> = asked.collect();
    let read = EVENTS.into_iter().filter(|event| !UNASKED.contains(event));
    let read: BTreeSet<String> = read.map(str::to_owned).collect();

    assert_each_is_in(
        &asked,
        &read,
        "asked for, and the program does not read it, or the forge sends it unasked. Take it out of `default_events`, or read it in `src/deliveries/events.rs`.",
    );
    assert_each_is_in(
        &read,
        &asked,
        "read by the program, and not asked for. Add it to `default_events`, and look up which right it needs.",
    );
}

/// The app asks for the rights that are listed here, each at its level, and for no other.
///
/// Scenario: the rights that the manifest asks for, each with its level, are held to the list that is written out here; and then the list to them.
///
/// Expected behavior:
/// - each right that is asked for is on the list at that level;
/// - each right on the list is asked for at its level.
#[test]
fn the_app_asks_for_the_listed_rights_and_for_no_other() {
    let manifest = manifest();
    let asked = manifest["default_permissions"].as_object().unwrap();
    let asked = asked.iter();
    let asked = asked.map(|(right, level)| format!("{right}: {}", level.as_str().unwrap()));
    let asked: BTreeSet<String> = asked.collect();
    let listed = RIGHTS.map(str::to_owned).into();

    assert_each_is_in(
        &asked,
        &listed,
        "asked for, and not on the list. Every team that installed the app would have to approve it: take it out of `default_permissions`, or add it here and to the table of `packaging/app/README.md`, with what needs it.",
    );
    assert_each_is_in(
        &listed,
        &asked,
        "on the list, and not asked for. Put it back in `default_permissions`, or, where nothing needs it any more, take it off here and out of the table of `packaging/app/README.md`.",
    );
}

/// Both addresses that the forge calls stand on the host that the page's command replaces with its reader's.
///
/// Scenario: the address of the app's deliveries, and the list of the addresses that a consent may come back to, are read from the manifest.
///
/// Expected behavior:
/// - the first is the program's path for this forge's deliveries, on `firstorder.example`;
/// - the list holds one address, the path for this forge's consents, on that same host.
#[test]
fn both_addresses_stand_on_the_host_that_stands_for_the_readers() {
    let manifest = manifest();
    let mend = "The command in `packaging/app/README.md` puts the reader's host in place of `firstorder.example` alone: on another host, the app of whoever registers one would call that host.";

    assert_eq!(
        manifest["hook_attributes"]["url"], "https://firstorder.example/v1/deliveries/github",
        "{mend}"
    );
    assert_eq!(
        manifest["callback_urls"],
        json!(["https://firstorder.example/v1/installations/callback/github"]),
        "{mend}"
    );
}
