// SPDX-License-Identifier: Apache-2.0
//! The endpoints of an organisation's repositories: where a router mounts each, and their rows of the table.

use super::pages::LISTED;
use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;
use crate::object::RepositorySpec;

/// Where a router mounts the read that lists the repositories of the organisation that `{org}` names, a page at a time, with no body.
pub const REPOSITORIES_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/repositories",
};

/// Where a router mounts the read of the repository that `{repository}` names, by its id, with no body.
pub const REPOSITORY_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/repositories/{repository}",
};

/// The rows of the repositories' endpoints: the list of them, and the read of one.
pub(super) const ROWS: &[Endpoint] = &[
    Endpoint {
        collection: RepositorySpec::COLLECTION,
        act: "list",
        address: REPOSITORIES_AT,
        answers_as: "repositories",
        asks: Asks::one(Permission::RepositoryRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: LISTED,
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "repositories.json",
            definition: "ListAnswered",
        }),
        says: "Lists a page of the repositories that an organisation's policy names, in the order of their ids and not in the order in which a change lands, each as the read of it answers it. Where more follow, the page's `after` says after which repository the next begins.",
        sent_by: None,
    },
    Endpoint {
        collection: RepositorySpec::COLLECTION,
        act: "read",
        address: REPOSITORY_AT,
        answers_as: "repository",
        asks: Asks::one(Permission::RepositoryRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[],
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "repositories.json",
            definition: "ReadAnswered",
        }),
        says: "Reads a repository that an organisation's policy names: its name and its number at the forge, what it requires and how it merges, and each value in force that it left out, with where that value comes from. A value that is the forge's to say is given none, since the program has not read it: what a repository then requires is not known, and is never nothing.",
        sent_by: None,
    },
];
