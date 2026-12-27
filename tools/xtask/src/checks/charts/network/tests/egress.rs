// SPDX-License-Identifier: Apache-2.0
//! What a network policy lets its workload's pods out to: the destinations and the ports that each of its rules names, and those that the workload is given.

use super::{found, line, planted};

/// Returns the finding, at the front's policy, that says `what` of it.
fn of_the_front(what: &str) -> (u32, String) {
    let said = format!("The network policy `front` {what}.");
    (line("# the front's"), said)
}

/// Returns the finding, at the front's policy, that it does not let the front out at `port`, its database's.
fn unlet(port: u32) -> (u32, String) {
    of_the_front(&format!(
        "does not let the pods of the Deployment `front` out at port {port}, that of the address that `--database` gives them"
    ))
}

/// A workload's pods are let out only to destinations that each rule names, since a rule that names none reaches every address at its ports.
///
/// Scenario: three plants in the front's rule to the database: it gives no `to`; its `to` is an empty list; and its `to` holds nothing, as a template renders it of a value that is not there.
///
/// Expected behavior:
/// - each is refused at the front's policy, by that rule, and nothing else is.
#[test]
fn a_rule_that_lets_out_to_everywhere_is_refused() {
    let to = "- to: [{ipBlock: {cidr: 192.0.2.0/24}}]\n      ports: [{port: 6432, protocol: TCP}] # the front's database";
    let ports = "ports: [{port: 6432, protocol: TCP}]";
    let copies = [
        planted(to, &format!("- {ports}")),
        planted(to, &format!("- to: []\n      {ports}")),
        planted(to, &format!("- to:\n      {ports}")),
    ];

    let found = copies.map(|copy| found(&copy.unwrap()));

    let everywhere = vec![of_the_front(
        "lets out, by rule 1 of its `egress`, to everywhere, since it names no destination",
    )];
    assert_eq!(found, [everywhere.clone(), everywhere.clone(), everywhere]);
}

/// The port of the address that `--database` gives a workload is the one that the address names, Postgres' own where it names none, and one that cannot be read is refused.
///
/// Scenario: five plants in the front's address, where its policy lets it out at 6432: it names no port; its host is an IPv6 address, with the port 3354 and then with none; its port is no number; and it is no address, since it names no scheme.
///
/// Expected behavior:
/// - each port that the policy does not let out at is refused by its number, 5432 where the address names none;
/// - the port that is no number, and that of what is no address, are refused as ones that cannot be read.
#[test]
fn the_port_of_a_databases_address_is_read_of_the_address() {
    let copies = [
        ("front@db.invalid:6432", "front@db.invalid"),
        ("front@db.invalid:6432", "front@[2001:db8::1]:3354"),
        ("front@db.invalid:6432", "front@[2001:db8::1]"),
        ("front@db.invalid:6432", "front@db.invalid:port"),
        ("postgres://front@", "front@"),
    ];

    let found = copies.map(|(from, to)| found(&planted(from, to).unwrap()));

    let unread = of_the_front(
        "is of the Deployment `front`, whose `--database` is given an address whose port cannot be read",
    );
    assert_eq!(
        found,
        [
            vec![unlet(5432)],
            vec![unlet(3354)],
            vec![unlet(5432)],
            vec![unread.clone()],
            vec![unread],
        ]
    );
}

/// A workload's pods are let out only at ports that each rule names: the resolver's over both protocols, and that of the address that `--database` gives them.
///
/// Scenario: seven plants: the front's rule to the database names no port, and then has an entry that names none; that rule names 3354, where the address says 6432; the rule to the resolver leaves out UDP, and then TCP; the job is given an address at 3354 by its container's command; and the engine is given one by a container that starts its pods.
///
/// Expected behavior:
/// - a rule or an entry with no port is refused as letting out at every port, and the database's port, which no rule then names, is refused too;
/// - the wrong port is refused as the database's that no rule names;
/// - the resolver is refused at port 53 over the protocol left out;
/// - the job's and the engine's other address is refused at the policy of each, by its port.
#[test]
fn a_workload_not_let_out_as_the_rule_says_is_refused() {
    let database = "[{port: 6432, protocol: TCP}] # the front's database";
    let names = "[{port: 53, protocol: UDP}, {port: 53, protocol: TCP}] # the front's names";
    let copies = [
        planted(database, "[]"),
        planted(database, "[{protocol: TCP}]"),
        planted(database, "[{port: 3354, protocol: TCP}]"),
        planted(names, "[{port: 53, protocol: TCP}]"),
        planted(names, "[{port: 53, protocol: UDP}]"),
        planted(
            "args: [migrate, \"--database=postgres://migrate@db.invalid:6432",
            "command: [migrate, \"--database=postgres://migrate@db.invalid:3354",
        ),
        planted(
            "containers:\n        - name: engine\n          args: [serve, --database, \"postgres://engine@db.invalid:6432",
            "initContainers:\n        - name: engine\n          args: [serve, --database, \"postgres://engine@db.invalid:3354",
        ),
    ];

    let found = copies.map(|copy| found(&copy.unwrap()));

    let every = of_the_front(
        "lets out, by rule 1 of its `egress`, at every port, since it does not name each",
    );
    let unnamed = |over: &str| {
        of_the_front(&format!(
            "does not let the pods of the Deployment `front` out at port 53 over {over}, at which the cluster's resolver of names answers"
        ))
    };
    let other = |at: &str, policy: &str, workload: &str| {
        let said = format!(
            "The network policy `{policy}` does not let the pods of the {workload} out at port 3354, that of the address that `--database` gives them."
        );
        vec![(line(at), said)]
    };
    assert_eq!(
        found,
        [
            vec![every.clone(), unlet(6432)],
            vec![every, unlet(6432)],
            vec![unlet(6432)],
            vec![unnamed("UDP")],
            vec![unnamed("TCP")],
            other("# the job's", "migrate", "Job `migrate`"),
            other("# the engine's", "engine", "Deployment `engine`"),
        ]
    );
}
