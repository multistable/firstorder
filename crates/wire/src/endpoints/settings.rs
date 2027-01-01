// SPDX-License-Identifier: Apache-2.0
//! The endpoint of an organisation's settings: its path, where a router mounts it, and its row of the table.

use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Shape, Takes,
};
use crate::access::Permission;
use crate::object::SettingsSpec;

/// The path of the endpoint that reads the settings of the organisation that `{org}` names: `GET`, with no body. An organisation has one object of them, so the path names no other id.
pub const SETTINGS: &str = "/v1/orgs/{org}/settings";

/// Where a router mounts [`SETTINGS`].
pub const SETTINGS_AT: Address = Address {
    method: Method::Get,
    path: SETTINGS,
};

/// The rows of the settings' endpoints: the read of them.
pub(super) const ROWS: &[Endpoint] = &[Endpoint {
    collection: SettingsSpec::COLLECTION,
    act: "read",
    address: SETTINGS_AT,
    answers_as: "settings",
    asks: Asks::one(Permission::SettingsRead),
    opened_by: PEOPLE_AND_AUTOMATIONS,
    query: &[],
    takes: Takes::Nothing,
    answers: Answers::Envelope(Shape {
        contract: "settings.json",
        definition: "Answered",
    }),
    says: "Reads an organisation's settings: what the organisation wrote of them, and each value in force that it left out, with where that value comes from. The generation stays 1 while no write of the settings is taken, so the etag alone tells two states of them apart.",
    sent_by: None,
}];
