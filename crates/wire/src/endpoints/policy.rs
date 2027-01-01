// SPDX-License-Identifier: Apache-2.0
//! The endpoint of an organisation's policy, read whole: where a router mounts it, and its row of the table.

use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;

/// Where a router mounts the read of the whole policy in force of the organisation that `{org}` names, with no body. The server sets no bound to its answer: a person writes a policy, and it is as long as they wrote it. The program's client reads [`LONGEST_ANSWER`](super::LONGEST_ANSWER) bytes at the most, 10 MiB, so that `policy show` of a longer one is refused by the client.
pub const POLICY_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/policy",
};

/// The row of the read of the whole policy. It asks at the organisation the policy's own permission, and then those of its people, its repositories and its settings, so that whoever is answered may read what each file says under a permission of its own.
pub const WHOLE_POLICY: Endpoint = Endpoint {
    collection: "policy",
    act: "read",
    address: POLICY_AT,
    answers_as: "policy",
    asks: Asks::Permissions {
        first: Permission::PolicyRead,
        also: &[
            Permission::MemberRead,
            Permission::RepositoryRead,
            Permission::SettingsRead,
        ],
    },
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "policy.json",
        definition: "Answered",
    }),
    says: "Reads the policy in force whole: its number, and the text of each of its files as it was written, comments among it. A file that was never given is absent. It asks each of its permissions at the organisation, and is refused by the first that its caller lacks, so that it answers every file or none.",
    sent_by: None,
};

/// The rows of the policy's endpoints: the read of it whole.
pub(super) const ROWS: &[Endpoint] = &[WHOLE_POLICY];
