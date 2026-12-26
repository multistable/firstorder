// SPDX-License-Identifier: Apache-2.0
//! A parameter added to a published endpoint: an optional one of its query is growth, and any other is none.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{Case, EDIT, READ, api, assert_each_is_refused, object, place, said, said_over};

/// Where the repository's own document states the edit of a card.
const EDITED: &str = "/paths/~1v1~1orgs~1{org}~1cards~1{card}~1edit/post";

/// Where the repository's own document states the read of a card.
const SHOWN: &str = "/paths/~1v1~1orgs~1{org}~1cards~1{card}/get";

/// The place past the end of every list.
const LAST: usize = usize::MAX;

/// One change of the document that passes: its name, and what it does.
type Growth<'a> = (&'a str, &'a dyn Fn(&mut Value));

/// Returns a parameter named `planted` that stands at `place` in a request, and that a caller may leave out.
fn optional(place: &str) -> Value {
    json!({ "name": "planted", "in": place, "required": false, "schema": { "type": "integer" } })
}

/// Lists `entry` among the parameters of the endpoint `at`, before the one that stands at `index`, or last.
fn list(document: &mut Value, at: &str, index: usize, entry: Value) {
    let endpoint = object(document, at);
    let listed = endpoint.entry("parameters").or_insert_with(|| json!([]));
    let listed = listed.as_array_mut().expect(at);
    listed.insert(index.min(listed.len()), entry);
}

/// Adds `parameter` to the components as `planted`, and lists a reference to it as [`list`] does.
fn plant(document: &mut Value, at: &str, index: usize, parameter: Value) {
    object(document, "/components/parameters").insert("planted".to_owned(), parameter);
    let entry = json!({ "$ref": "#/components/parameters/planted" });
    list(document, at, index, entry);
}

/// Returns the repository's own document of endpoints, and each other contract by its path.
fn published() -> (Value, Vec<(String, String)>) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
    let names = fs::read_dir(&folder).unwrap();
    let names = names.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let beside = names
        .filter(|name| name != "api.json")
        .map(|name| (format!("contracts/{name}"), read(&name)))
        .collect();
    (serde_json::from_str(&read("api.json")).unwrap(), beside)
}

/// A published endpoint may take one more parameter in its query, where a caller may leave it out: each older call says what it said.
///
/// Scenario: each change starts from a document of two endpoints, and gives a published one a parameter that is optional and stands in the query: by a reference, listed first, in the middle and last; with no word on whether it is required; stated in the list itself; by a reference to a reference; and to an endpoint that took none.
///
/// Expected behavior:
/// - none is a finding.
#[test]
fn an_optional_parameter_added_to_a_published_query_is_no_finding() {
    let mut bare = api();
    object(&mut bare, READ).remove("parameters");
    let shapes = format!("{:#}\n", super::shapes());
    let beside = [("contracts/shapes.json", &*shapes)];
    let cases: [Growth<'_>; 6] = [
        ("api-added-first", &|document| {
            plant(document, EDIT, 0, optional("query"));
        }),
        ("api-added-middle", &|document| {
            plant(document, EDIT, 1, optional("query"));
        }),
        ("api-added-last", &|document| {
            plant(document, EDIT, LAST, optional("query"));
        }),
        ("api-added-unsaid", &|document| {
            let mut unsaid = optional("query");
            unsaid.as_object_mut().unwrap().remove("required");
            plant(document, READ, LAST, unsaid);
        }),
        ("api-added-own", &|document| {
            list(document, EDIT, LAST, optional("query"));
        }),
        ("api-added-through", &|document| {
            let named = json!({ "$ref": "#/components/parameters/further" });
            plant(document, EDIT, LAST, named);
            let components = object(document, "/components/parameters");
            components.insert("further".to_owned(), optional("query"));
        }),
    ];

    let mut wrong: Vec<_> = cases
        .iter()
        .map(|(name, change)| (*name, said(name, change)))
        .collect();
    let alone = said_over("api-added-alone", &bare, &beside, &|document| {
        plant(document, READ, LAST, optional("query"));
    });
    wrong.push(("api-added-alone", alone));
    wrong.retain(|(_, said)| *said != (Some(0), Vec::new()));

    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Any other parameter that a published endpoint comes to take is refused, and an optional one hides no other change of the list.
///
/// Scenario: each change starts from a document whose edit of a card takes three parameters, and adds one: optional, in a header, a cookie and the path; by a reference that names nothing, and by one that names itself; and optional in the query, while two published ones change places, and while one is taken away.
///
/// Expected behavior:
/// - each is one finding, of the endpoint, which names the parameter, or says that the order is another.
#[test]
fn any_other_parameter_added_to_a_published_endpoint_is_refused() {
    let order = "`POST /cards/{card}/edit` lists its parameters in another order, or one of them another number of times";
    let cases: [Case<'_>; 7] = [
        (
            "api-added-header",
            &|document| plant(document, EDIT, LAST, optional("header")),
            "`POST /cards/{card}/edit` now takes the parameter `planted` in `header`",
        ),
        (
            "api-added-cookie",
            &|document| plant(document, EDIT, LAST, optional("cookie")),
            "`POST /cards/{card}/edit` now takes the parameter `planted` in `cookie`",
        ),
        (
            "api-added-path",
            &|document| plant(document, EDIT, LAST, optional("path")),
            "`POST /cards/{card}/edit` now takes the parameter `planted` in `path`",
        ),
        (
            "api-added-nothing",
            &|document| {
                let entry = json!({ "$ref": "#/components/parameters/none" });
                list(document, EDIT, LAST, entry);
            },
            "`POST /cards/{card}/edit` now takes the parameter `{\"$ref\":\"#/components/parameters/none\"}`",
        ),
        (
            "api-added-loop",
            &|document| {
                let itself = json!({ "$ref": "#/components/parameters/planted" });
                plant(document, EDIT, LAST, itself);
            },
            "`POST /cards/{card}/edit` now takes the parameter `{\"$ref\":\"#/components/parameters/planted\"}`",
        ),
        (
            "api-added-and-order",
            &|document| {
                let listed = place(document, &format!("{EDIT}/parameters"));
                listed.as_array_mut().unwrap().swap(0, 1);
                plant(document, EDIT, 1, optional("query"));
            },
            order,
        ),
        (
            "api-added-and-gone",
            &|document| {
                let listed = place(document, &format!("{EDIT}/parameters"));
                listed.as_array_mut().unwrap().pop();
                plant(document, EDIT, LAST, optional("query"));
            },
            "`POST /cards/{card}/edit` no longer takes the parameter `expect` in `query`",
        ),
    ];

    assert_each_is_refused(&cases);
}

/// A word beside a reference makes no parameter optional, and one that is optional is refused where such a word says that it is not.
///
/// Scenario: a published endpoint comes to list a reference to a required parameter, beside which stands `required: false`; and then one to an optional parameter, beside which stands `required: true`.
///
/// Expected behavior:
/// - each is one finding, which names the parameter that the endpoint now takes.
#[test]
fn a_word_beside_a_reference_makes_no_parameter_optional() {
    let cases: [Case<'_>; 2] = [
        (
            "api-added-said-optional",
            &|document| {
                let entry = json!({ "$ref": "#/components/parameters/spare", "required": false });
                list(document, EDIT, LAST, entry);
            },
            "`POST /cards/{card}/edit` now takes the parameter `spare` in `query`",
        ),
        (
            "api-added-said-required",
            &|document| {
                let entry = json!({ "$ref": "#/components/parameters/expect", "required": true });
                list(document, READ, LAST, entry);
            },
            "`GET /cards/{card}` now takes the parameter `expect` in `query`",
        ),
    ];

    assert_each_is_refused(&cases);
}

/// The repository's own document takes one more optional parameter, and no required one.
///
/// Scenario: over the document that the repository publishes, the edit of a card, and then the read of one, lists a parameter of its query that is new and optional; then the edit lists one that is required.
///
/// Expected behavior:
/// - neither optional one is a finding;
/// - the required one is one, which names the endpoint and the parameter.
#[test]
fn the_published_document_takes_one_more_optional_parameter() {
    let (document, beside) = published();
    let beside: Vec<_> = beside
        .iter()
        .map(|(path, text)| (&**path, &**text))
        .collect();
    let over = |name: &str, at: &str, parameter: &Value| {
        said_over(name, &document, &beside, &|document| {
            plant(document, at, LAST, parameter.clone());
        })
    };
    let mut required = optional("query");
    required["required"] = true.into();

    let edited = over("api-real-edit", EDITED, &optional("query"));
    let shown = over("api-real-read", SHOWN, &optional("query"));
    let refused = over("api-real-required", EDITED, &required);

    let none = (Some(0), Vec::new());
    let found =
        "`POST /v1/orgs/{org}/cards/{card}/edit` now takes the parameter `planted` in `query`";
    assert_eq!(
        [edited, shown, refused],
        [none.clone(), none, (Some(1), vec![found.to_owned()])]
    );
}
