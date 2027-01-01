// SPDX-License-Identifier: Apache-2.0
//! The manifest of the program's app at the forge, held whole: its events to those that the program reads, its rights to those that the app may ask for, its two addresses to the program's paths on the one host that stands for its reader's, and each other field to its value. And its page's command, held to the names that it writes into the address of the forge's form.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::bodies::read_events;

/// The manifest, from which whoever runs the program registers an app.
const MANIFEST: &str = include_str!("../../../../../../../packaging/app/manifest.json");

/// The page for whoever registers an app, whose one command prints the address of the forge's form, filled in from the manifest.
const PAGE: &str = include_str!("../../../../../../../packaging/app/README.md");

/// The events that the forge sends to every app, and that none can ask for.
const UNASKED: [&str; 2] = ["installation", "installation_repositories"];

/// Each right that the app may ask for, with its level. Every team that installs the app approves the whole list, and is asked again for a right that is added or widened later.
const RIGHTS: [&str; 9] = [
    "actions: read",
    "checks: read",
    "contents: write",
    "deployments: read",
    "issues: read",
    "members: read",
    "metadata: read",
    "pull_requests: write",
    "statuses: write",
];

/// Returns the manifest, read.
fn manifest() -> Value {
    serde_json::from_str(MANIFEST).unwrap()
}

/// Asserts that `among` holds each of `named`, and says of any that it lacks what `mend` says.
fn assert_each_is_in(named: &BTreeSet<String>, among: &BTreeSet<String>, mend: &str) {
    let lacking: Vec<&String> = named.difference(among).collect();
    assert!(lacking.is_empty(), "{lacking:?}: {mend}");
}

/// The app asks for each event that the program reads, and for no other.
///
/// Scenario: the events that the manifest asks for are held to every event of the closed set that the program reads, less the two that the forge sends to every app and that none can ask for; and then those to these.
///
/// Expected behavior:
/// - each event that is asked for is one that the program reads, and that an app must ask for;
/// - each event that the program reads and that an app must ask for is asked for.
#[test]
fn the_app_asks_for_the_events_that_the_program_reads_and_for_no_other() {
    let manifest = manifest();
    let asked = manifest["default_events"].as_array().expect(
        "the manifest lists the events that the app asks for in `default_events`, as the forge names that field",
    );
    let asked = asked.iter().map(|event| event.as_str().unwrap().to_owned());
    let asked: BTreeSet<String> = asked.collect();
    let read = read_events()
        .into_iter()
        .filter(|event| !UNASKED.contains(event));
    let read: BTreeSet<String> = read.map(str::to_owned).collect();

    assert_each_is_in(
        &asked,
        &read,
        "asked for, and the program does not read it, or the forge sends it unasked. Take it out of `default_events`, or read it: add it to `ReadEvent`, in `src/deliveries/events.rs`.",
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
    let asked = manifest["default_permissions"].as_object().expect(
        "the manifest gives the level of each right that the app asks for in `default_permissions`, as the forge names that field",
    );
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

/// Both addresses that the forge calls are the program's own paths, on the host that the page's command replaces with its reader's.
///
/// Scenario: the address of the app's deliveries, and the list of the addresses that a consent may come back to, are read from the manifest.
///
/// Expected behavior:
/// - the first is the program's path for this forge's deliveries, on `firstorder.example`;
/// - the list holds one address, the path for this forge's consents, on that same host.
#[test]
fn both_addresses_stand_on_the_host_that_stands_for_the_readers() {
    let manifest = manifest();
    let mend = "The command in `packaging/app/README.md` puts the reader's host in place of `firstorder.example`, and leaves the path as it stands. With another host or another path here, the forge would call the app of whoever registers one at an address that is not the program's. The page's third step gives both paths too.";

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

/// The page's command writes each name into the address as a program opens it, so no bare bracket stands there.
///
/// Scenario: the command is read from the page and is not run, since it needs `jq`: each name that it writes out, in its order. The name of each right is the manifest's own, which the command copies.
///
/// Expected behavior:
/// - they are the seven names of the forge's form, and the two that name a list end with their brackets encoded, as `%5B%5D`.
#[test]
fn the_pages_command_writes_no_bare_bracket_into_the_address() {
    let (_, command) = PAGE.split_once("```sh\n").unwrap();
    let (command, _) = command.split_once("```\n").unwrap();
    let names = command.split("asks(\"").skip(1);
    let names: Vec<&str> = names.map(|name| name.split_once('"').unwrap().0).collect();

    assert_eq!(
        names,
        [
            "url",
            "public",
            "webhook_active",
            "webhook_url",
            "callback_urls%5B%5D",
            "request_oauth_on_install",
            "events%5B%5D",
        ],
        "The command in `packaging/app/README.md` writes these names into the address as they stand. A program that is handed an address with a bare bracket may encode the whole of it once more, and the forge's form then opens wrongly filled in: write `[]` as `%5B%5D`."
    );
}

/// Beside its rights, its events and its two addresses, the manifest holds the four fields that the app's page speaks of, each with its value, and no other.
///
/// Scenario: the rights, the events and the two addresses are taken out of the manifest, each by the forge's name for it.
///
/// Expected behavior:
/// - what is left is the four fields with their values, so that a field that is added, gone or misspelt is seen.
#[test]
fn the_manifest_holds_the_four_other_fields_and_no_more() {
    let mut rest = manifest();
    let fields = rest.as_object_mut().unwrap();
    for held_above in ["default_permissions", "default_events", "callback_urls"] {
        fields.remove(held_above);
    }
    let hook = rest["hook_attributes"].as_object_mut().expect(
        "the manifest says where deliveries go, and that they are sent, in `hook_attributes`, as the forge names that field",
    );
    hook.remove("url");

    let four = json!({
        "url": "https://github.com/multistable/firstorder",
        "public": false,
        "hook_attributes": {"active": true},
        "request_oauth_on_install": true,
    });
    assert_eq!(
        rest, four,
        "Each of the four fields has a sentence in `packaging/app/README.md`, under `The other four fields`, that begins with its name. Put the field back as it was, or change its sentence there with this list."
    );
}
