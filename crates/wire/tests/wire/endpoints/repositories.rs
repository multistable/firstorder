// SPDX-License-Identifier: Apache-2.0
//! The reads of an organisation's repositories, as the contract of the endpoints publishes them.

use serde_json::{Value, json};

use super::by_people_and_automations;
use crate::contracts::{API, schema};

/// The two reads of the repositories are published as one that lists them a page at a time and one that names a repository, each answered as the repositories' own contract says.
///
/// Scenario: the endpoints `GET /v1/orgs/{org}/repositories` and `GET /v1/orgs/{org}/repositories/{repository}` of the committed contract are read, with the parameter that names the repository.
///
/// Expected behavior:
/// - each declares `repository.read`, takes no body, and is refused as the repositories' contract states;
/// - the first takes its organisation, `limit` and `after`, and answers a page; the second takes its organisation and the repository, and answers it;
/// - the repository is a part of the path, by its id, which must be given.
#[test]
fn the_contract_holds_the_two_reads_of_the_repositories() {
    let api = schema(API);

    for (path, takes, answers) in [
        (
            "/v1/orgs/{org}/repositories",
            vec!["org", "limit", "after-id"],
            "ListAnswered",
        ),
        (
            "/v1/orgs/{org}/repositories/{repository}",
            vec!["org", "repository"],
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
        assert_eq!(
            read["security"],
            by_people_and_automations(&["repository.read"])
        );
        assert_eq!(read.get("requestBody"), None);
        assert_eq!(
            shape("200"),
            &json!(format!("repositories.json#/$defs/{answers}"))
        );
        assert_eq!(shape("default"), "repositories.json#/$defs/Refused");
    }
    let repository = &api["components"]["parameters"]["repository"];
    assert_eq!(
        (
            &repository["name"],
            &repository["in"],
            &repository["required"]
        ),
        (&json!("repository"), &json!("path"), &json!(true))
    );
}
