// SPDX-License-Identifier: Apache-2.0
//! What a published endpoint takes and answers, compared: its parameters, its body, its answers, and the shapes that they refer to.

use serde_json::{Value, json};

use super::{
    Case, EDIT, PATH, READ, api, assert_each_is_refused, branch, commit, object, place, shapes,
};

/// A published endpoint takes the parameters that it took, each as it was.
///
/// Scenario: each change starts from a document whose edit of a card takes three parameters, each a reference to a component:
/// - in the endpoint's list, a required one is added; the optional one is taken away; one is listed twice; and two change places;
/// - in the components, the optional one comes to be required, or a required one not to be; one has another name on the wire; one's schema gains a bound; and one is taken away.
///
/// Expected behavior:
/// - each is one finding: of the endpoint, for its list, which gives the parameter's name and where it stands in a request; and of the component, once however many endpoints refer to it.
#[test]
fn a_published_endpoint_takes_the_parameters_that_it_took() {
    let listed = format!("{EDIT}/parameters");
    let list = |document: &mut Value, change: &dyn Fn(&mut Vec<Value>)| {
        change(place(document, &listed).as_array_mut().unwrap());
    };
    let cases: [Case<'_>; 9] = [
        (
            "api-parameter-required",
            &|document| {
                list(document, &|parameters| {
                    parameters.push(json!({ "$ref": "#/components/parameters/spare" }));
                });
            },
            "`POST /cards/{card}/edit` now takes the parameter `spare` in `query`",
        ),
        (
            "api-parameter-gone",
            &|document| {
                list(document, &|parameters| {
                    parameters.pop();
                });
            },
            "`POST /cards/{card}/edit` no longer takes the parameter `expect` in `query`",
        ),
        (
            "api-parameter-twice",
            &|document| {
                list(document, &|parameters| {
                    parameters.push(parameters[0].clone());
                });
            },
            "`POST /cards/{card}/edit` lists its parameters in another order, or one of them another number of times",
        ),
        (
            "api-parameter-order",
            &|document| list(document, &|parameters| parameters.swap(0, 1)),
            "`POST /cards/{card}/edit` lists its parameters in another order, or one of them another number of times",
        ),
        (
            "api-component-required",
            &|document| {
                place(document, "/components/parameters/expect")["required"] = true.into();
            },
            "the `parameters` component `expect` said `required` of `false`, and says `true`",
        ),
        (
            "api-component-optional",
            &|document| place(document, "/components/parameters/card")["required"] = false.into(),
            "the `parameters` component `card` said `required` of `true`, and says `false`",
        ),
        (
            "api-component-name",
            &|document| place(document, "/components/parameters/key")["name"] = "key".into(),
            "the `parameters` component `key` said `name` of `\"idempotency-key\"`, and says `\"key\"`",
        ),
        (
            "api-component-bound",
            &|document| {
                place(document, "/components/parameters/card/schema")["maxLength"] = 9.into();
            },
            "the `parameters` component `card`, its shape was `{\"type\":\"string\"}`, and is `{\"type\":\"string\",\"maxLength\":9}`",
        ),
        (
            "api-component-gone",
            &|document| {
                object(document, "/components/parameters").remove("card");
            },
            "the `parameters` component `card` is gone",
        ),
    ];

    assert_each_is_refused(&cases);
}

/// A published endpoint takes the body that it took and answers what it answered.
///
/// Scenario: each change starts from a document whose edit of a card takes a body and answers two ways, and alters it in one: the body refers to another shape, is no longer required, is taken away, or may be sent in another form; an endpoint with no body gains one; the answer refers to another shape, is gone, or is said in another form; its form says a field that it did not; and an answer is added.
///
/// Expected behavior:
/// - each is one finding, which names the endpoint, whether its body or its answer, and what stands there now.
#[test]
fn a_published_endpoint_takes_and_answers_what_it_did() {
    let body = format!("{EDIT}/requestBody");
    let answers = format!("{EDIT}/responses");
    let done = format!("{answers}/200");
    let refer = |document: &mut Value, at: &str, to: &str| {
        place(document, &format!("{at}/content/application~1json/schema"))["$ref"] = to.into();
    };
    let cases: [Case<'_>; 10] = [
        (
            "api-body-shape",
            &|document| refer(document, &body, "shapes.json#/$defs/Card"),
            "`POST /cards/{card}/edit`, its body as `application/json`, its shape was `{\"$ref\":\"shapes.json#/$defs/Edit\"}`, and is `{\"$ref\":\"shapes.json#/$defs/Card\"}`",
        ),
        (
            "api-body-required",
            &|document| place(document, &body)["required"] = false.into(),
            "`POST /cards/{card}/edit`, its body said `required` of `true`, and says `false`",
        ),
        (
            "api-body-gone",
            &|document| {
                object(document, EDIT).remove("requestBody");
            },
            "`POST /cards/{card}/edit` no longer takes a body",
        ),
        (
            "api-body-form",
            &|document| {
                object(document, &format!("{body}/content"))
                    .insert("text/plain".to_owned(), json!({}));
            },
            "`POST /cards/{card}/edit`, its body as `text/plain` is new",
        ),
        (
            "api-body-new",
            &|document| place(document, READ)["requestBody"] = json!({ "content": {} }),
            "`GET /cards/{card}` now takes a body",
        ),
        (
            "api-answer-shape",
            &|document| refer(document, &done, "shapes.json#/$defs/Edit"),
            "`POST /cards/{card}/edit`, its answer `200` as `application/json`, its shape was `{\"$ref\":\"shapes.json#/$defs/Card\"}`, and is `{\"$ref\":\"shapes.json#/$defs/Edit\"}`",
        ),
        (
            "api-answer-gone",
            &|document| {
                object(document, &answers).remove("default");
            },
            "`POST /cards/{card}/edit`, its answer `default` is gone",
        ),
        (
            "api-answer-form",
            &|document| {
                let content = object(document, &format!("{done}/content"));
                content.insert("text/plain".to_owned(), json!({}));
            },
            "`POST /cards/{card}/edit`, its answer `200` as `text/plain` is new",
        ),
        (
            "api-answer-new",
            &|document| {
                object(document, &answers)
                    .insert("202".to_owned(), json!({ "description": "Later." }));
            },
            "`POST /cards/{card}/edit`, its answer `202` is new",
        ),
        (
            "api-form-field",
            &|document| {
                place(document, &format!("{done}/content/application~1json"))["encoding"] =
                    json!({});
            },
            "`POST /cards/{card}/edit`, its answer `200` as `application/json` now says `encoding` of `{}`",
        ),
    ];

    assert_each_is_refused(&cases);
}

/// What an endpoint's shape refers to in another contract is compared through the reference, and judged under the document of the endpoints, once.
///
/// Scenario: the document stays as it was, and the contract that it refers to changes: its `Card`, which both endpoints answer, gains an optional field; then loses a known value; then its `Edit`, a body, comes to require a field; then its `Form`, which a parameter that an endpoint states itself takes, loses a known value; each loss is said in a trailer for that contract alone.
///
/// Expected behavior:
/// - the field added is no finding;
/// - each loss is one finding under the document, which names the first endpoint that refers to the shape.
#[test]
fn a_shape_that_an_endpoint_refers_to_is_compared_through_the_reference() {
    let said = |name: &str, change: &dyn Fn(&mut Value)| {
        let mut changed = shapes();
        change(&mut changed);
        let (api, was) = (format!("{:#}\n", api()), format!("{:#}\n", shapes()));
        let tree = branch(name, &[(PATH, &api), ("contracts/shapes.json", &was)]);
        tree.write("contracts/shapes.json", &format!("{changed:#}\n"));
        commit(
            &tree,
            "change\n\nShape-Change: contracts/shapes.json no release holds it\n",
        );
        let said = tree.xtask("schemas");
        let found = said.out.lines().map(|line| {
            let (what, _) = line.split_once(" — fix: ").expect(line);
            what.to_owned()
        });
        (said.exit, found.collect::<Vec<_>>())
    };

    let grown = said("api-through-grown", &|shapes| {
        shapes["$defs"]["Card"]["properties"]["more"] = json!({ "type": "string" });
    });
    let narrowed = said("api-through-value", &|shapes| {
        object(shapes, "/$defs/Card/properties/state/x-known-values").remove("shut");
    });
    let required = said("api-through-required", &|shapes| {
        shapes["$defs"]["Edit"]["required"] = json!(["title"]);
    });
    let taken = said("api-through-parameter", &|shapes| {
        object(shapes, "/$defs/Form/x-known-values").remove("long");
    });

    let value = "[OUT-003] contracts/api.json:1: A program that reads the older shape cannot read this one: `GET /cards/{card}`, its answer `200` as `application/json`, its shape, `state` no longer knows the value `shut`.";
    let field = "[OUT-003] contracts/api.json:1: A program that writes the older shape writes what this one refuses: `POST /cards/{card}/edit`, its body as `application/json`, its shape now requires `title`.";
    let form = "[OUT-003] contracts/api.json:1: A program that reads the older shape cannot read this one: `GET /cards/{card}`, the parameter `as` in `query`, its shape no longer knows the value `long`.";
    assert_eq!(
        [grown, narrowed, required, taken],
        [
            (Some(0), Vec::new()),
            (Some(1), vec![value.to_owned()]),
            (Some(1), vec![field.to_owned()]),
            (Some(1), vec![form.to_owned()]),
        ]
    );
}

/// In a shape that the document states itself, a `description` beside the shape or a field of it may change, and all else that has a sentence's name is held.
///
/// Scenario: a parameter's shape says a `summary`, a `default` and a `not` that each hold a `description`, and a field with a `description` and two known values, one of them named `summary`; each change alters one of these texts, or takes that known value away.
///
/// Expected behavior:
/// - the field's `description` is no finding;
/// - each of the others is one, which names what the shape said.
#[test]
fn a_shape_is_held_to_all_that_it_says_but_its_descriptions() {
    let shape = "/components/parameters/expect/schema";
    let mut document = api();
    *place(&mut document, shape) = json!({
        "type": "object",
        "summary": "One.",
        "default": { "description": "One." },
        "not": { "description": "One." },
        "properties": { "state": { "type": "string", "description": "One.", "x-known-values": { "open": "Open.", "summary": "Short." } } },
    });
    let said = |name: &str, change: &dyn Fn(&mut Value)| {
        let mut changed = document.clone();
        change(place(&mut changed, shape));
        let [was, is, shapes] =
            [&document, &changed, &shapes()].map(|contract| format!("{contract:#}\n"));
        let tree = branch(name, &[(PATH, &was), ("contracts/shapes.json", &shapes)]);
        tree.write(PATH, &is);
        let said = tree.xtask("schemas");
        let found = said.out.lines().map(|line| {
            let (what, _) = line.split_once(". — fix: ").expect(line);
            what.to_owned()
        });
        (said.exit, found.collect::<Vec<_>>())
    };

    let described = said("api-shape-field", &|shape| {
        shape["properties"]["state"]["description"] = "Two.".into();
    });
    let held = [
        said("api-shape-summary", &|shape| {
            shape["summary"] = "Two.".into();
        }),
        said("api-shape-default", &|shape| {
            shape["default"]["description"] = "Two.".into();
        }),
        said("api-shape-not", &|shape| {
            shape["not"]["description"] = "Two.".into();
        }),
        said("api-shape-value", &|shape| {
            object(shape, "/properties/state/x-known-values").remove("summary");
        }),
    ];

    assert_eq!(described, (Some(0), Vec::new()));
    let found = [
        " said `summary` of `\"One.\"`, and says `\"Two.\"`",
        " said `default` of `{\"description\":\"One.\"}`, and says `{\"description\":\"Two.\"}`",
        " said `not` of `{\"description\":\"One.\"}`, and says `{\"description\":\"Two.\"}`",
        ", `state` no longer knows the value `summary`",
    ];
    let opening = "[OUT-003] contracts/api.json:1: A program that reads the older shape cannot read this one: the `parameters` component `expect`, its shape";
    assert_eq!(
        held,
        found.map(|what| (Some(1), vec![format!("{opening}{what}")]))
    );
}
