// SPDX-License-Identifier: Apache-2.0
//! The endpoint of an organisation's policy, read whole: where a router mounts it, the permissions that it asks, and its row of the table.

use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;

/// Where a router mounts the read of the whole policy in force of the organisation that `{org}` names, with no body. The server sets no bound to its answer: a person writes a policy, and it is as long as they wrote it. The program's client reads [`LONGEST_ANSWER`](super::LONGEST_ANSWER) bytes at the most, 10 MiB, so that `policy show` of a longer one is refused by the client.
pub const POLICY_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/policy",
};

/// The permissions that the read of the whole policy asks at the organisation, whatever its caller sends, in the order in which they are asked: the policy's own, and those of its people, its repositories and its settings, so that whoever is answered may read what each file says under a permission of its own. One that is missing refuses the whole, so that no answer is a policy with a file left out.
pub const POLICY_ASKS: [Permission; 4] = [
    Permission::PolicyRead,
    Permission::MemberRead,
    Permission::RepositoryRead,
    Permission::SettingsRead,
];

/// The rows of the policy's endpoints: the read of it whole. The row holds the first of [`POLICY_ASKS`], and its sentence names them all.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: "policy",
    act: "read",
    address: POLICY_AT,
    asks: Asks::Permission(POLICY_ASKS[0]),
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "policy.json",
        definition: "Answered",
    }),
    says: "Reads the policy in force whole: its number, and the text of each of its files as it was written, comments among it. A file that was never given is absent. After `policy.read` it asks `member.read`, `repository.read` and `settings.read` at the organisation, in this order, and it is refused by the first of the four that its caller lacks, so that it answers every file or none.",
}];
