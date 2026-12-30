// SPDX-License-Identifier: Apache-2.0
//! The contract of the API, against the table that it is put together from, the other contracts that it refers to, and what the endpoints read.

use firstorder_wire::board::CommandKey;
use firstorder_wire::endpoints::{LIMIT, POLICY_ASKS, after, declared, page_limit, revision};
use firstorder_wire::generated;
use serde_json::{Value, json};

use crate::contracts::{API, FEED, admits, schema};

/// Returns each reference that `node` holds, at any depth.
fn references(node: &Value) -> Vec<&str> {
    let below: Vec<&str> = match node {
        Value::Object(fields) => fields.values().flat_map(references).collect(),
        Value::Array(items) => items.iter().flat_map(references).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    node["$ref"].as_str().into_iter().chain(below).collect()
}

/// Returns each reference of `document` that names nothing: no part of its own, and no part of another contract that the crate writes.
fn unresolved(document: &Value) -> Vec<&str> {
    let files = generated();
    references(document)
        .into_iter()
        .filter(|reference| {
            let (file, pointer) = reference.split_once('#').unwrap_or((reference, ""));
            let path = format!("contracts/{file}");
            let named = if file.is_empty() {
                document.pointer(pointer).cloned()
            } else {
                files
                    .iter()
                    .find(|other| other.path == path)
                    .and_then(|other| schema(&other.text).pointer(pointer).cloned())
            };
            named.is_none()
        })
        .collect()
}

/// Returns the name of each endpoint of `document`, with the path that it stands at, in its order.
fn published(document: &Value) -> Vec<(String, String)> {
    let paths = document["paths"].as_object().unwrap();
    paths
        .iter()
        .flat_map(|(path, methods)| {
            methods.as_object().unwrap().values().map(move |operation| {
                let name = operation["operationId"].as_str().unwrap();
                (name.to_owned(), path.clone())
            })
        })
        .collect()
}

/// The contract holds each endpoint of the table, and what it says of one is what the row declares.
///
/// Scenario: the endpoints of the committed contract are listed beside the table, and those of a command, of the read and of the one that asks no permission are read whole or in part.
///
/// Expected behavior:
/// - the contract holds each row once, by its name, at its path, and nothing else, and no path holds `{command}`;
/// - `cards.edit` is what this test writes out: its sentence, its permission under the one scheme, its organisation, its card, its key and its query, its body's definition, and its answer and its refusal, by the contract that holds each;
/// - `cards.read` takes no key, no query and no body, and answers the card's view;
/// - `cards.confirm-shown` lists no permission, and says who alone calls it;
/// - the two schemes are each a bearer's token, a laptop's or an automation's, and a pool's, and the first says that an endpoint that takes a laptop's alone says so, that each command is judged by its permission, and so is the making of a pool, and each read, the feed's line by line.
#[test]
fn the_contract_holds_each_endpoint_as_the_table_declares_it() {
    let api = schema(API);
    let rows: Vec<_> = declared()
        .map(|endpoint| (endpoint.name(), endpoint.path()))
        .collect();
    let cards = &api["paths"]["/v1/orgs/{org}/cards/{card}"]["get"];
    let shown = &api["paths"]["/v1/orgs/{org}/cards/{card}/confirm-shown"]["post"];
    let schemes = &api["components"]["securitySchemes"];

    assert_eq!(published(&api), rows);
    assert!(rows.iter().all(|(_, path)| !path.contains("{command}")));
    assert_eq!(
        api["paths"]["/v1/orgs/{org}/cards/{card}/edit"],
        json!({"post": {
            "operationId": "cards.edit",
            "description": "Changes a card's title, body, type or priority.",
            "security": [{"token": ["card.edit"]}],
            "parameters": [
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/card"},
                {"$ref": "#/components/parameters/key"},
                {"$ref": "#/components/parameters/expect"},
            ],
            "requestBody": {
                "description": "The command's arguments, in 262144 bytes at most: a longer body is refused before it is read whole.",
                "required": true,
                "content": {"application/json": {"schema": {"$ref": "commands.json#/$defs/edit"}}},
            },
            "responses": {
                "200": {
                    "description": "It did what was asked.",
                    "content": {"application/json": {"schema": {"$ref": "committed.json#/$defs/Answered"}}},
                },
                "default": {
                    "description": "It did not: a refusal, with the HTTP status of its class. A request that HTTP itself cannot read is answered with a status of the 4xx kind and no body, or not at all.",
                    "content": {"application/json": {"schema": {"$ref": "committed.json#/$defs/Refused"}}},
                },
            },
        }})
    );
    assert_eq!(LIMIT, 262_144, "say the new limit in the endpoint above");
    assert_eq!(
        (&cards["parameters"], cards.get("requestBody")),
        (
            &json!([
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/card"},
            ]),
            None
        )
    );
    assert_eq!(
        cards["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "card-view.json#/$defs/Answered"
    );
    assert_eq!(shown["security"], json!([{"token": []}]));
    assert!(
        shown["description"]
            .as_str()
            .unwrap()
            .ends_with("A connector alone calls it, or the platform, and it asks no permission."),
        "{shown}"
    );
    assert_eq!(
        schemes.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["token", "pool"]
    );
    for scheme in [&schemes["token"], &schemes["pool"]] {
        assert_eq!(
            (&scheme["type"], &scheme["scheme"]),
            (&json!("http"), &json!("bearer")),
            "{scheme}"
        );
    }
    for said in [
        "a laptop's or an automation's: no other type of token is taken under this scheme, and an endpoint that takes a laptop's alone says so.",
        "Each command is judged by its permission, and so is the making of a pool, and each read, the feed's line by line: ",
    ] {
        let token = schemes["token"]["description"].as_str().unwrap();
        assert!(token.contains(said), "{schemes}");
    }
}

/// The read of an object is published as one of its organisation's alone, which answers the object's own contract.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/settings` of the committed contract is read.
///
/// Expected behavior:
/// - it names its organisation and nothing else, declares `settings.read`, takes no body, and answers what the settings' contract states.
#[test]
fn the_contract_holds_the_read_of_the_settings() {
    let api = schema(API);
    let settings = &api["paths"]["/v1/orgs/{org}/settings"]["get"];

    assert_eq!(
        settings["parameters"],
        json!([{"$ref": "#/components/parameters/org"}])
    );
    assert_eq!(settings["security"], json!([{"token": ["settings.read"]}]));
    assert_eq!(settings.get("requestBody"), None);
    assert_eq!(
        settings["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "settings.json#/$defs/Answered"
    );
}

/// The two reads of a collection are published as one that lists it a page at a time and one that names an object, each answered as the collection's own contract says.
///
/// Scenario: the endpoints `GET /v1/orgs/{org}/tags` and `GET /v1/orgs/{org}/tags/{tag}` of the committed contract are read, with the two parameters of the first's query.
///
/// Expected behavior:
/// - each declares `policy.read`, takes no body, and is refused as the tags' contract states;
/// - the first takes its organisation, `limit` and `after`, the last two each one that may be left out, and answers a page;
/// - the second takes its organisation and the tag, and answers it.
#[test]
fn the_contract_holds_the_two_reads_of_the_tags() {
    let api = schema(API);
    let parameters = &api["components"]["parameters"];

    for (path, takes, answers) in [
        (
            "/v1/orgs/{org}/tags",
            vec!["org", "limit", "after-id"],
            "ListAnswered",
        ),
        (
            "/v1/orgs/{org}/tags/{tag}",
            vec!["org", "tag"],
            "ReadAnswered",
        ),
    ] {
        let read = &api["paths"][path]["get"];
        let shape = |status: &str| {
            &read["responses"][status]["content"]["application/json"]["schema"]["$ref"]
        };
        let taken: Vec<Value> = takes
            .iter()
            .map(|name| json!({"$ref": format!("#/components/parameters/{name}")}))
            .collect();
        assert_eq!(read["parameters"], json!(taken), "{path}");
        assert_eq!(read["security"], json!([{"token": ["policy.read"]}]));
        assert_eq!(read.get("requestBody"), None);
        assert_eq!(shape("200"), &json!(format!("tags.json#/$defs/{answers}")));
        assert_eq!(shape("default"), "tags.json#/$defs/Refused");
    }
    for (key, name) in [("limit", "limit"), ("after-id", "after")] {
        let one = &parameters[key];
        assert_eq!(
            (&one["name"], &one["in"], &one["required"]),
            (&json!(name), &json!("query"), &json!(false)),
            "{key}"
        );
    }
}

/// The read of the whole policy is published as one that asks more than the permission that is listed of it: its description names each, and the document says so of it alone.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/policy` of the committed contract is read, with the document's own description and that of the scheme of a caller's token, beside the permissions that the program asks there.
///
/// Expected behavior:
/// - it names its organisation and nothing else, lists `policy.read`, takes no body, and answers what the policy's contract states;
/// - its description names `policy.read`, `member.read`, `repository.read` and `settings.read`, in this order, and no other, and the program asks these, in this order;
/// - the document says that one endpoint asks more than the one that is listed of it, the read of the whole policy; and the scheme, that the list names the first alone of what that read asks.
#[test]
fn the_read_of_the_whole_policy_names_each_permission_that_it_asks() {
    let api = schema(API);
    let policy = &api["paths"]["/v1/orgs/{org}/policy"]["get"];
    let said = policy["description"].as_str().unwrap();
    let named: Vec<&str> = said.split('`').skip(1).step_by(2).collect();
    let document = api["info"]["description"].as_str().unwrap();
    let scheme = &api["components"]["securitySchemes"]["token"]["description"];
    let scheme = scheme.as_str().unwrap();

    assert_eq!(
        policy["parameters"],
        json!([{"$ref": "#/components/parameters/org"}])
    );
    assert_eq!(policy["security"], json!([{"token": ["policy.read"]}]));
    assert_eq!(policy.get("requestBody"), None);
    assert_eq!(
        policy["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "policy.json#/$defs/Answered"
    );
    assert_eq!(
        named,
        [
            "policy.read",
            "member.read",
            "repository.read",
            "settings.read"
        ]
    );
    assert_eq!(json!(POLICY_ASKS), json!(named));
    assert!(
        document.contains(
            "One asks more than the one that is listed of it, whatever its caller sends: the read of the whole policy,"
        ),
        "{document}"
    );
    assert!(
        scheme.contains(
            "names the one permission that the endpoint asks, as `permissions.json` publishes it, or, of the read of the whole policy, the first of those that its description names."
        ),
        "{scheme}"
    );
}

/// The read of the feed is published as one that answers lines, and refuses as every endpoint does.
///
/// Scenario: the endpoint `GET /v1/orgs/{org}/feed` of the committed contract is read, with the two parameters of its query.
///
/// Expected behavior:
/// - it takes its organisation, a line's number as `after` and a card's id as `card`, the last two each one that may be left out, and declares `board.read`;
/// - it answers lines of the feed's own shape, as `application/x-ndjson`, and a refusal as one object of JSON.
#[test]
fn the_contract_holds_the_read_of_the_feed() {
    let api = schema(API);
    let feed = &api["paths"]["/v1/orgs/{org}/feed"]["get"];
    let parameters = &api["components"]["parameters"];
    let shapes = |status: &str| -> Vec<(String, String)> {
        let content = feed["responses"][status]["content"].as_object().unwrap();
        let shape = |body: &Value| body["schema"]["$ref"].as_str().unwrap().to_owned();
        content
            .iter()
            .map(|(media, body)| (media.clone(), shape(body)))
            .collect()
    };

    assert_eq!(
        feed["parameters"],
        json!([
            {"$ref": "#/components/parameters/org"},
            {"$ref": "#/components/parameters/after"},
            {"$ref": "#/components/parameters/of-card"},
        ])
    );
    for (key, name, shape) in [("after", "after", "Seq"), ("of-card", "card", "CardId")] {
        let one = &parameters[key];
        assert_eq!(
            (&one["name"], &one["in"], &one["required"], &one["schema"]),
            (
                &json!(name),
                &json!("query"),
                &json!(false),
                &json!({"$ref": format!("feed.json#/$defs/{shape}")})
            ),
            "{key}"
        );
    }
    assert_eq!(feed["security"], json!([{"token": ["board.read"]}]));
    let of =
        |media: &str, shape: &str| vec![(media.to_owned(), format!("feed.json#/$defs/{shape}"))];
    assert_eq!(shapes("200"), of("application/x-ndjson", "FeedLine"));
    assert_eq!(shapes("default"), of("application/json", "Refused"));
}

/// The making of a pool is published as the write of the object that its path names, under the scheme of a laptop's token with its one permission, and says that its answer alone shows the pool's token, and that no automation's makes one.
///
/// Scenario: the endpoint `PUT /v1/orgs/{org}/pools/{pool}` of the committed contract is read.
///
/// Expected behavior:
/// - it names its organisation and its pool, and no key; declares `pool.manage` under the scheme of a laptop's token; takes the body that the pools' contract states, and answers what that contract does;
/// - its description says that the answer alone shows the token, and for how long it lasts, and that it takes a laptop's token alone, and refuses an automation's.
#[test]
fn the_contract_holds_the_making_of_a_pool() {
    let api = schema(API);
    let make = &api["paths"]["/v1/orgs/{org}/pools/{pool}"]["put"];
    let shape = |held: &Value| held["content"]["application/json"]["schema"]["$ref"].clone();

    assert_eq!(
        make["parameters"],
        json!([
            {"$ref": "#/components/parameters/org"},
            {"$ref": "#/components/parameters/pool"},
        ])
    );
    assert_eq!(make["security"], json!([{"token": ["pool.manage"]}]));
    assert_eq!(
        [
            shape(&make["requestBody"]),
            shape(&make["responses"]["200"]),
            shape(&make["responses"]["default"]),
        ],
        ["PoolMake", "MakeAnswered", "Refused"]
            .map(|name| json!(format!("pools.json#/$defs/{name}")))
    );
    for said in [
        "This answer alone shows the token, which lasts 90 days",
        "It takes a laptop's token alone: one of any other type, an automation's among them, is refused `not_signed_in`.",
    ] {
        let does = make["description"].as_str().unwrap();
        assert!(does.contains(said), "{make}");
    }
}

/// Each call of a pool's runner (of a pool) is published under the scheme of a pool's token, which no other endpoint is, with what it takes and what it answers.
///
/// Scenario: the endpoint of `claim` of the committed contract is read whole; then the scheme, the body's definition and the answer's of each of the four are read, and the names of the endpoints that are under the scheme of a pool's token.
///
/// Expected behavior:
/// - `claim` is what this test writes out: its sentence with who alone calls it, the pool's scheme with no permission, its organisation and its pool, no key, its body with the longest id that a runner may give, and its answer and its refusal;
/// - each of the four takes its own body and answers its own definition, all of one contract;
/// - the four alone are under the pool's scheme.
#[test]
fn the_contract_holds_each_call_of_a_pools_runner_under_its_own_scheme() {
    let api = schema(API);
    let at = |call: &str| &api["paths"][format!("/v1/orgs/{{org}}/pools/{{pool}}/runner/{call}")]["post"];
    let shape = |held: &Value| held["content"]["application/json"]["schema"]["$ref"].clone();
    let under_the_pools: Vec<&Value> = api["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|methods| methods.as_object().unwrap().values())
        .filter(|operation| operation["security"][0].get("pool").is_some())
        .map(|operation| &operation["operationId"])
        .collect();

    assert_eq!(
        *at("claim"),
        json!({
            "operationId": "pools.runner-claim",
            "description": "Tells the program which attempts the pool holds, and hands the pool new ones to start and those to remove. It answers at once where there is something to hand, and else waits for as long as the call says, 30 seconds at most, and answers with nothing where nothing came, or where the program stops. The pool's runner alone calls it, with the pool's token, and it asks no permission.",
            "security": [{"pool": []}],
            "parameters": [
                {"$ref": "#/components/parameters/org"},
                {"$ref": "#/components/parameters/pool"},
            ],
            "requestBody": {
                "description": "What the call says, in 262144 bytes at most: a longer body is refused before it is read whole. The id that its `runner` gives is 255 characters at most.",
                "required": true,
                "content": {"application/json": {"schema": {"$ref": "pool-runner.json#/$defs/ClaimCall"}}},
            },
            "responses": {
                "200": {
                    "description": "It did what was asked.",
                    "content": {"application/json": {"schema": {"$ref": "pool-runner.json#/$defs/ClaimAnswered"}}},
                },
                "default": {
                    "description": "It did not: a refusal, with the HTTP status of its class. A request that HTTP itself cannot read is answered with a status of the 4xx kind and no body, or not at all.",
                    "content": {"application/json": {"schema": {"$ref": "pool-runner.json#/$defs/Refused"}}},
                },
            },
        })
    );
    for (call, takes, answers) in [
        ("register", "RegisterCall", "RegisterAnswered"),
        ("claim", "ClaimCall", "ClaimAnswered"),
        ("return", "ReturnCall", "ReturnAnswered"),
        ("retire", "RetireCall", "RetireAnswered"),
    ] {
        let published = at(call);
        assert_eq!(
            [
                shape(&published["requestBody"]),
                shape(&published["responses"]["200"])
            ],
            [takes, answers].map(|name| json!(format!("pool-runner.json#/$defs/{name}"))),
            "{call}"
        );
    }
    assert_eq!(
        under_the_pools,
        [
            "pools.runner-register",
            "pools.runner-claim",
            "pools.runner-return",
            "pools.runner-retire"
        ]
    );
}

/// Each reference of the contract names a part of it, or a part of another contract, so that no shape is named that nothing publishes.
///
/// Scenario: every reference of the committed contract is followed; then the contract is planted with one that names a definition that the commands' contract lacks, one that names a file that no type writes, and one that names a parameter that the contract lacks.
///
/// Expected behavior:
/// - none of the committed contract's names nothing, and it holds more references than it has endpoints;
/// - each planted one is found.
#[test]
fn each_reference_of_the_contract_names_what_is_published() {
    let api = schema(API);
    let planted = [
        "commands.json#/$defs/frobnicate",
        "frobnicated.json",
        "#/components/parameters/command",
    ];

    assert_eq!(unresolved(&api), Vec::<&str>::new());
    assert!(references(&api).len() > declared().count());
    for reference in planted {
        let mut document = api.clone();
        document["paths"]["/planted"] = json!({"get": {"schema": {"$ref": reference}}});
        assert_eq!(unresolved(&document), [reference]);
    }
}

/// The contract's parameters admit what the endpoints read, and refuse what they refuse.
///
/// Scenario: texts are read as a command's key and given to the key's schema, each bound of it on both its sides; then the revision that a query expects is read, and given to its schema as the number that it writes, likewise; and so are the line after which a page of the feed begins and the most objects that a page of a collection holds.
///
/// Expected behavior:
/// - a key of one character, of 255, and of the first and the last visible character of ASCII is read and admitted; one that is empty, of 256, or holds a space, a line feed or a letter of another script is refused by both;
/// - the revisions 1 and 4294967295 are read and admitted, and 0 and 4294967296 are refused by both;
/// - the lines 1 and 9007199254740991 are read and admitted, and 0 and 9007199254740992 are refused by both;
/// - a page of 1 and of 100 objects is read and admitted, and of 0 and of 101 refused by both;
/// - a line and a number of objects written with a sign, with a space or as no number are not read.
#[test]
fn the_contracts_parameters_admit_what_the_endpoints_read() {
    let api = schema(API);
    let parameters = &api["components"]["parameters"];
    let (most, past) = ("k".repeat(255), "k".repeat(256));

    for (text, reads) in [
        ("k", true),
        (most.as_str(), true),
        ("!~", true),
        ("", false),
        (past.as_str(), false),
        ("a b", false),
        ("a\n", false),
        ("\u{e9}", false),
    ] {
        assert_eq!(text.parse::<CommandKey>().is_ok(), reads, "{text:?}");
        assert_eq!(
            admits(&parameters["key"]["schema"], &json!(text)),
            reads,
            "{text:?}"
        );
    }
    for (number, reads) in [
        (1_u64, true),
        (4_294_967_295, true),
        (0, false),
        (4_294_967_296, false),
    ] {
        assert_eq!(revision(&number.to_string()).is_some(), reads, "{number}");
        assert_eq!(
            admits(&parameters["expect"]["schema"], &json!(number)),
            reads,
            "{number}"
        );
    }
    let seq = schema(FEED)["$defs"]["Seq"].clone();
    for (number, reads) in [
        (1_u64, true),
        (9_007_199_254_740_991, true),
        (0, false),
        (9_007_199_254_740_992, false),
    ] {
        assert_eq!(after(&number.to_string()).is_some(), reads, "{number}");
        assert_eq!(admits(&seq, &json!(number)), reads, "{number}");
    }
    for (number, reads) in [(1_u64, true), (100, true), (0, false), (101, false)] {
        assert_eq!(page_limit(&number.to_string()).is_some(), reads, "{number}");
        assert_eq!(
            admits(&parameters["limit"]["schema"], &json!(number)),
            reads,
            "{number}"
        );
    }
    for text in ["+1", "-1", " 1", "", "one"] {
        assert_eq!((after(text), page_limit(text)), (None, None), "{text:?}");
    }
}
