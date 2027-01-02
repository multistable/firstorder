// SPDX-License-Identifier: Apache-2.0
//! The contract of the API, a document of `OpenAPI` 3.1 put together from the table of the endpoints and from the other contracts, each shape of which it refers to by its file and never repeats.

use serde_json::{Map, Value, json};

use self::schemes::{schemes, security};
use crate::Page;
use crate::endpoints::{
    ABSENT, AFTER, Answers, Asks, DELIVERY_LIMIT, EXPECT, Endpoint, IF_NONE_MATCH, KEY, LIMIT,
    LINES, LONGEST_RUNNER, Method, OF_BOARD, OF_CARD, OF_HOLDER, OF_OWNER, OF_ROLE, OF_TAG,
    OF_TYPE, PAGE_LIMIT, Query, REFUSED, Shape, Takes, declared,
};

mod schemes;

/// The version of the API, which its paths begin with. It is no release's: a document that named the release would change with each, though no endpoint did.
const VERSION: &str = "v1";

/// The media type of a body, and of an answer, that is one object of JSON.
const JSON: &str = "application/json";

/// Returns the document: a path for each endpoint of the table, in its order, the parameters that they share, and how a caller shows who they are.
pub(super) fn api() -> Value {
    let mut paths = Map::new();
    for endpoint in declared() {
        let method = match endpoint.address.method {
            Method::Get => "get",
            Method::Post => "post",
            Method::Put => "put",
            Method::Delete => "delete",
        };
        if let Value::Object(path) = paths
            .entry(endpoint.path())
            .or_insert_with(|| Value::Object(Map::new()))
        {
            path.insert(method.to_owned(), operation(endpoint).into());
        }
    }
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "firstorder",
            "version": VERSION,
            "description": "The endpoints that the program answers for an organisation. The `security` of each says which credentials open it, each by a scheme of its own, and every other is refused. The list under each scheme is the same: the permissions that the endpoint asks, as `permissions.json` publishes them, in the order in which it asks them. An endpoint's own description says where another permission is asked in the place of one of these, where one is asked only for what is not the caller's own, and where a caller who lacks one is answered with what they may read and is not refused. Where the list is empty it names none, and the description says who alone calls it, or that whoever calls asks of themselves alone; a command that a turn sends is judged by the permission of the same command to a card. Each command is judged by its permission, and so is the making of a pool, the end of a token that is not the caller's own, and each read but a caller's of themselves, the feed's line by line: `docs/spec/access.md` says what else judges who may act on a card. One endpoint that a credential opens names no organisation in its path, since it answers for the credential's own. And no credential opens one, which is no organisation's: a forge sends its deliveries there and signs each, and the program finds whose it is. A shape that another contract of this folder publishes is referred to there, by the contract's file.",
        },
        "jsonSchemaDialect": "https://json-schema.org/draft/2020-12/schema",
        "paths": paths,
        "components": {
            "parameters": parameters(),
            "securitySchemes": schemes(),
        },
    })
}

/// Returns what the document says that `endpoint` does: what its row says; who calls it, where it asks no permission; and what the row says of who sends it.
fn described(endpoint: &Endpoint) -> String {
    let calls = match endpoint.asks {
        Asks::Permissions { first: _, also: _ } => None,
        Asks::OwnOr(_) => Some("What is the caller's own asks no permission."),
        Asks::Connector => {
            Some("A connector alone calls it, or the platform, and it asks no permission.")
        }
        Asks::Pool => Some("The pool's runner alone calls it, and it asks no permission."),
        Asks::Attempt => Some(by_a_turn(endpoint.takes)),
        Asks::Themselves => {
            Some("Whoever calls asks of themselves alone, and it asks no permission.")
        }
        Asks::Signature => Some(
            "A forge alone calls it: it signs what it sends with the secret of the app that the path names, and the endpoint asks no permission.",
        ),
    };
    let says = [Some(endpoint.says), calls, endpoint.sent_by];
    says.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

/// Returns who calls an endpoint of a turn host's, which `takes` what it takes, and what judges the call.
const fn by_a_turn(takes: Takes) -> &'static str {
    match takes {
        Takes::Command(_) => {
            "The attempt's turn host alone calls it, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card."
        }
        Takes::Nothing | Takes::Call(_) | Takes::Make(_) | Takes::Delivery => {
            "The attempt's turn host alone calls it, and it asks no permission."
        }
    }
}

/// Returns what the document says of `endpoint`.
fn operation(endpoint: &Endpoint) -> Map<String, Value> {
    let path = endpoint.path();
    let mut names: Vec<&str> = path
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}'))
        .map(|(name, _)| match (endpoint.asks, name) {
            (Asks::Attempt, "card") => "turns-card",
            (_, name) => name,
        })
        .collect();
    match endpoint.takes {
        Takes::Command(_) => names.push("key"),
        Takes::Make(_) => names.push("if-none-match"),
        Takes::Nothing | Takes::Call(_) | Takes::Delivery => {}
    }
    names.extend(endpoint.query.iter().map(|name| match name {
        Query::Expect => "expect",
        Query::After => "after",
        Query::OfCard => "of-card",
        Query::Limit => "limit",
        Query::AfterId => "after-id",
        Query::AfterCard => "after-card",
        Query::OfBoard => "of-board",
        Query::OfRole => "of-role",
        Query::OfOwner => "of-owner",
        Query::OfHolder => "of-holder",
        Query::OfTag => "of-tag",
        Query::OfType => "of-type",
        Query::AsksOfCard => "asks-of-card",
        Query::AfterAsk => "after-ask",
    }));
    let mut operation = Map::from_iter([
        ("operationId".to_owned(), endpoint.name().into()),
        ("description".to_owned(), described(endpoint).into()),
        ("security".to_owned(), security(endpoint)),
        (
            "parameters".to_owned(),
            names
                .iter()
                .map(|name| json!({ "$ref": format!("#/components/parameters/{name}") }))
                .collect(),
        ),
    ]);
    if let Some(body) = body(endpoint) {
        operation.insert("requestBody".to_owned(), body);
    }
    operation.insert("responses".to_owned(), responses(endpoint.answers));
    operation
}

/// Returns what the document says of the body of a request to `endpoint`, none where it takes none.
fn body(endpoint: &Endpoint) -> Option<Value> {
    let (held, what, limit, more) = match endpoint.takes {
        Takes::Nothing => return None,
        Takes::Command(shape) => (
            content(JSON, shape),
            "The command's arguments",
            LIMIT,
            String::new(),
        ),
        Takes::Call(shape) => {
            // Of those that call so, a pool's runner alone gives itself an id.
            let longest = match endpoint.asks {
                Asks::Pool => format!(
                    " The id that its `runner` gives is {LONGEST_RUNNER} characters at most."
                ),
                Asks::Attempt
                | Asks::Connector
                | Asks::Themselves
                | Asks::Permissions { first: _, also: _ }
                | Asks::OwnOr(_)
                | Asks::Signature => String::new(),
            };
            (content(JSON, shape), "What the call says", LIMIT, longest)
        }
        Takes::Make(shape) => (
            content(JSON, shape),
            "What the caller writes of the object",
            LIMIT,
            String::new(),
        ),
        Takes::Delivery => (
            json!({ JSON: {} }),
            "The delivery, as its forge writes one",
            DELIVERY_LIMIT,
            String::new(),
        ),
    };
    Some(json!({
        "description": format!("{what}, in {limit} bytes at most: a longer body is refused before it is read whole.{more}"),
        "required": true,
        "content": held,
    }))
}

/// Returns what the document says of an endpoint that answers `answers`: its one answer where it did what was asked, and its refusal, a shape of the same contract.
fn responses(answers: Answers) -> Value {
    let refused = Shape {
        contract: answers.contract(),
        definition: REFUSED,
    };
    let (did, result) = match answers {
        Answers::Envelope(shape) => ("It did what was asked.", content(JSON, shape)),
        Answers::Lines(shape) => (
            "It did what was asked: lines, each one object of the shape, ended by a line feed.",
            content(LINES, shape),
        ),
    };
    json!({
        "200": {
            "description": did,
            "content": result,
        },
        "default": {
            "description": "It did not: a refusal, with the HTTP status of its class. A request that HTTP itself cannot read is answered with a status of the 4xx kind and no body, or not at all.",
            "content": content(JSON, refused),
        },
    })
}

/// Returns a body of the media type `media` that `shape` is the shape of, by a reference to it.
fn content(media: &str, shape: Shape) -> Value {
    let Shape {
        contract,
        definition,
    } = shape;
    json!({
        media: {
            "schema": { "$ref": format!("{contract}#/$defs/{definition}") },
        },
    })
}

/// Returns each parameter that an endpoint may take, by the name that its path, or [`operation`], refers to it by.
fn parameters() -> Value {
    let mut all = of_a_path();
    let sent = json!({
        "key": {
            "name": KEY,
            "in": "header",
            "required": true,
            "description": "The command's key, which the caller makes at random for each command: 1 to 255 visible ASCII characters. The same command sent again under it is answered as it was the first time, and writes nothing.",
            "schema": { "type": "string", "minLength": 1, "maxLength": 255, "pattern": "^[!-~]*$" },
        },
        "if-none-match": {
            "name": IF_NONE_MATCH,
            "in": "header",
            "required": true,
            "description": "That there is no object of the id that the path names, as `*`: the request makes one, and is refused `already_exists` where there is one.",
            "schema": { "type": "string", "const": ABSENT },
        },
        "expect": {
            "name": EXPECT,
            "in": "query",
            "required": false,
            "description": "The revision of the card that the caller read. The command is refused `stale` where the card is at another.",
            "schema": { "type": "integer", "minimum": 1, "maximum": u32::MAX },
        },
        "after": {
            "name": AFTER,
            "in": "query",
            "required": false,
            "description": "In the feed, `after` is the number of a line, its `seq`. The page begins after that line: it is the `after` of the page before, which its end holds. Without it the page begins at the log's first line.",
            "schema": { "$ref": "feed.json#/$defs/Seq" },
        },
        "of-card": {
            "name": OF_CARD,
            "in": "query",
            "required": false,
            "description": "The one card whose lines the page holds, by its id. Without it the page is of the whole log.",
            "schema": { "$ref": "feed.json#/$defs/CardId" },
        },
        "limit": {
            "name": PAGE_LIMIT,
            "in": "query",
            "required": false,
            "description": "The most objects that the page holds. Without it the page holds 100 at the most. A page may hold fewer than it is asked for, where more would pass the bytes that a client reads: its `truncated` says whether more follow.",
            "schema": { "type": "integer", "minimum": 1, "maximum": Page::<()>::MOST },
        },
        "after-id": {
            "name": AFTER,
            "in": "query",
            "required": false,
            "description": "In a list of the objects of a collection, `after` is an object's id. The page begins after that id, in the order of the ids, whether an object has it or not: it is the `after` of the page before. Without it the page begins at the collection's first object.",
            "schema": { "type": "string" },
        },
    });
    if let Value::Object(sent) = sent {
        all.extend(sent);
    }
    all.extend(of_a_list_of_cards());
    all.extend(of_a_list_of_asks());
    Value::Object(all)
}

/// Returns each part of a path that an endpoint may take, by its name there, but for the card of a turn: a path names it `card` as it does any other, and takes its id alone.
fn of_a_path() -> Map<String, Value> {
    [
        (
            "org",
            "The organisation, by its id: the one that the caller's credential names.",
            json!({ "$ref": "organisation-id.json" }),
        ),
        (
            "card",
            "The card, by its id or by its key.",
            json!({ "type": "string" }),
        ),
        (
            "turns-card",
            "The card of the turn, by its id alone, as the attempt's claim gives it: its key names it in no path of a turn host's.",
            json!({ "$ref": "work-order.json#/$defs/CardId" }),
        ),
        (
            "turn",
            "The turn, by its number on its card, as the attempt's claim gives it.",
            json!({ "type": "string", "pattern": NUMBER }),
        ),
        (
            "pool",
            "The pool, by its id: the one whose token its runner shows, or the one to make.",
            json!({ "type": "string" }),
        ),
        (
            "board",
            "The board, by its id.",
            json!({ "type": "string" }),
        ),
        ("tag", "The tag, by its id.", json!({ "type": "string" })),
        (
            "app",
            "The app that the delivery is told to, by the name of its forge: `github`.",
            json!({ "type": "string" }),
        ),
        (
            "repository",
            "The repository, by its id, and never by its name at the forge.",
            json!({ "type": "string" }),
        ),
        (
            "token",
            "The token, by its id, as the list of the tokens gives it, and never by its text.",
            json!({ "$ref": "tokens.json#/$defs/TokenId" }),
        ),
    ]
    .into_iter()
    .map(|(key, says, schema)| {
        let parameter = json!({
            "name": if key == "turns-card" { "card" } else { key },
            "in": "path",
            "required": true,
            "description": says,
            "schema": schema,
        });
        (key.to_owned(), parameter)
    })
    .collect()
}

/// Returns each parameter that the query of a list of cards alone may hold: what narrows it, and the card after which its page begins.
fn of_a_list_of_cards() -> Map<String, Value> {
    [
        (
            "of-board",
            OF_BOARD,
            "The one board whose cards the list holds, by its id. Without it the list is of every board but those that the policy hides, whose cards are listed only where this names the board.",
            json!({ "$ref": "cards-page.json#/$defs/BoardId" }),
        ),
        (
            "of-role",
            OF_ROLE,
            "The one role whose columns' cards the page holds. It narrows no count: `columns` tells of every role all the same. One that the program does not know is refused.",
            json!({ "$ref": "commands.json#/$defs/Role" }),
        ),
        (
            "of-owner",
            OF_OWNER,
            "The one owner whose cards the list holds, by the id of their actor.",
            json!({ "$ref": "cards-page.json#/$defs/ActorId" }),
        ),
        (
            "of-holder",
            OF_HOLDER,
            "The one holder whose cards the list holds: the program as `program`, no one as `no_one`, or a person by the id of their actor.",
            json!({ "type": "string", "pattern": whose() }),
        ),
        (
            "of-tag",
            OF_TAG,
            "The one tag that each card of the list carries, by its id.",
            json!({ "$ref": "cards-page.json#/$defs/TagId" }),
        ),
        (
            "of-type",
            OF_TYPE,
            "The one type that each card of the list is of, by its name.",
            json!({ "$ref": "cards-page.json#/$defs/CardType" }),
        ),
        (
            "after-card",
            AFTER,
            "In a list of cards, `after` is a card, by the number of the line that created it, and never by its id. The page begins after that card, the newest first: it is the `after` of the page before. Without it the page begins at the newest.",
            json!({ "type": "string", "pattern": LINE }),
        ),
    ]
    .map(|(key, name, says, schema)| queried(key, name, says, &schema))
    .into_iter()
    .collect()
}

/// Returns each parameter that the query of a list of asks alone may hold: the card whose asks it holds, and the ask after which its page begins.
fn of_a_list_of_asks() -> Map<String, Value> {
    [
        (
            "asks-of-card",
            OF_CARD,
            "The one open card whose asks the list holds, by its id: every one that is not settled, whomever it waits for. Without it the list is of the asks that wait for the caller, on every open card that they may read.",
            json!({ "$ref": "asks-page.json#/$defs/CardId" }),
        ),
        (
            "after-ask",
            AFTER,
            "In a list of asks, `after` is an ask, by the number of the line that put it, and never by its id. The page begins after that ask, the one put first first: it is the `after` of the page before, which holds its place though that ask was settled since. Without it the page begins at the one put first.",
            json!({ "type": "string", "pattern": LINE }),
        ),
    ]
    .map(|(key, name, says, schema)| queried(key, name, says, &schema))
    .into_iter()
    .collect()
}

/// The form of a turn's number in a path: with no sign, and no zero before it.
const NUMBER: &str = "^[1-9][0-9]*$";

/// Returns the form of a holder in a query: one of the two words, or an actor's id in any of the forms in which an id is read, as the crate `uuid` reads one, with its hyphens or without them, in braces or as a URN.
fn whose() -> String {
    let id = "[0-9A-Fa-f]{8}(-[0-9A-Fa-f]{4}){3}-[0-9A-Fa-f]{12}";
    format!(
        "^(program|no_one|[0-9A-Fa-f]{{32}}|{id}|\\{{{id}\\}}|[Uu][Rr][Nn]:[Uu][Uu][Ii][Dd]:{id})$"
    )
}

/// The form of a line's number where a query gives it as the text that a page's `after` holds.
const LINE: &str = "^0*[1-9][0-9]*$";

/// Returns, under `key`, the parameter that a query may hold and may leave out: its name there, what it says, and the schema of its value.
fn queried(key: &str, name: &str, says: &str, schema: &Value) -> (String, Value) {
    let parameter = json!({
        "name": name,
        "in": "query",
        "required": false,
        "description": says,
        "schema": schema,
    });
    (key.to_owned(), parameter)
}
