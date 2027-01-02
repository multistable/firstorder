// SPDX-License-Identifier: Apache-2.0
//! Each set that may grow, as every contract publishes it: open, saying what is done with a value that it does not know, and each set that is published closed named as closed; and a line that `serve`, `up`, `smoke` or `pool run` says, whose contract keeps a case that it does not know.

use firstorder_wire::board::Role;
use firstorder_wire::{Code, OpenAt, Sample, Saying, Time, Walked, generated};
use jiff::Timestamp;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, SERVE_SAYINGS, admits, definition, schema};

/// The definitions that a contract publishes closed, by the contract's path: sums that the program matches in full, and to which no newer program adds a case. An envelope is answered or refused, and a request for the feed is answered a page's lines or one refusal; a case's answer is a value or a refusal, and nothing else; a pull asked is found or not found, a pull as found is open, merged or closed, an account is a person's or a bot's, a condition holds, does not, or is not known to; a day of the week is one of seven; a piece's size is one of three steps of one scale; a session's conversation starts new, resumed or forked, and another way is another shape of the order; a claim's caller, and a return's, is its pool's active runner (of a pool) or is not; a returned attempt was lost in one of the four ways that only its runner (of a pool) knows, since the program finds every other loss itself; and a turn host says one of the six endings that it knows, since that a turn is lost is the program's word. A contract that is not named here publishes none closed.
const CLOSED: &[(&str, &[&str])] = &[
    ("contracts/describe.json", &["Envelope"]),
    ("contracts/listing.json", &["Envelope"]),
    ("contracts/skill-show.json", &["Envelope"]),
    ("contracts/skill-install.json", &["Envelope"]),
    ("contracts/dev-cases.json", &["Envelope", "CaseAnswer"]),
    (
        "contracts/dev-read.json",
        &["Envelope", "ForgeAnswer", "PullFound", "Account"],
    ),
    ("contracts/dev-guards.json", &["Envelope"]),
    ("contracts/policy-check.json", &["Envelope"]),
    ("contracts/receipt.json", &["Receipt"]),
    ("contracts/serve.json", &["Envelope"]),
    ("contracts/up.json", &["Envelope"]),
    ("contracts/smoke.json", &["Envelope"]),
    ("contracts/pool-run.json", &["Envelope"]),
    ("contracts/doctor.json", &["Envelope"]),
    ("contracts/card-view.json", &["Envelope"]),
    ("contracts/card-why.json", &["Envelope"]),
    ("contracts/cards-page.json", &["Envelope"]),
    ("contracts/asks-page.json", &["Envelope"]),
    ("contracts/ask-view.json", &["Envelope"]),
    ("contracts/committed.json", &["Envelope"]),
    ("contracts/feed.json", &["FeedAnswer"]),
    ("contracts/feed-page.json", &["Envelope"]),
    ("contracts/dev-replay.json", &["Envelope"]),
    ("contracts/migrate.json", &["Envelope"]),
    ("contracts/org-create.json", &["Envelope"]),
    ("contracts/org-invite.json", &["Envelope"]),
    ("contracts/org-list.json", &["Envelope"]),
    ("contracts/automation-create.json", &["Envelope"]),
    ("contracts/caller.json", &["Envelope"]),
    ("contracts/permission-list.json", &["Envelope"]),
    ("contracts/policy.json", &["Envelope"]),
    ("contracts/organisation-state.json", &["Envelope"]),
    ("contracts/boards.json", &["Holds"]),
    ("contracts/settings.json", &["Envelope", "Weekday", "Holds"]),
    ("contracts/tags.json", &["Holds"]),
    ("contracts/repositories.json", &["Holds"]),
    ("contracts/pools.json", &["Holds"]),
    ("contracts/plan.json", &["Size"]),
    ("contracts/work-order.json", &["ConversationStart"]),
    (
        "contracts/pool-runner.json",
        &["ClaimAnswer", "ReturnedLoss", "ReturnAnswer"],
    ),
    ("contracts/turn-host.json", &["ToldEnding"]),
];

/// Returns the names of the definitions of `root` that are published closed, those that list their values and the unions, and first the root's own title where the root is one. An `anyOf` is a union where each of its cases is a definition: one that gives the forms of one value, as a scalar's text and number, is none. A contract that defines nothing beside its root, as an id's, has no definition to name.
fn closed(root: &Value) -> Vec<&str> {
    let shut = |defined: &Value| {
        let cases = defined.get("anyOf").and_then(Value::as_array);
        defined.get("enum").is_some()
            || defined.get("oneOf").is_some()
            || cases.is_some_and(|cases| cases.iter().all(|case| case.get("$ref").is_some()))
    };
    let own = shut(root).then(|| root["title"].as_str().unwrap());
    let defined = root
        .get("$defs")
        .and_then(Value::as_object)
        .into_iter()
        .flatten();
    own.into_iter()
        .chain(
            defined
                .filter(|(_, defined)| shut(defined))
                .map(|(name, _)| name.as_str()),
        )
        .collect()
}

/// Returns the names that [`CLOSED`] gives the contract at `path`, none where it does not name it.
fn named_closed(path: &str) -> &'static [&'static str] {
    let named = CLOSED.iter().find(|(named, _)| *named == path);
    named.map_or(&[], |(_, names)| names)
}

/// Returns each schema at or below `node` that tells its known values.
fn told(node: &Value) -> Vec<&Value> {
    let below: Vec<&Value> = match node {
        Value::Object(fields) => fields.values().flat_map(told).collect(),
        Value::Array(items) => items.iter().flat_map(told).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    node.get("x-known-values")
        .map(|_| node)
        .into_iter()
        .chain(below)
        .collect()
}

/// Returns what the description `said` of a set says before its known values.
fn own(said: &str) -> &str {
    said.split_once("Known values: ")
        .map_or(said, |(own, _)| own)
}

/// How many sets that may grow each contract tells, in the order in which the crate writes them.
const OPEN: [(&str, usize); 55] = [
    ("contracts/describe.json", 4),
    ("contracts/listing.json", 0),
    ("contracts/skill-show.json", 0),
    ("contracts/skill-install.json", 0),
    ("contracts/dev-cases.json", 0),
    ("contracts/dev-read.json", 1),
    ("contracts/dev-guards.json", 1),
    ("contracts/events.json", 26),
    ("contracts/commands.json", 11),
    ("contracts/policy-check.json", 3),
    ("contracts/receipt.json", 0),
    ("contracts/serve.json", 0),
    ("contracts/serve-sayings.json", 2),
    ("contracts/up.json", 0),
    ("contracts/smoke.json", 1),
    ("contracts/pool-run.json", 1),
    ("contracts/doctor.json", 1),
    ("contracts/ready.json", 0),
    ("contracts/card-view.json", 20),
    ("contracts/card-why.json", 3),
    ("contracts/cards-page.json", 2),
    ("contracts/asks-page.json", 3),
    ("contracts/ask-view.json", 4),
    ("contracts/committed.json", 0),
    ("contracts/feed.json", 3),
    ("contracts/feed-page.json", 0),
    ("contracts/dev-replay.json", 1),
    ("contracts/migrate.json", 0),
    ("contracts/org-create.json", 0),
    ("contracts/org-invite.json", 0),
    ("contracts/org-list.json", 0),
    ("contracts/automation-create.json", 0),
    ("contracts/organisation-id.json", 0),
    ("contracts/caller.json", 1),
    ("contracts/permissions.json", 1),
    ("contracts/permission-list.json", 1),
    ("contracts/policy.json", 0),
    ("contracts/organisation-state.json", 0),
    ("contracts/boards.json", 3),
    ("contracts/settings.json", 2),
    ("contracts/tags.json", 5),
    ("contracts/repositories.json", 3),
    ("contracts/pools.json", 2),
    ("contracts/plan.json", 2),
    ("contracts/work-order.json", 2),
    ("contracts/pool-runner.json", 1),
    ("contracts/turn-host.json", 1),
    ("contracts/attempt-arrivals.json", 2),
    ("contracts/pool-sessions.json", 0),
    ("contracts/tokens.json", 1),
    ("contracts/delivery-arrival.json", 0),
    ("contracts/consent-arrival.json", 0),
    ("contracts/deliveries.json", 1),
    ("contracts/api.json", 0),
    ("contracts/refusal.json", 2),
];

/// Each set that may grow is open in every contract, and every closed set is one that is named closed.
///
/// Scenario: each contract that the crate writes, as `generated` lists them, has its closed definitions listed, and each schema in it that tells known values is given a value that no program knows. The files' test holds each to its committed text.
///
/// Expected behavior:
/// - each contract publishes closed only the sets named closed for it, and each contract named closed is one that the crate writes;
/// - each schema that tells known values is any text, lists no values, admits `newer`, and says what is done with a value that it does not know, before its known values;
/// - it gives its known values as `examples`, in their order, and its description gives each with its sentence;
/// - each contract holds as many of such schemas as [`OPEN`] counts for it. A set is counted where it is told, and a contract that refers to another's counts none for it: so a refusal's code and class count for the contract of a refusal alone.
#[test]
fn each_set_that_may_grow_is_open_in_every_contract() {
    let mut counts = Vec::new();
    let files = generated();

    for file in &files {
        let (name, root) = (file.path, schema(&file.text));
        let open = told(&root);

        assert_eq!(closed(&root), named_closed(name), "{name}");
        for set in &open {
            assert_eq!(set["type"], "string", "{name}: {set}");
            for listing in ["enum", "oneOf", "anyOf", "const"] {
                assert!(set.get(listing).is_none(), "{name}: {set}");
            }
            assert!(admits(set, &json!("newer")), "{name}: {set}");
            let said = set["description"].as_str().unwrap_or_default();
            let known = set["x-known-values"].as_object().unwrap();
            assert!(own(said).contains("does not know"), "{name}: {set}");
            assert_eq!(
                set["examples"],
                Value::from(known.keys().cloned().collect::<Vec<_>>()),
                "{name}: {set}"
            );
            for (value, sentence) in known {
                let told = format!("`{value}`: {}", sentence.as_str().unwrap());
                assert!(said.contains(&told), "{name}: {told}");
            }
        }
        counts.push((name, open.len()));
    }
    for (path, _) in CLOSED {
        assert!(files.iter().any(|file| file.path == *path), "{path}");
    }
    assert_eq!(counts, OPEN);
}

/// A set published closed that is not named closed is found, whether it lists its values or is a union of them, and whether it is a definition or the root.
///
/// Scenario: in the events' contract, the stages of a check are planted closed, as a list of values, then as a union of constants, and then as a union of definitions; then the root of the events' contract is planted as a union.
///
/// Expected behavior:
/// - each time, the stages are the one closed definition;
/// - the planted root is found by its title, `Entry`.
#[test]
fn a_set_planted_closed_is_found() {
    let plantings = [
        json!({"type": "string", "enum": ["brief", "build"]}),
        json!({"oneOf": [{"type": "string", "const": "brief"}, {"type": "string", "const": "build"}]}),
        json!({"anyOf": [{"$ref": "#/$defs/CardId"}, {"$ref": "#/$defs/TurnNumber"}]}),
    ];

    let mut union = schema(EVENTS);
    union["oneOf"] = json!([{"type": "object"}]);

    for planted in plantings {
        let mut root = schema(EVENTS);
        root["$defs"]["Stage"] = planted;
        assert_eq!(closed(&root), ["Stage"]);
    }
    assert_eq!(closed(&union), ["Entry"]);
}

/// The roles that a caller chooses among are every role once, in the order of the board's columns, as the board's page names them: intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off, landing, done and dropped.
///
/// Scenario: each role of `Role::ALL` is placed by a match over every role, and written.
///
/// Expected behavior:
/// - each stands at its column's place, and each is written in the published language's word for it.
#[test]
fn every_role_is_offered_once_in_the_order_of_the_columns() {
    let placed: Vec<usize> = Role::ALL
        .iter()
        .map(|role| match role {
            Role::Intake => 0,
            Role::WaitingForYes => 1,
            Role::WaitingToStart => 2,
            Role::Working => 3,
            Role::NeedsPerson => 4,
            Role::AwaitingSignoff => 5,
            Role::Landing => 6,
            Role::Done => 7,
            Role::Dropped => 8,
        })
        .collect();
    let written = serde_json::to_value(Role::ALL).unwrap();

    assert_eq!(placed, (0..9).collect::<Vec<_>>());
    assert_eq!(
        written,
        json!([
            "intake",
            "waiting_for_yes",
            "waiting_to_start",
            "working",
            "needs_person",
            "awaiting_signoff",
            "landing",
            "done",
            "dropped"
        ])
    );
}

/// A role's name is the word that the published language writes for it, and reads back as that role; a name that is no role's is refused.
///
/// Scenario: each role of `Role::ALL` is named, written and read from its name; then `sideways` is read.
///
/// Expected behavior:
/// - each name is what serde writes of the role, and reads as the same role;
/// - `sideways` is refused `usage`.
#[test]
fn a_roles_name_is_its_written_word_and_reads_back() {
    for role in Role::ALL {
        assert_eq!(serde_json::to_value(role).unwrap(), json!(role.name()));
        assert_eq!(role.name().parse::<Role>(), Ok(*role));
    }
    let refused = "sideways".parse::<Role>().unwrap_err();

    assert_eq!(refused.code(), Code::Usage);
}

/// A line that `serve` or `up` says is sorted by what it says, and its contract keeps a case that it does not know.
///
/// Scenario: the sample lines of `serve` and of `up` that each listens are written; the contract is then given them, a line of a case that no program says yet, and a line that says nothing under `said`.
///
/// Expected behavior:
/// - `serve`'s is written `{"said":"listening","address":"127.0.0.1:54321"}`, and `up`'s with the organisation `local` and the person `ada@localhost` after them, and the contract admits both;
/// - the definition named for the case asks for the address alone, so that `serve`'s line is whole, and refuses an organisation with no person and a person with no organisation;
/// - an engine's that runs alone is written `{"said":"beating"}`, and the contract admits it;
/// - the contract admits the line of a case that it does not know, and refuses the line that says nothing under `said`.
#[test]
fn a_line_that_serve_says_is_sorted_by_what_it_says() {
    let root = schema(SERVE_SAYINGS);

    let lines = serde_json::to_value(&Saying::samples()[..2]).unwrap();

    assert_eq!(
        lines,
        json!([
            {"said": "listening", "address": "127.0.0.1:54321"},
            {
                "said": "listening",
                "address": "127.0.0.1:54321",
                "organisation": "local",
                "person": "ada@localhost",
            },
        ])
    );
    for line in lines.as_array().unwrap() {
        assert!(admits(&root, line), "{line}");
    }
    assert!(admits(
        &definition(&root, "Saying.listening"),
        &json!({"address": "127.0.0.1:54321"})
    ));
    assert!(!admits(&definition(&root, "Saying.listening"), &json!({})));
    for (name, half) in [("organisation", "local"), ("person", "ada@localhost")] {
        let mut line = json!({"address": "127.0.0.1:54321"});
        line[name] = json!(half);
        assert!(
            !admits(&definition(&root, "Saying.listening"), &line),
            "{line}"
        );
    }
    let beating = serde_json::to_value(Saying::Beating).unwrap();
    assert_eq!(beating, json!({"said": "beating"}));
    assert!(admits(&root, &beating));
    assert!(admits(&root, &json!({"said": "standing_by"})));
    assert!(!admits(&root, &json!({"address": "127.0.0.1:54321"})));
}

/// The line by which `up` says where its person signs in holds the whole address and when it ends, and nothing prints the address but the line itself.
///
/// Scenario: a line whose address holds the code `a-code` after its `#` is written as `up` says it, and by `Debug`, plainly and in its alternate form; the definition that the contract names for the case is then given the line's fields, and those fields with each one left out in turn.
///
/// Expected behavior:
/// - it is written with the address and the time beside `"said":"opens"`, and the contract admits it;
/// - the definition admits the two fields, and refuses them with either left out;
/// - neither text of `Debug` holds the code.
#[test]
fn the_line_that_says_where_up_opens_shows_its_address_in_the_line_alone() {
    let root = schema(SERVE_SAYINGS);
    let case = definition(&root, "Saying.opens");
    let address = "http://127.0.0.1:54321/sign-in?org=local#a-code";
    let ends = Time::from(Timestamp::constant(1_797_667_200, 0));
    let fields = json!({"address": address, "ends": ends});

    let saying = Saying::Opens(OpenAt {
        address: address.to_owned(),
        ends,
    });
    let line = serde_json::to_value(&saying).unwrap();

    assert_eq!(
        line,
        json!({"said": "opens", "address": address, "ends": ends})
    );
    assert!(admits(&root, &line));
    assert!(admits(&case, &fields));
    for name in ["address", "ends"] {
        let mut without = fields.clone();
        without.as_object_mut().unwrap().remove(name);
        assert!(!admits(&case, &without), "{name}");
    }
    for printed in [format!("{saying:?}"), format!("{saying:#?}")] {
        assert!(!printed.contains("a-code"), "{printed}");
    }
}

/// A line that `smoke` says names its step beside the line of the log that shows it, and its contract asks for each of the three.
///
/// Scenario: the first step of a sample walk is written as `smoke` says it; the definition that the contract names for the case is then given the line's fields, and those fields with each one left out in turn.
///
/// Expected behavior:
/// - it is written `{"said":"step","step":"created","seq":7,"after_ms":0}`, and the contract admits it;
/// - the definition admits the three fields, and refuses them with any one left out.
#[test]
fn a_step_that_smoke_says_names_the_line_that_shows_it() {
    let root = schema(SERVE_SAYINGS);
    let case = definition(&root, "Saying.step");
    let fields = json!({"step": "created", "seq": 7, "after_ms": 0});

    let line = serde_json::to_value(Saying::Step(Walked::sample())).unwrap();

    assert_eq!(
        line,
        json!({"said": "step", "step": "created", "seq": 7, "after_ms": 0})
    );
    assert!(admits(&root, &line));
    assert!(admits(&case, &fields));
    for name in ["step", "seq", "after_ms"] {
        let mut without = fields.clone();
        without.as_object_mut().unwrap().remove(name);
        assert!(!admits(&case, &without), "{name}");
    }
}

/// The line by which `pool run` says that it registered names the pool, where its attempts are started and the runner, so that two runners of one pool are told apart by their lines alone.
///
/// Scenario: the sample line of a runner that registered is written; the definition that the contract names for the case is then given the line's fields, and those fields with each one left out in turn.
///
/// Expected behavior:
/// - it is written with the organisation `acme`, the pool `default`, the namespace and the runner's id beside `"said":"registered"`, and the contract admits it;
/// - the definition admits the four fields, and refuses them with any one left out.
#[test]
fn a_runner_that_registered_says_for_which_pool_and_by_which_id() {
    let root = schema(SERVE_SAYINGS);
    let case = definition(&root, "Saying.registered");
    let mut line = serde_json::to_value(Saying::samples().last()).unwrap();

    assert!(admits(&root, &line), "{line}");
    let fields = line.as_object_mut().unwrap();
    assert_eq!(fields.shift_remove("said"), Some(json!("registered")));
    let named = json!({
        "organisation": "acme",
        "pool": "default",
        "namespace": "acme-default-sessions",
        "runner": "7f9c2b1e-4a53-4d0e-9c1b-2f6a8d3e5b70",
    });
    assert_eq!(line, named);
    assert!(admits(&case, &named));
    for name in ["organisation", "pool", "namespace", "runner"] {
        let mut without = named.clone();
        without.as_object_mut().unwrap().remove(name);
        assert!(!admits(&case, &without), "{name}");
    }
}
