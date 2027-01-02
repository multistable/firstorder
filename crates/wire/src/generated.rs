// SPDX-License-Identifier: Apache-2.0
//! The committed files that are written from the types of this crate, and from its table of the endpoints.
//!
//! Other languages read these files and never the Rust source, so a committed file that differs from its source would tell them something false. Writing and checking share one answer, [`Generated::stale`]: the example `schemas` writes the files, and the tests ask whether one is stale.

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde_json::{Map, Value, json};

use crate::access::{
    AutomationMade, CallerView, ConsentArrival, Migrated, OrgCreated, OrgInvited, OrganisationId,
    Organisations, Permission, PublishedPermission, TokenView,
};
use crate::board::plan::Plan;
use crate::board::{
    AskView, AsksPage, CardView, CardsPage, Command, Committed, Receipt, ReplayFound, Replayed,
};
use crate::flow::{CardWhy, OrganisationState};
use crate::landing::{DeliveryAnswer, DeliveryArrival, ForgeAnswers, Guards};
use crate::log::{Entry, FeedAnswer, FeedPage};
use crate::open::{FIELD_KEPT, KNOWN, by_case, open_inside, open_tagged, open_within};
use crate::policy::{Checked, PolicyWhole};
use crate::{
    CaseAnswers, Description, Doctor, Envelope, Listing, Page, PoolRan, Problems, Readiness,
    Refused, Saying, Served, SkillInstalled, SkillShown, Smoke, Unfinished, Up,
};

mod api;
mod bounds;
mod nulls;
mod objects;
mod pool;
mod shared;

use bounds::{bounded, own_bounded};
use nulls::absent;
use shared::{REFUSAL, referred, refusal, shared};

/// A file that is written from a type, or from the table of the endpoints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    /// Where the file stands, from the repository's root.
    pub path: &'static str,
    /// What it holds, as its source stands now.
    pub text: String,
}

impl Generated {
    /// Returns the file at `path` that holds `schema`.
    fn of(path: &'static str, schema: Map<String, Value>) -> Self {
        Self {
            path,
            text: written(schema),
        }
    }

    /// Returns whether the `committed` text, or none where the file does not exist, is not what its source says now.
    #[must_use]
    pub fn stale(&self, committed: Option<&str>) -> bool {
        committed != Some(self.text.as_str())
    }
}

/// Returns every file that is written from the types of this crate, and from its table of the endpoints.
#[must_use]
pub fn generated() -> Vec<Generated> {
    let mut files = vec![
        // `describe.json` and `dev-cases.json` are written with no call of `bounded`: their one whole number, a scalar's, is published with no bounds, and a bound added now would narrow it.
        Generated {
            path: "contracts/describe.json",
            text: written(said(schema::<Envelope<Description>>(), KEPT)),
        },
        Generated::of("contracts/listing.json", answered::<Listing>()),
        Generated::of("contracts/skill-show.json", answered::<SkillShown>()),
        Generated::of("contracts/skill-install.json", answered::<SkillInstalled>()),
        Generated {
            path: "contracts/dev-cases.json",
            text: written(said(schema::<Envelope<CaseAnswers>>(), KEPT)),
        },
        Generated::of("contracts/dev-read.json", found()),
        Generated::of("contracts/dev-guards.json", guarded()),
        Generated::of("contracts/events.json", entries()),
        Generated::of("contracts/commands.json", commands()),
        Generated::of("contracts/policy-check.json", checked()),
        Generated::of("contracts/receipt.json", receipt()),
        Generated::of("contracts/serve.json", served()),
        Generated::of("contracts/serve-sayings.json", sayings()),
        Generated::of("contracts/up.json", answered::<Up>()),
        Generated::of("contracts/smoke.json", smoked()),
        Generated::of("contracts/pool-run.json", answered::<PoolRan>()),
        Generated::of("contracts/doctor.json", looked()),
        Generated::of("contracts/ready.json", schema::<Readiness>()),
        Generated::of("contracts/card-view.json", answered::<CardView>()),
        Generated::of("contracts/card-why.json", answered::<CardWhy>()),
        Generated::of("contracts/cards-page.json", answered::<CardsPage>()),
        Generated::of("contracts/asks-page.json", answered::<AsksPage>()),
        Generated::of("contracts/ask-view.json", answered::<AskView>()),
        Generated::of("contracts/committed.json", answered::<Committed>()),
        Generated::of("contracts/feed.json", feed()),
        Generated::of("contracts/feed-page.json", feed_page()),
        Generated::of("contracts/dev-replay.json", replayed()),
        Generated::of("contracts/migrate.json", answered::<Migrated>()),
        Generated::of("contracts/org-create.json", answered::<OrgCreated>()),
        Generated::of("contracts/org-invite.json", answered::<OrgInvited>()),
        Generated::of("contracts/org-list.json", answered::<Organisations>()),
        Generated::of(
            "contracts/automation-create.json",
            answered::<AutomationMade>(),
        ),
        Generated::of("contracts/organisation-id.json", schema::<OrganisationId>()),
        Generated::of("contracts/caller.json", answered::<CallerView>()),
        Generated::of("contracts/permissions.json", permissions()),
        Generated::of(
            "contracts/permission-list.json",
            answered::<Page<PublishedPermission>>(),
        ),
        Generated::of("contracts/policy.json", answered::<PolicyWhole>()),
        Generated::of(
            "contracts/organisation-state.json",
            answered::<OrganisationState>(),
        ),
    ];
    files.extend(objects::objects());
    files.push(Generated::of("contracts/plan.json", plan()));
    files.extend(pool::files());
    files.push(Generated::of("contracts/tokens.json", tokens()));
    files.extend([
        Generated::of(
            "contracts/delivery-arrival.json",
            schema::<DeliveryArrival>(),
        ),
        Generated::of("contracts/consent-arrival.json", schema::<ConsentArrival>()),
        Generated::of("contracts/deliveries.json", deliveries()),
        Generated {
            path: "contracts/api.json",
            text: format!("{:#}\n", api::api()),
        },
        Generated {
            path: REFUSAL,
            text: format!("{:#}\n", Value::Object(refusal())),
        },
    ]);
    files
}

/// What a contract says is done with what it does not know, each a sentence.
#[derive(Clone, Copy)]
struct Unknown {
    /// Of a value of a set that may grow.
    value: &'static str,
    /// Of a field of an object that is a case of a sum that may grow.
    field: &'static str,
}

/// What a reader of what the program writes does with what it does not know.
const KEPT: Unknown = Unknown {
    value: "A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it.",
    field: FIELD_KEPT,
};

/// What the program does with a command that holds what it does not know: one sentence, whether that is a value or a field.
const REFUSED: Unknown = Unknown {
    value: REFUSED_UNKNOWN,
    field: REFUSED_UNKNOWN,
};

/// The sentence of [`REFUSED`].
const REFUSED_UNKNOWN: &str =
    "A command that holds a value that the program does not know is refused as invalid.";

/// Returns the schema of an entry of the log, whose event is published as a sum that may grow: its `kind` any text, and its `payload` the definition named for its kind.
fn entries() -> Map<String, Value> {
    let mut root = schema::<Entry>();
    open_tagged(&mut root, "kind", "payload");
    open_within(&mut root, "Target", "form", "locator");
    open_inside(&mut root, "Holder", "who");
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the definitions of the commands' arguments, each named for its command. No union of them is published, since a request's body holds the arguments alone, and its endpoint says which command they are of. What an entry of a proof says is the one sum of theirs written as one field named for its case, and one that the program does not know is refused as any other value is.
fn commands() -> Map<String, Value> {
    let mut root = schema::<Command>();
    by_case(&mut root, "command", "args");
    open_within(&mut root, "Target", "form", "locator");
    root.values_mut().for_each(bounded);
    said(root, REFUSED)
}

/// Returns the schema of a plan as it is read, since a command hands it in: a field that reads with its default is not required; every whole number bounded, and a value of a set that the program does not know refused, as a command's is.
fn plan() -> Map<String, Value> {
    let mut root = schema_as_read::<Plan>();
    root.values_mut().for_each(bounded);
    said(root, REFUSED)
}

/// Returns the schema of a receipt, as the store keeps it under a command's key: a sum published closed, a committed command's lines or its refusal.
fn receipt() -> Map<String, Value> {
    let mut root = schema::<Receipt>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the schema of what an endpoint answers, or a listing of the commands, a result of `R` or a refusal, in the envelope that every command answers: a link's target and a holder published open, as the log's are, and every definition bounded but the envelope's scalar, as [`own_bounded`] says.
fn answered<R: JsonSchema>() -> Map<String, Value> {
    let mut root = schema::<Envelope<R>>();
    open_within(&mut root, "Target", "form", "locator");
    open_inside(&mut root, "Holder", "who");
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of what a request for the feed is answered: one line of a page, or a refusal alone; every definition bounded but the envelope's scalar, as [`own_bounded`] says.
fn feed() -> Map<String, Value> {
    let mut root = schema::<FeedAnswer>();
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of what `feed` answers, a page of the feed as one object, its item and its end written as references to `feed.json`, which states them.
fn feed_page() -> Map<String, Value> {
    let mut root = answered::<FeedPage>();
    referred(&mut root, &feed(), "feed.json", &["FeedItem", "FeedEnd"]);
    root
}

/// Returns the schema of a permission, a set that may grow, and under `x-permissions`, for each known permission, whether it is `personal`, of the `configuration`, and given `by_relation`.
fn permissions() -> Map<String, Value> {
    let mut root = schema::<Permission>();
    let published: Map<String, Value> = Permission::ALL
        .iter()
        .filter_map(|permission| {
            let name = serde_json::to_value(permission).ok()?.as_str()?.to_owned();
            let facts = json!({
                "personal": permission.personal(),
                "configuration": permission.configuration(),
                "by_relation": permission.by_relation(),
            });
            Some((name, facts))
        })
        .collect();
    root.insert("x-permissions".to_owned(), published.into());
    root
}

/// Returns the schema of what `serve` answers, every definition bounded but the envelope's scalar, as [`own_bounded`] says.
fn served() -> Map<String, Value> {
    let mut root = schema::<Envelope<Served>>();
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of what `smoke` answers, with the `details` of its refusal `smoke_failed` stated as `Unfinished`, and every definition bounded but the envelope's scalar, as [`own_bounded`] says.
fn smoked() -> Map<String, Value> {
    let mut root = schema::<Envelope<Smoke>>();
    let failed = coded("smoke_failed");
    detailed(&mut root, &failed, "Unfinished", schema::<Unfinished>());
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of what `doctor` answers, with the `details` of its refusal `not_well`, and of the one, whatever its code, that says that a whole check read nothing, stated as `Doctor`, as its result is, and every definition bounded but the envelope's scalar, as [`own_bounded`] says. Any other refusal of the command's names no check, and its `details` are not stated.
fn looked() -> Map<String, Value> {
    let mut root = schema::<Envelope<Doctor>>();
    let unread =
        json!({"properties": {"details": {"required": ["checks"]}}, "required": ["details"]});
    let found = json!({"anyOf": [coded("not_well"), unread]});
    detailed(&mut root, &found, "Doctor", schema::<Doctor>());
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of a line that `serve`, `up`, `smoke` or `pool run` says before its answer, a sum that may grow published open at the root: its `said` any text, and each case's other fields the definition named for the case, every whole number bounded.
fn sayings() -> Map<String, Value> {
    let mut root = schema::<Saying>();
    let cases = root.shift_remove("oneOf").unwrap_or_default();
    if let Value::Object(definitions) = root
        .entry("$defs")
        .or_insert_with(|| Value::Object(Map::new()))
    {
        definitions.insert("Saying".to_owned(), json!({ "oneOf": cases }));
    }
    open_inside(&mut root, "Saying", "said");
    root.insert("$ref".to_owned(), "#/$defs/Saying".into());
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Returns the schema of what `dev read` answers, whose failure (of the forge) is published as a sum that may grow: its `why` any text, and each case's other fields the definition named for the case; every definition is bounded but the envelope's scalar, as [`own_bounded`] says.
fn found() -> Map<String, Value> {
    let mut root = schema::<Envelope<ForgeAnswers>>();
    open_inside(&mut root, "ForgeFailure", "why");
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of what `dev guards` answers, with the `details` of its refusal that says that no repository was read, whatever its code, stated as `Guards`, as its result is, and every definition bounded but the envelope's scalar, as [`own_bounded`] says. Any other refusal of the command's names no repository, and its `details` are not stated.
fn guarded() -> Map<String, Value> {
    let mut root = schema::<Envelope<Guards>>();
    let unread =
        json!({"properties": {"details": {"required": ["repositories"]}}, "required": ["details"]});
    detailed(&mut root, &unread, "Guards", schema::<Guards>());
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the definitions of what the forge is answered where it sends a delivery: what became of one that the program took, in the envelope that its endpoint writes, and a refusal of one. No shape of a delivery is published beside them, since the forge states its own.
fn deliveries() -> Map<String, Value> {
    let root = pool::defined(
        "Deliveries",
        "What the endpoint that the forge sends its deliveries to answers, each a definition: `ReceiveAnswered`, the whole answer of a delivery that the program took, which says what became of it, beside `Refused`, that of one that it refused.",
        [
            pool::answered::<DeliveryAnswer>("ReceiveAnswered"),
            schema::<Refused>(),
        ],
    );
    said(root, KEPT)
}

/// Returns the definitions of what the two endpoints of the tokens answer, each in the envelope that its endpoint writes, and a refusal of either.
fn tokens() -> Map<String, Value> {
    let root = pool::defined(
        "Tokens",
        "What the endpoints of an organisation's tokens answer, each a definition: `ListAnswered`, the whole answer of a page of them, and `EndAnswered`, that of the end of one, beside `Refused`, that of a request that was refused. Neither holds a token's text.",
        [
            pool::answered::<Page<TokenView>>("ListAnswered"),
            pool::answered::<TokenView>("EndAnswered"),
            schema::<Refused>(),
        ],
    );
    said(root, KEPT)
}

/// Returns the schema of what `policy check` answers, with the `details` of its refusal `bad_policy` stated as `Problems`, and every definition bounded but the envelope's scalar, as [`own_bounded`] says.
fn checked() -> Map<String, Value> {
    let mut root = schema::<Envelope<Checked>>();
    let bad = coded("bad_policy");
    detailed(&mut root, &bad, "Problems", schema::<Problems>());
    let own = root
        .get("$defs")
        .and_then(|definitions| definitions.get("Problem"))
        .cloned();
    open_inside(&mut root, "Problem", "location");
    if let (Some(own), Some(Value::Object(problem))) = (
        own,
        root.get_mut("$defs")
            .and_then(|definitions| definitions.get_mut("Problem")),
    ) {
        beside(problem, &own, "location");
    }
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema of what `dev replay` answers, with the `details` of its refusal `drifted`, and of the `bug` that names the lines that do not read, stated as `ReplayFound`, which a `drifted` owes its cards or its logs, and every definition bounded but the envelope's scalar, as [`own_bounded`] says. Another `bug` of the command's names no line, and its `details` are not stated.
fn replayed() -> Map<String, Value> {
    let mut root = schema::<Envelope<Replayed>>();
    let unread =
        json!({"properties": {"details": {"required": ["unread"]}}, "required": ["details"]});
    let found = json!({"anyOf": [coded("drifted"), unread]});
    detailed(&mut root, &found, "ReplayFound", schema::<ReplayFound>());
    if let Some(Value::Object(then)) = root
        .get_mut("$defs")
        .and_then(|definitions| definitions.pointer_mut("/Refusal/then"))
    {
        let either = json!([{"required": ["drifted"]}, {"required": ["broken"]}]);
        let named = json!({"properties": {"details": {"anyOf": either}}});
        then.insert("if".to_owned(), coded("drifted"));
        then.insert("then".to_owned(), named);
    }
    own_bounded(&mut root);
    said(root, KEPT)
}

/// Returns the schema that a refusal of `code` meets, and none of another code.
fn coded(code: &str) -> Value {
    json!({"properties": {"code": {"const": code}}, "required": ["code"]})
}

/// States in `root`, the schema of an envelope, the `details` of each refusal that meets the schema `which` as `details`, a definition of its own named `name`, and gives `root` the definitions that `details` refers to.
fn detailed(
    root: &mut Map<String, Value>,
    which: &Value,
    name: &str,
    mut details: Map<String, Value>,
) {
    let below = details.shift_remove("$defs");
    details.shift_remove("$schema");
    details.shift_remove("title");
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        if let Some(Value::Object(below)) = below {
            definitions.extend(below);
        }
        definitions.insert(name.to_owned(), Value::Object(details));
        if let Some(Value::Object(refusal)) = definitions.get_mut("Refusal") {
            refusal.insert("if".to_owned(), which.clone());
            refusal.insert(
                "then".to_owned(),
                json!({"properties": {"details": {"$ref": format!("#/$defs/{name}")}}, "required": ["details"]}),
            );
        }
    }
}

/// Gives `sum`, a sum opened by [`open_inside`] under the tag `tag`, the fields that every case shares, as `own`, its schema before, held them: each in its place, the tag after the first, and each required as before.
fn beside(sum: &mut Map<String, Value>, own: &Value, tag: &str) {
    let mut fields = Map::new();
    let tagged = sum
        .get("properties")
        .and_then(|properties| properties.get(tag))
        .cloned()
        .unwrap_or_default();
    for (index, (name, field)) in own["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .enumerate()
    {
        fields.insert(name.clone(), field.clone());
        if index == 0 {
            fields.insert(tag.to_owned(), tagged.clone());
        }
    }
    let mut required: Vec<Value> = own["required"].as_array().cloned().unwrap_or_default();
    required.insert(required.len().min(1), Value::from(tag));
    sum.insert("properties".to_owned(), Value::Object(fields));
    sum.insert("required".to_owned(), Value::Array(required));
}

/// Gives each set that may grow in `root`, at any depth, the sentence of `unknown` that says what is done with a value that it does not know, where its own description says nothing of one before its known values, whose sentences may say it of something else. The sentence goes before the known values. And wherever a description in `root` says [`FIELD_KEPT`], which opens a sum for a reader, it says the sentence of `unknown` of a field in its place.
fn said(mut root: Map<String, Value>, unknown: Unknown) -> Map<String, Value> {
    fn tell(value: &mut Value, unknown: Unknown) {
        match value {
            Value::Object(object) => {
                if let Some(Value::String(says)) = object.get_mut("description")
                    && says.contains(FIELD_KEPT)
                {
                    *says = says.replace(FIELD_KEPT, unknown.field);
                }
                if object.contains_key("x-known-values") {
                    let own = object.get("description").and_then(Value::as_str);
                    let before =
                        own.map(|own| own.split_once(KNOWN).map_or(own, |(before, _)| before));
                    if !before.is_some_and(|before| before.contains("does not know")) {
                        let sentence = own.map_or_else(
                            || unknown.value.to_owned(),
                            |own| match own.split_once(KNOWN) {
                                Some((before, known)) => {
                                    format!("{before}{} {KNOWN}{known}", unknown.value)
                                }
                                None => format!("{own} {}", unknown.value),
                            },
                        );
                        object.insert("description".to_owned(), sentence.into());
                    }
                }
                object.values_mut().for_each(|inner| tell(inner, unknown));
            }
            Value::Array(values) => values.iter_mut().for_each(|inner| tell(inner, unknown)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    root.values_mut().for_each(|value| tell(value, unknown));
    root
}

/// Returns the JSON Schema of `T` as it is written, of the 2020-12 draft.
fn schema<T: JsonSchema>() -> Map<String, Value> {
    schema_by::<T>(SchemaSettings::draft2020_12().for_serialize())
}

/// Returns the JSON Schema of `T` as it is read, of the 2020-12 draft: a field that reads with its default is not required.
fn schema_as_read<T: JsonSchema>() -> Map<String, Value> {
    schema_by::<T>(SchemaSettings::draft2020_12().for_deserialize())
}

/// Returns the JSON Schema of `T` that `settings` make, with no null where a field may be absent.
fn schema_by<T: JsonSchema>(settings: SchemaSettings) -> Map<String, Value> {
    let mut root = settings
        .into_generator()
        .into_root_schema_for::<T>()
        .to_value();
    absent(&mut root);
    match root {
        Value::Object(root) => root,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// Returns the text of a file that holds `schema`, its refusal written as a reference to [`REFUSAL`], as [`shared`] says.
fn written(mut schema: Map<String, Value>) -> String {
    shared(&mut schema);
    format!("{:#}\n", Value::Object(schema))
}
