// SPDX-License-Identifier: Apache-2.0
//! The published endpoints compared: one may be added, and a description may change; what a caller of a published one relies on stays.

use serde_json::{Value, json};

use super::{branch, commit};

mod added;
mod shapes;

/// The contract that states the endpoints.
const PATH: &str = "contracts/api.json";

/// How a finding of the check opens where a published endpoint is not what it was.
const OPENING: &str = "[OUT-003] contracts/api.json:1: A published endpoint, or what its document says beside it, is not as it was published: ";

/// Where the read of a card stands in the document.
const READ: &str = "/paths/~1cards~1{card}/get";

/// Where the edit of a card stands in the document.
const EDIT: &str = "/paths/~1cards~1{card}~1edit/post";

/// One change of the document that is refused: its name, what it does, and the one finding.
type Case<'a> = (&'a str, &'a dyn Fn(&mut Value), &'a str);

/// Returns a document of `OpenAPI` that states two endpoints: the read of a card, which takes a parameter that it states itself, and an edit of one, which takes a body, a key and an optional revision.
fn api() -> Value {
    let answered = json!({ "description": "Done.", "content": { "application/json": { "schema": { "$ref": "shapes.json#/$defs/Card" } } } });
    let refused = json!({ "description": "Refused.", "content": { "application/json": { "schema": { "$ref": "shapes.json#/$defs/Refused" } } } });
    json!({
        "openapi": "3.1.0",
        "info": { "title": "cards", "version": "v1", "description": "The endpoints." },
        "paths": {
            "/cards/{card}": {
                "get": {
                    "operationId": "cards.read",
                    "description": "Reads a card.",
                    "security": [{ "token": ["card.read"] }],
                    "parameters": [
                        { "$ref": "#/components/parameters/card" },
                        { "name": "as", "in": "query", "description": "How.", "schema": { "$ref": "shapes.json#/$defs/Form" } },
                    ],
                    "responses": { "200": answered, "default": refused },
                },
            },
            "/cards/{card}/edit": {
                "post": {
                    "operationId": "cards.edit",
                    "description": "Edits a card.",
                    "security": [{ "token": ["card.edit"] }],
                    "parameters": [
                        { "$ref": "#/components/parameters/card" },
                        { "$ref": "#/components/parameters/key" },
                        { "$ref": "#/components/parameters/expect" },
                    ],
                    "requestBody": {
                        "description": "What changes.",
                        "required": true,
                        "content": { "application/json": { "schema": { "$ref": "shapes.json#/$defs/Edit" } } },
                    },
                    "responses": { "200": answered, "default": refused },
                },
            },
        },
        "components": {
            "parameters": {
                "card": { "name": "card", "in": "path", "required": true, "description": "The card.", "schema": { "type": "string" } },
                "key": { "name": "idempotency-key", "in": "header", "required": true, "schema": { "type": "string", "maxLength": 255 } },
                "expect": { "name": "expect", "in": "query", "required": false, "schema": { "type": "integer" } },
                "spare": { "name": "spare", "in": "query", "required": true, "schema": { "type": "object", "properties": { "description": { "type": "string" } } } },
            },
            "securitySchemes": { "token": { "type": "http", "scheme": "bearer", "description": "The caller's token." } },
        },
        "tags": [{ "name": "cards", "description": "The cards." }],
    })
}

/// Returns the shapes that the document refers to in another contract.
fn shapes() -> Value {
    json!({ "$defs": {
        "Card": { "type": "object", "properties": { "title": { "type": "string" }, "state": { "type": "string", "x-known-values": { "open": "Open.", "shut": "Shut." } } }, "required": ["title"] },
        "Edit": { "type": "object", "properties": { "title": { "type": "string" } } },
        "Form": { "type": "string", "x-known-values": { "short": "Short.", "long": "Long." } },
        "Refused": { "type": "object", "properties": { "error": { "type": "string" } } },
    } })
}

/// Returns what stands at `pointer` in `document`.
fn place<'a>(document: &'a mut Value, pointer: &str) -> &'a mut Value {
    document.pointer_mut(pointer).expect(pointer)
}

/// Returns the object that stands at `pointer` in `document`.
fn object<'a>(document: &'a mut Value, pointer: &str) -> &'a mut serde_json::Map<String, Value> {
    place(document, pointer).as_object_mut().expect(pointer)
}

/// Returns what [`said_over`] does, of the document [`api`] and its shapes.
fn said(name: &str, change: &dyn Fn(&mut Value)) -> (Option<i32>, Vec<String>) {
    let shapes = format!("{:#}\n", shapes());
    said_over(name, &api(), &[("contracts/shapes.json", &shapes)], change)
}

/// Returns the exit of the check, and what each finding says between its opening and its fix, where `main` holds `document` and the contracts `beside` it, and a change writes what `change` makes of the document; it asserts that the change alters it, and that each finding opens as one of an endpoint does and gives the rule's fix.
fn said_over(
    name: &str,
    document: &Value,
    beside: &[(&str, &str)],
    change: &dyn Fn(&mut Value),
) -> (Option<i32>, Vec<String>) {
    let mut changed = document.clone();
    change(&mut changed);
    let was = format!("{document:#}\n");
    assert_ne!(format!("{changed:#}\n"), was, "{name}");
    let tree = branch(name, &[&[(PATH, &*was)], beside].concat());
    tree.write(PATH, &format!("{changed:#}\n"));
    let said = tree.xtask("schemas");
    if !said.out.is_empty() {
        tree.says_explained(&said.out, "[OUT-003]", "OUT-003");
    }
    let found = said.out.lines().map(|line| {
        let what = line.strip_prefix(OPENING).expect(line);
        what.split_once(". — fix: ").expect(line).0.to_owned()
    });
    (said.exit, found.collect())
}

/// Asserts that each change of `cases`, alone, is refused with the one finding that it names; a failure gives each case that is not, and what the check said of it.
fn assert_each_is_refused(cases: &[Case<'_>]) {
    let wrong: Vec<_> = cases
        .iter()
        .map(|(name, change, found)| (name, said(name, change), found))
        .filter(|(_, said, found)| *said != (Some(1), vec![(**found).to_owned()]))
        .collect();
    assert!(!cases.is_empty() && wrong.is_empty(), "{wrong:#?}");
}

/// An endpoint added is growth, and so is a description changed, and the order in which the paths stand says nothing.
///
/// Scenario: each change starts from a document of two endpoints: a third is added at a path of its own, with a parameter that it brings; one is added at a published path, under another method; the description of the document, an endpoint, a parameter, its shape, a parameter that the endpoint states itself, a body, an answer and the scheme is changed, each alone, and an endpoint's is taken away; and the two paths change places.
///
/// Expected behavior:
/// - none is a finding.
#[test]
fn an_endpoint_added_a_description_changed_and_the_paths_order_are_no_finding() {
    let brought = |document: &mut Value| {
        let mut listed = document.pointer(READ).unwrap().clone();
        listed["operationId"] = "cards.list".into();
        listed["parameters"] = json!([{ "$ref": "#/components/parameters/limit" }]);
        object(document, "/paths").insert("/cards".to_owned(), json!({ "get": listed }));
        let limit = json!({ "name": "limit", "in": "query", "required": true, "schema": { "type": "integer" } });
        object(document, "/components/parameters").insert("limit".to_owned(), limit);
    };
    let beside = |document: &mut Value| {
        let mut deleted = document.pointer(READ).unwrap().clone();
        deleted["operationId"] = "cards.delete".into();
        object(document, "/paths/~1cards~1{card}").insert("delete".to_owned(), deleted);
    };
    let none = (Some(0), Vec::new());

    assert_eq!(said("api-endpoint-added", &brought), none);
    assert_eq!(said("api-method-added", &beside), none);
    for (name, described) in [
        ("api-says-info", "/info".to_owned()),
        ("api-says-endpoint", EDIT.to_owned()),
        (
            "api-says-parameter",
            "/components/parameters/card".to_owned(),
        ),
        (
            "api-says-shape",
            "/components/parameters/card/schema".to_owned(),
        ),
        ("api-says-own", format!("{READ}/parameters/1")),
        ("api-says-body", format!("{EDIT}/requestBody")),
        ("api-says-answer", format!("{EDIT}/responses/200")),
        (
            "api-says-scheme",
            "/components/securitySchemes/token".to_owned(),
        ),
    ] {
        let change = |document: &mut Value| {
            place(document, &described)["description"] = "In other words.".into();
        };
        assert_eq!(said(name, &change), none, "{name}");
    }
    let unsaid = |document: &mut Value| {
        object(document, EDIT).remove("description");
    };
    assert_eq!(said("api-says-nothing", &unsaid), none);
    let turned = |document: &mut Value| {
        let paths = object(document, "/paths");
        let read = paths.shift_remove("/cards/{card}").unwrap();
        paths.insert("/cards/{card}".to_owned(), read);
    };
    assert_eq!(said("api-order", &turned), none);
}

/// A sentence to a reader may change wherever the document says it, and a field that has its name is none.
///
/// Scenario: each change starts from a document of two endpoints, and alters one sentence, or adds it: the description of a tag, which stands in a list, and that of a field in a parameter's shape; and the summary of the document, a path, an endpoint, a tag and an answer. Then the shape loses its field, whose name is `description`.
///
/// Expected behavior:
/// - no sentence is a finding;
/// - the field that is gone is one, of the parameter that holds it.
#[test]
fn a_sentence_to_a_reader_may_change_wherever_the_document_says_it() {
    let field = "/components/parameters/spare/schema/properties";
    let wrong: Vec<_> = [
        ("api-says-tag", "/tags/0", "description"),
        (
            "api-says-field",
            &*format!("{field}/description"),
            "description",
        ),
        ("api-sums-info", "/info", "summary"),
        ("api-sums-path", "/paths/~1cards~1{card}", "summary"),
        ("api-sums-endpoint", EDIT, "summary"),
        ("api-sums-tag", "/tags/0", "summary"),
        (
            "api-sums-answer",
            &*format!("{EDIT}/responses/200"),
            "summary",
        ),
    ]
    .into_iter()
    .map(|(name, at, key)| {
        let change = |document: &mut Value| place(document, at)[key] = "In other words.".into();
        (name, said(name, &change))
    })
    .filter(|(_, said)| *said != (Some(0), Vec::new()))
    .collect();

    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_each_is_refused(&[(
        "api-field-named-so",
        &|document| {
            object(document, field).remove("description");
        },
        "the `parameters` component `spare`, its shape was `{\"type\":\"object\",\"properties\":{\"description\":{\"type\":\"string\"}}}`, and is `{\"type\":\"object\",\"properties\":{}}`",
    )]);
}

/// A published endpoint keeps its address, its name and the permission that it asks.
///
/// Scenario: each change starts from a document of two endpoints, and alters the edit of a card in one way: it is taken away; its method, its path, its name or its permission is another; it asks a second permission, or none, or no longer says what it asks; it says a field that it did not; and its path says parameters for every method.
///
/// Expected behavior:
/// - each is one finding, which names what was published, and what stands there now.
#[test]
fn a_published_endpoint_keeps_its_address_its_name_and_its_permission() {
    let cases: [Case<'_>; 10] = [
        (
            "api-gone",
            &|document| {
                object(document, "/paths").remove("/cards/{card}/edit");
            },
            "the path `/cards/{card}/edit` is gone",
        ),
        (
            "api-method",
            &|document| {
                let item = object(document, "/paths/~1cards~1{card}~1edit");
                let edit = item.remove("post").unwrap();
                item.insert("put".to_owned(), edit);
            },
            "`POST /cards/{card}/edit` is gone",
        ),
        (
            "api-path",
            &|document| {
                let paths = object(document, "/paths");
                let edit = paths.remove("/cards/{card}/edit").unwrap();
                paths.insert("/cards/{card}/change".to_owned(), edit);
            },
            "the path `/cards/{card}/edit` is gone",
        ),
        (
            "api-name",
            &|document| place(document, EDIT)["operationId"] = "cards.change".into(),
            "`POST /cards/{card}/edit` said `operationId` of `\"cards.edit\"`, and says `\"cards.change\"`",
        ),
        (
            "api-permission",
            &|document| place(document, EDIT)["security"] = json!([{ "token": ["card.move"] }]),
            "`POST /cards/{card}/edit` said `security` of `[{\"token\":[\"card.edit\"]}]`, and says `[{\"token\":[\"card.move\"]}]`",
        ),
        (
            "api-permission-more",
            &|document| {
                place(document, EDIT)["security"] =
                    json!([{ "token": ["card.edit", "card.move"] }]);
            },
            "`POST /cards/{card}/edit` said `security` of `[{\"token\":[\"card.edit\"]}]`, and says `[{\"token\":[\"card.edit\",\"card.move\"]}]`",
        ),
        (
            "api-permission-none",
            &|document| place(document, EDIT)["security"] = json!([{ "token": [] }]),
            "`POST /cards/{card}/edit` said `security` of `[{\"token\":[\"card.edit\"]}]`, and says `[{\"token\":[]}]`",
        ),
        (
            "api-permission-unsaid",
            &|document| {
                object(document, EDIT).remove("security");
            },
            "`POST /cards/{card}/edit` no longer says `security`",
        ),
        (
            "api-field",
            &|document| place(document, EDIT)["deprecated"] = true.into(),
            "`POST /cards/{card}/edit` now says `deprecated` of `true`",
        ),
        (
            "api-path-parameters",
            &|document| {
                place(document, "/paths/~1cards~1{card}~1edit")["parameters"] =
                    json!([{ "$ref": "#/components/parameters/spare" }]);
            },
            "the path `/cards/{card}/edit` now says `parameters` of `[{\"$ref\":\"#/components/parameters/spare\"}]`",
        ),
    ];

    assert_each_is_refused(&cases);
}

/// A published endpoint is asked by the scheme that it was.
///
/// Scenario: each change starts from a document with one scheme, a token: a second scheme is added beside it; an endpoint may be asked by another scheme in place of it; and the scheme itself is taken away, is of another type, or is sent another way.
///
/// Expected behavior:
/// - each is one finding, which names the scheme, or the endpoint and what it asks.
#[test]
fn a_published_endpoint_is_asked_by_the_scheme_that_it_was() {
    let cases: [Case<'_>; 5] = [
        (
            "api-scheme-new",
            &|document| {
                object(document, "/components/securitySchemes")
                    .insert("cookie".to_owned(), json!({ "type": "apiKey" }));
            },
            "the `securitySchemes` component `cookie` is new",
        ),
        (
            "api-scheme-other",
            &|document| {
                let either = place(document, &format!("{EDIT}/security"));
                either.as_array_mut().unwrap().push(json!({ "cookie": [] }));
            },
            "`POST /cards/{card}/edit` said `security` of `[{\"token\":[\"card.edit\"]}]`, and says `[{\"token\":[\"card.edit\"]},{\"cookie\":[]}]`",
        ),
        (
            "api-scheme-gone",
            &|document| {
                object(document, "/components/securitySchemes").remove("token");
            },
            "the `securitySchemes` component `token` is gone",
        ),
        (
            "api-scheme-type",
            &|document| {
                place(document, "/components/securitySchemes/token")["type"] = "apiKey".into();
            },
            "the `securitySchemes` component `token` said `type` of `\"http\"`, and says `\"apiKey\"`",
        ),
        (
            "api-scheme-sent",
            &|document| {
                place(document, "/components/securitySchemes/token")["scheme"] = "basic".into();
            },
            "the `securitySchemes` component `token` said `scheme` of `\"bearer\"`, and says `\"basic\"`",
        ),
    ];

    assert_each_is_refused(&cases);
}

/// The document itself keeps what it says beside its endpoints, and a part of it that is no longer what `OpenAPI` has there is refused.
///
/// Scenario: each change alters one thing of a document of two endpoints: its version of `OpenAPI`; the version of the API; a list of servers is added; its paths become a list; and an endpoint's parameters become an object.
///
/// Expected behavior:
/// - each is one finding, which says what was there and what is.
#[test]
fn the_document_keeps_what_it_says_beside_its_endpoints() {
    let paths = api()["paths"].to_string();
    let paths = format!("the path was `{paths}`, and is `[]`");
    let parameters = api().pointer(READ).unwrap()["parameters"].to_string();
    let parameters =
        format!("`GET /cards/{{card}}`, its list of parameters was `{parameters}`, and is `{{}}`");
    let cases: [Case<'_>; 5] = [
        (
            "api-openapi",
            &|document| document["openapi"] = "3.2.0".into(),
            "the document said `openapi` of `\"3.1.0\"`, and says `\"3.2.0\"`",
        ),
        (
            "api-version",
            &|document| document["info"]["version"] = "v2".into(),
            "the document's `info` said `version` of `\"v1\"`, and says `\"v2\"`",
        ),
        (
            "api-servers",
            &|document| document["servers"] = json!([]),
            "the document now says `servers` of `[]`",
        ),
        (
            "api-paths-list",
            &|document| document["paths"] = json!([]),
            &paths,
        ),
        (
            "api-parameters-object",
            &|document| place(document, READ)["parameters"] = json!({}),
            &parameters,
        ),
    ];

    assert_each_is_refused(&cases);
}

/// An endpoint that a change adds is refused where the check could not compare its shape later, and so are a parameter and a document that are new.
///
/// Scenario: an endpoint whose answer refers to another contract, with an `anyOf` beside the reference whose own reference names no file, is added to a published document, at a path of its own, and then at a published path under another method; a published endpoint gains an optional parameter of such a shape; then the first document is added whole.
///
/// Expected behavior:
/// - each is one finding, which says that the check cannot compare the shape, and names the place.
#[test]
fn an_added_endpoint_whose_shape_cannot_be_followed_is_refused() {
    let (mut grown, mut beside, mut taken) = (api(), api(), api());
    let shape = json!({ "$ref": "shapes.json#/$defs/Card", "anyOf": [{ "$ref": "#/components/schemas/X" }] });
    let answers = json!({ "200": { "description": "", "content": { "application/json": { "schema": shape } } } });
    let listed = place(&mut taken, &format!("{READ}/parameters"));
    let more = json!({ "name": "more", "in": "query", "schema": shape });
    listed.as_array_mut().unwrap().push(more);
    object(&mut grown, "/paths").insert(
        "/more".to_owned(),
        json!({ "get": { "responses": answers } }),
    );
    object(&mut beside, "/paths/~1cards~1{card}")
        .insert("delete".to_owned(), json!({ "responses": answers }));
    let (was, shapes) = (format!("{:#}\n", api()), format!("{:#}\n", shapes()));
    let standing = |name: &str| branch(name, &[(PATH, &was), ("contracts/shapes.json", &shapes)]);
    let new = branch("api-unread-new", &[("contracts/shapes.json", &shapes)]);

    for (tree, document, at) in [
        (standing("api-unread"), &grown, "the path `/more`"),
        (
            standing("api-unread-method"),
            &beside,
            "`DELETE /cards/{card}`",
        ),
        (
            standing("api-unread-parameter"),
            &taken,
            "`GET /cards/{card}`, the parameter `more` in `query`",
        ),
        (new, &grown, "the document"),
    ] {
        tree.write(PATH, &format!("{document:#}\n"));
        let said = tree.xtask("schemas");
        let opening = format!(
            "[OUT-003] contracts/api.json:1: This check cannot compare the shape: {at}, a shape in it holds beside its reference `shapes.json#/$defs/Card` a `anyOf`"
        );
        assert_eq!(
            (said.exit, said.out.lines().count()),
            (Some(1), 1),
            "{}",
            said.out
        );
        assert!(said.out.starts_with(&opening), "{}", said.out);
    }
}

/// A change that means to alter a published endpoint says so in the trailer that every published shape has.
///
/// Scenario: a published endpoint is taken away, in a commit with no trailer, and then in one with a `Shape-Change` trailer for the document.
///
/// Expected behavior:
/// - the first is a finding, and the second none.
#[test]
fn an_endpoint_taken_away_on_purpose_says_so() {
    let mut fewer = api();
    object(&mut fewer, "/paths").remove("/cards/{card}/edit");
    let (was, shapes) = (format!("{:#}\n", api()), format!("{:#}\n", shapes()));
    let tree = branch(
        "api-meant",
        &[(PATH, &was), ("contracts/shapes.json", &shapes)],
    );
    tree.write(PATH, &format!("{fewer:#}\n"));
    let exit = |message: &str| {
        commit(&tree, message);
        tree.xtask("schemas").exit
    };

    let silent = exit("take away");
    let meant = exit("take away\n\nShape-Change: contracts/api.json no release holds it\n");

    assert_eq!([silent, meant], [Some(1), Some(0)]);
}
