// SPDX-License-Identifier: Apache-2.0
//! The committed files against the types and the table of the endpoints that they are written from.

use firstorder_wire::board::GREATEST_EXACT;
use firstorder_wire::log::Entry;
use firstorder_wire::{Generated, Listing, Sample, generated};
use serde_json::{Value, json};

use crate::contracts::{
    API, ASK_VIEW, ASKS_PAGE, ATTEMPT_ARRIVALS, AUTOMATION_CREATE, BOARDS, CALLER, CARD_VIEW,
    CARD_WHY, CARDS_PAGE, COMMANDS, COMMITTED, DELIVERY_ARRIVAL, DESCRIBE, DEV_CASES, DEV_READ,
    DEV_REPLAY, DOCTOR, EVENTS, FEED, FEED_PAGE, LISTING, MIGRATE, ORG_CREATE, ORG_INVITE,
    ORG_LIST, ORGANISATION_ID, PERMISSION_LIST, PERMISSIONS, PLAN, POLICY, POLICY_CHECK,
    POOL_RUNNER, POOLS, READY, RECEIPT, REFUSAL, SERVE, SERVE_SAYINGS, SETTINGS, SKILL_INSTALL,
    SKILL_SHOW, SMOKE, TAGS, TURN_HOST, UP, WORK_ORDER, admits, schema,
};

/// Returns the file that the crate generates for `describe`, the first that it lists.
fn describe() -> Option<Generated> {
    generated().into_iter().next()
}

/// The committed schema of `describe` is what its type says now.
///
/// Scenario: the file that the crate generates is compared with the one in the repository.
///
/// Expected behavior:
/// - its path is `contracts/describe.json`;
/// - the committed text is not stale.
#[test]
fn the_committed_schema_is_what_the_type_says() {
    let file = describe().unwrap();

    assert_eq!(file.path, "contracts/describe.json");
    assert!(
        !file.stale(Some(DESCRIBE)),
        "run `cargo run --package firstorder-wire --example schemas`, and commit what it writes"
    );
}

/// A schema that was edited by hand, or left behind by a change of its type, is stale.
///
/// Scenario: the committed schema is planted with one fault at a time: a field's name changed, the last line feed lost, and no file at all.
///
/// Expected behavior:
/// - each is stale.
#[test]
fn a_planted_schema_is_stale() {
    let file = describe().unwrap();
    let renamed = DESCRIBE.replace("\"version\"", "\"release\"");
    assert_ne!(renamed, DESCRIBE);

    assert!(file.stale(Some(&renamed)));
    assert!(file.stale(Some(DESCRIBE.trim_end())));
    assert!(file.stale(None));
}

/// Each committed contract is what its source, a type or the table of the endpoints, writes now.
///
/// Scenario: each file that the crate generates is compared with the one that the repository holds at its path.
///
/// Expected behavior:
/// - the crate generates the contracts that this test lists, at their paths, and no other;
/// - no committed one is stale.
#[test]
fn each_committed_contract_is_what_its_type_writes() {
    let committed = [
        ("contracts/describe.json", DESCRIBE),
        ("contracts/listing.json", LISTING),
        ("contracts/skill-show.json", SKILL_SHOW),
        ("contracts/skill-install.json", SKILL_INSTALL),
        ("contracts/dev-cases.json", DEV_CASES),
        ("contracts/dev-read.json", DEV_READ),
        ("contracts/events.json", EVENTS),
        ("contracts/commands.json", COMMANDS),
        ("contracts/policy-check.json", POLICY_CHECK),
        ("contracts/receipt.json", RECEIPT),
        ("contracts/serve.json", SERVE),
        ("contracts/serve-sayings.json", SERVE_SAYINGS),
        ("contracts/up.json", UP),
        ("contracts/smoke.json", SMOKE),
        ("contracts/doctor.json", DOCTOR),
        ("contracts/ready.json", READY),
        ("contracts/card-view.json", CARD_VIEW),
        ("contracts/card-why.json", CARD_WHY),
        ("contracts/cards-page.json", CARDS_PAGE),
        ("contracts/asks-page.json", ASKS_PAGE),
        ("contracts/ask-view.json", ASK_VIEW),
        ("contracts/committed.json", COMMITTED),
        ("contracts/feed.json", FEED),
        ("contracts/feed-page.json", FEED_PAGE),
        ("contracts/dev-replay.json", DEV_REPLAY),
        ("contracts/migrate.json", MIGRATE),
        ("contracts/org-create.json", ORG_CREATE),
        ("contracts/org-invite.json", ORG_INVITE),
        ("contracts/org-list.json", ORG_LIST),
        ("contracts/automation-create.json", AUTOMATION_CREATE),
        ("contracts/organisation-id.json", ORGANISATION_ID),
        ("contracts/caller.json", CALLER),
        ("contracts/permissions.json", PERMISSIONS),
        ("contracts/permission-list.json", PERMISSION_LIST),
        ("contracts/policy.json", POLICY),
        ("contracts/boards.json", BOARDS),
        ("contracts/settings.json", SETTINGS),
        ("contracts/tags.json", TAGS),
        ("contracts/pools.json", POOLS),
        ("contracts/plan.json", PLAN),
        ("contracts/work-order.json", WORK_ORDER),
        ("contracts/pool-runner.json", POOL_RUNNER),
        ("contracts/turn-host.json", TURN_HOST),
        ("contracts/attempt-arrivals.json", ATTEMPT_ARRIVALS),
        ("contracts/delivery-arrival.json", DELIVERY_ARRIVAL),
        ("contracts/api.json", API),
        ("contracts/refusal.json", REFUSAL),
    ];
    let files = generated();

    assert_eq!(
        files.iter().map(|file| file.path).collect::<Vec<_>>(),
        committed.map(|(path, _)| path)
    );
    for (file, (_, text)) in files.iter().zip(committed) {
        assert!(!file.stale(Some(text)), "{} is stale", file.path);
    }
}

/// The listing's published sentence says the most entries that a listing holds, which `Listing::MOST` is.
///
/// Scenario: `Listing::MOST` is asked, and the description of `Listing` in the committed listing contract is read.
///
/// Expected behavior:
/// - `Listing::MOST` is 12, so that a change of it fails here until the published sentence says the new number;
/// - the description says that each level above the lowest is listed while the listing holds twelve at most.
#[test]
fn the_listings_sentence_says_the_most_that_it_holds() {
    let root = schema(LISTING);
    let said = root["$defs"]["Listing"]["description"].as_str().unwrap();

    assert_eq!(
        Listing::MOST,
        12,
        "say the new number in `Listing`'s sentence, then here"
    );
    assert!(
        said.contains("each above it while the listing holds twelve at most"),
        "{said}"
    );
}

/// Returns the faults of `said`, a published description of levels: an opening that does not say who meets a command first; levels other than 0 to 3, in order; a level with no reader; each word of a level's clause that says a place in a listing, which the sentence after the clauses says once for all; and another sentence there than that one.
fn unmet(said: &str) -> Vec<String> {
    let (levels, order) = said.split_once(". ").unwrap_or((said, ""));
    let (opening, levels) = levels.split_once(": ").unwrap_or((levels, ""));
    let clauses: Vec<(&str, &str)> = levels
        .split("; ")
        .map(|clause| clause.split_once(", ").unwrap_or((clause, "")))
        .collect();
    let numbers: Vec<&str> = clauses.iter().map(|(level, _)| *level).collect();
    let mut faults = Vec::new();
    if opening != "Who meets a command first, from 0 to 3" {
        faults.push(format!("opening: {opening}"));
    }
    if numbers != ["0", "1", "2", "3"] {
        faults.push(format!("levels: {numbers:?}"));
    }
    for (level, reader) in clauses {
        if reader.is_empty() {
            faults.push(format!("level {level}: no reader"));
        }
        for word in reader.split([' ', ',']) {
            if ["listed", "first", "last", "after", "before"].contains(&word) {
                faults.push(format!("level {level}: {word}"));
            }
        }
    }
    if order
        != "The listing of the program or of a group shows the lowest level first, and no level before a lower one, so that a reader meets nothing of a higher level before a lower one."
    {
        faults.push(format!("order: {order}"));
    }
    faults
}

/// The published sentence of levels says who meets a command of each level first, as the field that holds a command's level does, and says the order of a listing once.
///
/// Scenario: the descriptions of `Level` and of the field `level` of `Listed` are read in the committed listing contract, and the first is cut into its opening, each level's clause and the sentence after them; then three descriptions are planted: one that says of each level only its place in a listing, and the committed one twice, once with level 2 left out and once with level 2's reader left out.
///
/// Expected behavior:
/// - the description of `Level` opens by saying that a level is who meets a command first; it holds a clause for each level, from 0 to 3, in order, each with its reader and none with a place in a listing; and it ends with the one sentence that says the order;
/// - the field's description opens with "Who meets it first", the same sense;
/// - the first planted description is refused for its opening, for each place that its clauses say and for its last sentence;
/// - the one that leaves out level 2 is refused for its levels alone, and the one that leaves out level 2's reader for that alone.
#[test]
fn the_levels_sentence_says_who_meets_each_first_as_the_field_does() {
    let root = schema(LISTING);
    let said = root["$defs"]["Level"]["description"].as_str().unwrap();
    let field = root["$defs"]["Listed"]["properties"]["level"]["description"]
        .as_str()
        .unwrap();
    let placed = "Where a listing shows a command, from 0 to 3: 0, listed first; 1, listed after level 0; 2, listed before level 3; 3, listed last. A listing shows the lowest level first.";

    assert_eq!(unmet(said), Vec::<String>::new(), "{said}");
    assert!(field.starts_with("Who meets it first"), "{field}");
    assert_eq!(
        unmet(placed),
        [
            "opening: Where a listing shows a command, from 0 to 3",
            "level 0: listed",
            "level 0: first",
            "level 1: listed",
            "level 1: after",
            "level 2: listed",
            "level 2: before",
            "level 3: listed",
            "level 3: last",
            "order: A listing shows the lowest level first."
        ]
    );
    assert_eq!(
        unmet(&said.replace("; 2, a team", "")),
        [r#"levels: ["0", "1", "3"]"#]
    );
    assert_eq!(
        unmet(&said.replace("; 2, a team", "; 2, ")),
        ["level 2: no reader"]
    );
}

/// Returns each whole number's schema at or below `node` at `path`, with where it stands.
fn whole_numbers<'a>(node: &'a Value, path: &str) -> Vec<(String, &'a Value)> {
    let below: Vec<(String, &Value)> = match node {
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, field)| whole_numbers(field, &format!("{path}/{name}")))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(at, item)| whole_numbers(item, &format!("{path}/{at}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    (node["type"] == "integer")
        .then(|| (path.to_owned(), node))
        .into_iter()
        .chain(below)
        .collect()
}

/// Returns where, in `root`, a whole number's schema lacks a least or a greatest value.
fn unbounded(root: &Value) -> Vec<String> {
    whole_numbers(root, "")
        .into_iter()
        .filter(|(_, number)| number.get("minimum").is_none() || number.get("maximum").is_none())
        .map(|(path, _)| path)
        .collect()
}

/// Returns where, in `root`, a whole number's greatest value is past 2^53 − 1, which a reader that keeps numbers as doubles cannot hold exactly.
fn past_exact(root: &Value) -> Vec<String> {
    whole_numbers(root, "")
        .into_iter()
        .filter(|(_, number)| {
            number["maximum"]
                .as_u64()
                .is_some_and(|most| most > GREATEST_EXACT)
        })
        .map(|(path, _)| path)
        .collect()
}

/// Returns the commands' contract, one of whose whole numbers has no greatest value.
fn without_a_greatest() -> Value {
    let mut planted = schema(COMMANDS);
    planted["$defs"]["accept"]["properties"]["brief_revision"]
        .as_object_mut()
        .unwrap()
        .remove("maximum");
    planted
}

/// Returns the events' contract, one of whose whole numbers has the greatest value of a 64-bit number.
fn with_a_greatest_of_64_bits() -> Value {
    let mut planted = schema(EVENTS);
    planted["$defs"]["Seq"]["maximum"] = json!(u64::MAX);
    planted
}

/// Returns the first sample line of the log, whose `field` is the number `n`.
fn line_at(field: &str, n: u64) -> Value {
    let mut line = serde_json::to_value(&Entry::samples()[0]).unwrap();
    line[field] = json!(n);
    line
}

/// Each whole number in a contract is bounded, never past 2^53 − 1, but for the scalar's, which `describe` and `dev cases` published unbounded and the other envelopes hold as they do.
///
/// Scenario: every whole number's schema in each committed contract is asked for its bounds; then one is planted without its greatest, and one with the greatest of a 64-bit number.
///
/// Expected behavior:
/// - in the events', the commands', the receipt's, `serve`'s sayings', the plan's, a work order's, an attempt's arrivals', the API's and the refusal's contracts, each whole number has a least and a greatest, and no greatest is past 2^53 − 1;
/// - in `describe`, `dev cases`, `dev read`, `policy check`, `serve`, the endpoints' four, a page's of the cards and one of the asks, an ask's, a board's as an object, the settings', the tags', a pool's calls', a turn host's, a pool's as an object, `dev replay`, the listing, `permission list`, `feed`, the whole policy's, `smoke`'s and `doctor`'s, only the scalar's number has neither;
/// - each planted number is found.
#[test]
fn each_whole_number_in_a_contract_is_bounded() {
    let contracts = [
        DESCRIBE,
        DEV_CASES,
        DEV_READ,
        EVENTS,
        COMMANDS,
        POLICY_CHECK,
        RECEIPT,
        SERVE,
        SERVE_SAYINGS,
        CARD_VIEW,
        CARDS_PAGE,
        ASKS_PAGE,
        ASK_VIEW,
        COMMITTED,
        DEV_REPLAY,
        BOARDS,
        PLAN,
        WORK_ORDER,
        POOL_RUNNER,
        REFUSAL,
        LISTING,
        API,
        SETTINGS,
        ATTEMPT_ARRIVALS,
        POOLS,
        FEED,
        PERMISSION_LIST,
        FEED_PAGE,
        TAGS,
        POLICY,
        TURN_HOST,
        SMOKE,
        DOCTOR,
    ]
    .map(schema);
    let (planted, wide) = (without_a_greatest(), with_a_greatest_of_64_bits());

    assert_eq!(
        contracts.iter().map(unbounded).collect::<Vec<_>>(),
        [
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
        ]
    );
    assert_eq!(
        contracts.iter().map(past_exact).collect::<Vec<_>>(),
        vec![Vec::<String>::new(); contracts.len()]
    );
    let accepts = "/$defs/accept/properties/brief_revision";
    assert_eq!(unbounded(&planted), [accepts]);
    assert_eq!(past_exact(&wide), ["/$defs/Seq"]);
}

/// The type of a line reads the whole numbers that its contract admits, and no greater one.
///
/// Scenario: a line's card revision and its seq are each given at their greatest and past it.
///
/// Expected behavior:
/// - the events' contract and the type each read a line at the card's revision 4294967295, and each refuses 4294967296;
/// - they each read a line whose seq is 9007199254740991, and each refuses 9007199254740992.
#[test]
fn a_lines_whole_numbers_are_read_as_its_contract_bounds_them() {
    let events = schema(EVENTS);
    let (line, seq) = (|n| line_at("revision", n), |n| line_at("seq", n));

    assert!(admits(&events, &line(4_294_967_295)));
    assert!(serde_json::from_value::<Entry>(line(4_294_967_295)).is_ok());
    assert!(!admits(&events, &line(4_294_967_296)));
    assert!(serde_json::from_value::<Entry>(line(4_294_967_296)).is_err());
    assert!(admits(&events, &seq(GREATEST_EXACT)));
    assert!(serde_json::from_value::<Entry>(seq(GREATEST_EXACT)).is_ok());
    assert!(!admits(&events, &seq(GREATEST_EXACT + 1)));
    assert!(serde_json::from_value::<Entry>(seq(GREATEST_EXACT + 1)).is_err());
}
