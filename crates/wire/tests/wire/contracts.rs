// SPDX-License-Identifier: Apache-2.0
//! The committed contracts as the tests read them: a file's schema, one definition of it, and whether a schema admits a value.

use serde_json::{Map, Value, json};

/// The schema of `describe`, as the repository holds it.
pub(crate) const DESCRIBE: &str = include_str!("../../../../contracts/describe.json");

/// The schema of what the bare program and a group (of commands) alone answer, as the repository holds it.
pub(crate) const LISTING: &str = include_str!("../../../../contracts/listing.json");

/// The schema of `skill show`, as the repository holds it.
pub(crate) const SKILL_SHOW: &str = include_str!("../../../../contracts/skill-show.json");

/// The schema of `skill install`, as the repository holds it.
pub(crate) const SKILL_INSTALL: &str = include_str!("../../../../contracts/skill-install.json");

/// The schema of `dev cases`, as the repository holds it.
pub(crate) const DEV_CASES: &str = include_str!("../../../../contracts/dev-cases.json");

/// The schema of `dev read`, as the repository holds it.
pub(crate) const DEV_READ: &str = include_str!("../../../../contracts/dev-read.json");

/// The schema of `dev guards`, as the repository holds it.
pub(crate) const DEV_GUARDS: &str = include_str!("../../../../contracts/dev-guards.json");

/// The schema of `dev replay`, as the repository holds it.
pub(crate) const DEV_REPLAY: &str = include_str!("../../../../contracts/dev-replay.json");

/// The schema of `migrate`, as the repository holds it.
pub(crate) const MIGRATE: &str = include_str!("../../../../contracts/migrate.json");

/// The schema of `org create`, as the repository holds it.
pub(crate) const ORG_CREATE: &str = include_str!("../../../../contracts/org-create.json");

/// The schema of `org invite`, as the repository holds it.
pub(crate) const ORG_INVITE: &str = include_str!("../../../../contracts/org-invite.json");

/// The schema of `org list`, as the repository holds it.
pub(crate) const ORG_LIST: &str = include_str!("../../../../contracts/org-list.json");

/// The schema of `automation create`, as the repository holds it.
pub(crate) const AUTOMATION_CREATE: &str =
    include_str!("../../../../contracts/automation-create.json");

/// The schema of the log's entries, as the repository holds it.
pub(crate) const EVENTS: &str = include_str!("../../../../contracts/events.json");

/// The definitions of the commands' arguments, as the repository holds them.
pub(crate) const COMMANDS: &str = include_str!("../../../../contracts/commands.json");

/// The schema of `policy check`, as the repository holds it.
pub(crate) const POLICY_CHECK: &str = include_str!("../../../../contracts/policy-check.json");

/// The schema of a receipt, as the repository holds it.
pub(crate) const RECEIPT: &str = include_str!("../../../../contracts/receipt.json");

/// The schema of `serve`, as the repository holds it.
pub(crate) const SERVE: &str = include_str!("../../../../contracts/serve.json");

/// The schema of a line that `serve`, `up`, `smoke` or `pool run` says before its answer, as the repository holds it.
pub(crate) const SERVE_SAYINGS: &str = include_str!("../../../../contracts/serve-sayings.json");

/// The schema of `up`, as the repository holds it.
pub(crate) const UP: &str = include_str!("../../../../contracts/up.json");

/// The schema of `smoke`, as the repository holds it.
pub(crate) const SMOKE: &str = include_str!("../../../../contracts/smoke.json");

/// The schema of `pool run`, as the repository holds it.
pub(crate) const POOL_RUN: &str = include_str!("../../../../contracts/pool-run.json");

/// The schema of `doctor`, as the repository holds it.
pub(crate) const DOCTOR: &str = include_str!("../../../../contracts/doctor.json");

/// The schema of what `/readyz` answers of the program, as the repository holds it.
pub(crate) const READY: &str = include_str!("../../../../contracts/ready.json");

/// The schema of what `GET /v1/orgs/{org}/cards/{card}` answers, as the repository holds it.
pub(crate) const CARD_VIEW: &str = include_str!("../../../../contracts/card-view.json");

/// The schema of what `GET /v1/orgs/{org}/cards/{card}/why` answers, as the repository holds it.
pub(crate) const CARD_WHY: &str = include_str!("../../../../contracts/card-why.json");

/// The schema of what `GET /v1/orgs/{org}/cards` answers, as the repository holds it.
pub(crate) const CARDS_PAGE: &str = include_str!("../../../../contracts/cards-page.json");

/// The schema of what `GET /v1/orgs/{org}/asks` answers, as the repository holds it.
pub(crate) const ASKS_PAGE: &str = include_str!("../../../../contracts/asks-page.json");

/// The schema of what `ask show` answers, as the repository holds it.
pub(crate) const ASK_VIEW: &str = include_str!("../../../../contracts/ask-view.json");

/// The schema of what an endpoint that sends a command answers, as the repository holds it.
pub(crate) const COMMITTED: &str = include_str!("../../../../contracts/committed.json");

/// The schema of what a request for the feed is answered, as the repository holds it.
pub(crate) const FEED: &str = include_str!("../../../../contracts/feed.json");

/// The schema of `feed`, a page of the feed as one object, as the repository holds it.
pub(crate) const FEED_PAGE: &str = include_str!("../../../../contracts/feed-page.json");

/// The schema of an organisation's id, as the repository holds it.
pub(crate) const ORGANISATION_ID: &str = include_str!("../../../../contracts/organisation-id.json");

/// The schema of what `GET /v1/caller` answers, as the repository holds it.
pub(crate) const CALLER: &str = include_str!("../../../../contracts/caller.json");

/// The schema of a permission, with what each known one is, as the repository holds it.
pub(crate) const PERMISSIONS: &str = include_str!("../../../../contracts/permissions.json");

/// The schema of `permission list`, as the repository holds it.
pub(crate) const PERMISSION_LIST: &str = include_str!("../../../../contracts/permission-list.json");

/// The schema of what `GET /v1/orgs/{org}/policy` answers, the whole policy, as the repository holds it.
pub(crate) const POLICY: &str = include_str!("../../../../contracts/policy.json");

/// The schema of what `GET /v1/orgs/{org}/state` answers, how the organisation stands, as the repository holds it.
pub(crate) const ORGANISATION_STATE: &str =
    include_str!("../../../../contracts/organisation-state.json");

/// The definitions of what the reads of the boards answer, as the repository holds them.
pub(crate) const BOARDS: &str = include_str!("../../../../contracts/boards.json");

/// The schema of what `GET /v1/orgs/{org}/settings` answers, as the repository holds it.
pub(crate) const SETTINGS: &str = include_str!("../../../../contracts/settings.json");

/// The definitions of what the reads of the tags answer, as the repository holds them.
pub(crate) const TAGS: &str = include_str!("../../../../contracts/tags.json");

/// The definitions of what the reads of the repositories answer, as the repository holds them.
pub(crate) const REPOSITORIES: &str = include_str!("../../../../contracts/repositories.json");

/// The definitions of a pool as an object, as the repository holds them.
pub(crate) const POOLS: &str = include_str!("../../../../contracts/pools.json");

/// The schema of a plan, as the repository holds it.
pub(crate) const PLAN: &str = include_str!("../../../../contracts/plan.json");

/// The schema of a work order, as the repository holds it.
pub(crate) const WORK_ORDER: &str = include_str!("../../../../contracts/work-order.json");

/// The definitions of a pool's calls, as the repository holds them.
pub(crate) const POOL_RUNNER: &str = include_str!("../../../../contracts/pool-runner.json");

/// The definitions of what a turn host is answered, as the repository holds them.
pub(crate) const TURN_HOST: &str = include_str!("../../../../contracts/turn-host.json");

/// The definitions of what the two endpoints of the tokens answer, as the repository holds them.
pub(crate) const TOKENS: &str = include_str!("../../../../contracts/tokens.json");

/// The definitions of the bodies of an attempt's arrivals, as the repository holds them.
pub(crate) const ATTEMPT_ARRIVALS: &str =
    include_str!("../../../../contracts/attempt-arrivals.json");

/// The schema of the values of a pool's sessions, as the repository holds it.
pub(crate) const POOL_SESSIONS: &str = include_str!("../../../../contracts/pool-sessions.json");

/// The body of an arrival that keeps a delivery (of the forge), as the repository holds its schema.
pub(crate) const DELIVERY_ARRIVAL: &str =
    include_str!("../../../../contracts/delivery-arrival.json");

/// The body of an arrival that tells of a consent, as the repository holds its schema.
pub(crate) const CONSENT_ARRIVAL: &str = include_str!("../../../../contracts/consent-arrival.json");

/// The definitions of what the forge is answered where it sends a delivery, as the repository holds them.
pub(crate) const DELIVERIES: &str = include_str!("../../../../contracts/deliveries.json");

/// The contract of the API, a document of `OpenAPI` and no schema, as the repository holds it.
pub(crate) const API: &str = include_str!("../../../../contracts/api.json");

/// The contract of a refusal, which every other contract that holds one refers to, as the repository holds it.
pub(crate) const REFUSAL: &str = include_str!("../../../../contracts/refusal.json");

/// Returns the schema that the committed `text` holds.
pub(crate) fn schema(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// Returns the schema of the definition `name` of `root`, with every definition that it may refer to.
pub(crate) fn definition(root: &Value, name: &str) -> Value {
    json!({
        "$schema": root["$schema"],
        "$defs": root["$defs"],
        "$ref": format!("#/$defs/{name}"),
    })
}

/// Returns whether `schema` admits `value`, each format checked as well.
pub(crate) fn admits(schema: &Value, value: &Value) -> bool {
    validator(schema).is_valid(value)
}

/// Returns the validator of `schema`, each format checked, which reads [`REFUSAL`], [`FEED`] and [`CARD_VIEW`] where `schema` refers to them.
pub(crate) fn validator(schema: &Value) -> jsonschema::Validator {
    let shared = |text| jsonschema::Resource::from_contents(self::schema(text));
    let registry = jsonschema::Registry::new()
        .add("json-schema:///refusal.json", shared(REFUSAL))
        .unwrap()
        .add("json-schema:///feed.json", shared(FEED))
        .unwrap()
        .add("json-schema:///card-view.json", shared(CARD_VIEW))
        .unwrap()
        .prepare()
        .unwrap();
    jsonschema::options()
        .should_validate_formats(true)
        .with_registry(&registry)
        .build(schema)
        .unwrap()
}

/// Returns the object `value` with only the fields that the object schema `of` requires.
pub(crate) fn bare(value: &Value, of: &Value) -> Value {
    let required: Vec<&str> = of["required"].as_array().map_or_else(Vec::new, |names| {
        names.iter().filter_map(Value::as_str).collect()
    });
    let kept: Map<String, Value> = value
        .as_object()
        .unwrap()
        .iter()
        .filter(|(name, _)| required.contains(&name.as_str()))
        .map(|(name, field)| (name.clone(), field.clone()))
        .collect();
    Value::Object(kept)
}

/// Returns the fields of the object schema `of` whose values are of a set that may grow, as `root` defines it, each with whether it holds a list of them.
pub(crate) fn open_fields(root: &Value, of: &Value) -> Vec<(String, bool)> {
    let grows = |schema: &Value| {
        schema["$ref"]
            .as_str()
            .and_then(|reference| root.pointer(reference.trim_start_matches('#')))
            .is_some_and(|defined| defined.get("x-known-values").is_some())
    };
    of["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(name, field)| {
            if grows(field) {
                Some((name.clone(), false))
            } else if grows(&field["items"]) {
                Some((name.clone(), true))
            } else {
                None
            }
        })
        .collect()
}
