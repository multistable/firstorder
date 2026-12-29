// SPDX-License-Identifier: Apache-2.0
//! The policy's files, as a person writes them in TOML.

#[cfg(test)]
mod changed;
#[cfg(test)]
mod default;
#[cfg(test)]
mod limits;
#[cfg(test)]
mod settings;

use firstorder_wire::Sample;
use firstorder_wire::access::Kind;
use firstorder_wire::object::SettingsSpec;
use firstorder_wire::policy::{
    Acceptance, ActorName, Boards, Email, Limits, People, Repositories, Requirement, Setter, Tags,
};
use schemars::generate::SchemaSettings;
use serde::de::DeserializeOwned;
use serde_json::json;
use toml::{Table, Value};

/// The board file that the sample of [`Boards`] is.
pub(crate) const BOARDS: &str = r#"
[[board]]
id = "main"
prefix = "FO"
reopen_within_days = 14
columns = [
  { name = "Triage", role = "intake" },
  { name = "Backlog", role = "waiting_for_yes" },
  { name = "Todo", role = "waiting_to_start" },
  { name = "In Progress", role = "working" },
  { name = "Needs Input", role = "needs_person" },
  { name = "Awaiting Sign-off", role = "awaiting_signoff" },
  { name = "Releasing", role = "landing" },
  { name = "Done", role = "done" },
  { name = "Canceled", role = "dropped" },
]

[board.types]
bug = { gated = true }
feature = { gated = true }
question = { gated = false }
"#;

/// The people file that the sample of [`People`] is.
pub(crate) const PEOPLE: &str = r#"
[[person]]
email = "grace@example.com"
name = "Grace"
role = "owner"

[[person]]
email = "ada@example.com"
name = "Ada"
role = "engineer"
github = "ada-l"
slack = "U0ADA"
linear = "ada-in-linear"

[[person]]
email = "alan@example.com"
name = "Alan"
role = "reporter"
"#;

/// The tags file that the sample of [`Tags`] is.
pub(crate) const TAGS: &str = r#"
[tag."channel:night"]
means = "Created by last night's run, which went red."
group = "channel"
set_by = ["kind:investigate", "actor:night"]
route = { lead = "ada@example.com", cap_per_day = 5 }
type = { is = "bug", gated = false }
accept = { by = "creator", actors = ["night"] }
hold = { what = "writes" }
runner = { model = "a-model", fallback = "another-model", effort = "high", steps = 200, fake = true, runs_as = "tracker-writer" }
scope = { repos = ["website"], paths = ["docs/**"] }
require = [
  { check = "mockups", before = "brief" },
  { status = "design-review", repository = "multistable/site", before = "merge" },
]

[tag."channel:manual"]
means = "Created by a person by hand."
group = "channel"
accept = { by = "engineer" }

[tag.product]
means = "Created for the product, and accepted once it is handed over."
accept = { by = "nobody" }

[tag.good-first]
means = "A small change for a newcomer."

[tag.paused]
means = "Paused by a person."
hold = { what = "turns" }

[tag.quarantined]
means = "Put aside until an engineer has looked."
hold = { what = "turns" }
"#;

/// The repositories file that the second sample of [`Repositories`] is.
pub(crate) const REPOSITORIES: &str = r#"
[[repository]]
name = "multistable/firstorder"
required = ["ci-ok"]
merge = "queue"

[[repository]]
name = "multistable/site"
required = ["ci-ok", "preview"]
merge = "direct"

[[repository]]
name = "multistable/infrastructure"
required = ["plan"]
merge = "direct"
applied_by = "apply/"
"#;

/// The limits file that the second sample of [`Limits`] is.
const LIMITS: &str = r#"
[turn]
least_dollars = "1.50"
"#;

/// The settings file that the second sample of [`SettingsSpec`] is.
pub(crate) const SETTINGS: &str = r#"
working_days = ["monday", "tuesday"]
unseen_ask_after_hours = 4
"#;

/// The settings file that the third sample of [`SettingsSpec`] is, which gives every key and names every day.
pub(crate) const EVERY_SETTING: &str = r#"
name = "Acme"
working_days = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"]
zone = "Europe/London"
unseen_ask_after_hours = 6
"#;

/// Returns the refusal's message of reading `text` as a `T`, which must be refused.
fn refused<T: DeserializeOwned + std::fmt::Debug>(text: &str) -> String {
    toml::from_str::<T>(text).unwrap_err().message().to_owned()
}

/// The places of a policy file whose keys are names that a person chooses, which no type refuses: a board's types and the declared tags. `*` stands for any entry of a list.
const KEYED_BY_NAME: [&[&str]; 2] = [&["board", "*", "types"], &["tag"]];

/// Returns the path of each table at or below `value`, which is at `path`, an entry of a list by its index, but the tables whose keys are names.
fn tables(value: &Value, path: &[String]) -> Vec<Vec<String>> {
    let below = |key: String, inner: &Value| {
        let mut deeper = path.to_vec();
        deeper.push(key);
        tables(inner, &deeper)
    };
    match value {
        Value::Table(table) => {
            let named = KEYED_BY_NAME.iter().any(|keyed| {
                keyed.len() == path.len()
                    && keyed
                        .iter()
                        .zip(path)
                        .all(|(key, step)| *key == "*" || key == step)
            });
            let own = (!named).then(|| path.to_vec());
            own.into_iter()
                .chain(
                    table
                        .iter()
                        .flat_map(|(key, inner)| below(key.clone(), inner)),
                )
                .collect()
        }
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(index, inner)| below(index.to_string(), inner))
            .collect(),
        Value::String(_)
        | Value::Integer(_)
        | Value::Float(_)
        | Value::Boolean(_)
        | Value::Datetime(_) => Vec::new(),
    }
}

/// Returns `root` with the key `key` planted in its table at `path`.
fn planted(root: &Value, path: &[String], key: &str) -> Value {
    let mut planted = root.clone();
    let mut at = &mut planted;
    for step in path {
        at = match at {
            Value::Table(table) => table.get_mut(step).unwrap(),
            Value::Array(items) => items.get_mut(step.parse::<usize>().unwrap()).unwrap(),
            Value::String(_)
            | Value::Integer(_)
            | Value::Float(_)
            | Value::Boolean(_)
            | Value::Datetime(_) => panic!("{step} is in no table or list"),
        };
    }
    at.as_table_mut()
        .unwrap()
        .insert(key.to_owned(), Value::Boolean(true));
    planted
}

/// Plants, in turn, a key of its own that no type knows in each table of `text` but those keyed by name, asserts that each planting refuses the file as a `T` for its own key, and returns how many there were.
fn plant_in_each_table<T: DeserializeOwned + std::fmt::Debug>(text: &str) -> usize {
    let root = Value::Table(toml::from_str::<Table>(text).unwrap());
    let found = tables(&root, &[]);
    for (n, path) in found.iter().enumerate() {
        let key = format!("planted_{n}");
        let refusal = planted(&root, path, &key).try_into::<T>().unwrap_err();
        assert!(
            refusal.message().contains(&format!("`{key}`")),
            "{path:?}: {}",
            refusal.message()
        );
    }
    found.len()
}

/// Returns a tags file whose one tag is `means` and `line`.
fn one_tag(line: &str) -> String {
    format!("[tag.t]\nmeans = \"m\"\n{line}\n")
}

/// Each file of the policy reads as written, and a key left out means what its type says.
///
/// Scenario: a board file that leaves out whether its board is hidden, a people file of three people, a tags file in which one tag has every effect and the others leave them out, a repositories file of three repositories, the last of which names its apply, a limits file that says the least that a turn may start with, a settings file that gives the working days and the hours of an ask, and one that gives every setting, with the seven days, are each read; then an empty repositories file.
///
/// Expected behavior:
/// - each reads as its type's sample, the board shown, the tags that leave out `set_by`, `require` and `fake` with none, the least a dollar and a half, the first settings with no name and no zone, and the second with all four, each day as its name;
/// - the repositories in the file's order, the first merged through a queue and the last applied by the statuses that begin `apply/`; and the empty file as no repository.
#[test]
fn each_file_reads_as_written() {
    assert_eq!(
        toml::from_str::<Repositories>(REPOSITORIES).unwrap(),
        Repositories::samples()[1]
    );
    assert_eq!(
        toml::from_str::<Repositories>("").unwrap(),
        Repositories::samples()[0]
    );
    assert_eq!(
        toml::from_str::<Boards>(BOARDS).unwrap(),
        Boards::samples()[0]
    );
    assert_eq!(
        toml::from_str::<People>(PEOPLE).unwrap(),
        People::samples()[0]
    );
    assert_eq!(toml::from_str::<Tags>(TAGS).unwrap(), Tags::samples()[0]);
    assert_eq!(
        toml::from_str::<Limits>(LIMITS).unwrap(),
        Limits::samples()[1]
    );
    assert_eq!(
        toml::from_str::<SettingsSpec>(SETTINGS).unwrap(),
        SettingsSpec::samples()[1]
    );
    assert_eq!(
        toml::from_str::<SettingsSpec>(EVERY_SETTING).unwrap(),
        SettingsSpec::samples()[2]
    );
}

/// A board is open to its organisation unless its entry of the board file says otherwise.
///
/// Scenario: the sample's board file, which says nothing of it, is read; then the same file with `open = true` in its board's entry, and with `open = false`.
///
/// Expected behavior:
/// - the board is open, open and closed, in turn, and shown each time.
#[test]
fn a_board_is_open_unless_its_file_says_otherwise() {
    let says = ["", "open = true\n", "open = false\n"];

    let read = says.map(|line| {
        let file = BOARDS.replace("reopen_within_days", &format!("{line}reopen_within_days"));
        let board = toml::from_str::<Boards>(&file).unwrap().board.remove(0);
        (board.open, board.hidden)
    });

    assert_eq!(read, [(true, false), (true, false), (false, false)]);
}

/// A misspelt key refuses its whole file, so that a misspelt rule is never read as no rule.
///
/// Scenario: each file is read with one key misspelt: the board's reopen window, a person's email, the settings' working days, a tag's route's cap, a tag's requirement's stage, and a runner's steps.
///
/// Expected behavior:
/// - each file is refused, and the refusal names the misspelt key.
#[test]
fn a_misspelt_key_refuses_its_whole_file() {
    let misspelt = [
        (
            refused::<Boards>(&BOARDS.replace("reopen_within_days", "reopen_in_days")),
            "reopen_in_days",
        ),
        (
            refused::<People>(&PEOPLE.replace("email", "e_mail")),
            "e_mail",
        ),
        (
            refused::<SettingsSpec>(&SETTINGS.replace("working_days", "days")),
            "days",
        ),
        (refused::<Tags>(&TAGS.replace("cap_per_day", "cap")), "cap"),
        (refused::<Tags>(&TAGS.replace("steps", "turns")), "turns"),
    ];

    for (message, key) in misspelt {
        assert!(message.contains(&format!("`{key}`")), "{key}: {message}");
    }
    assert!(
        toml::from_str::<Tags>(&TAGS.replace("before = \"brief\"", "befor = \"brief\"")).is_err()
    );
}

/// A people file says its people, though it be that there are none: one that says nothing of them is refused, and never read as a policy with nobody.
///
/// Scenario: a people file that is empty is read, and then one whose `person` is an empty list.
///
/// Expected behavior:
/// - the first is refused, and the refusal names the key that is missing;
/// - the second reads as no person.
#[test]
fn a_people_file_that_says_no_person_is_refused() {
    let nobody = toml::from_str::<People>("person = []\n").unwrap();

    assert_eq!(refused::<People>(""), "missing field `person`");
    assert_eq!(nobody, People { person: Vec::new() });
}

/// An email address is published as a text that is not empty, described by its whole rule, and is written as its text, so that a reader of a contract knows what an address is.
///
/// Scenario: the definition that a contract holds of an email address is made as the address is written and as it is read; and `Ada@example.com` is read and written.
///
/// Expected behavior:
/// - each definition holds its type, its least length of 1 and the description that says the rule, and nothing else;
/// - the address is written as the plain text `Ada@example.com`.
#[test]
fn an_email_address_is_published_as_a_text_that_is_not_empty() {
    for settings in [
        SchemaSettings::draft2020_12().for_serialize(),
        SchemaSettings::draft2020_12().for_deserialize(),
    ] {
        let mut generator = settings.into_generator();
        generator.subschema_for::<Email>();
        assert_eq!(
            generator.take_definitions(true).get("Email"),
            Some(&json!({
                "type": "string",
                "minLength": 1,
                "description": "A person's email address: a name, one `@` and a place, with no white space and no control character. The case of its letters is kept as it is written. The place needs no dot, so that `ada@localhost` is one.",
            })),
            "{:?}",
            generator.contract()
        );
    }
    let address: Email = "Ada@example.com".parse().unwrap();
    assert_eq!(
        serde_json::to_value(address).unwrap(),
        json!("Ada@example.com")
    );
}

/// A key that no type knows refuses its whole file in every table of it, so that a rule written in the wrong place is never read as no rule.
///
/// Scenario: in each table of the six sample files but the two whose keys are names, a board's types and the declared tags, a key of its own is planted in turn, and the file is read.
///
/// Expected behavior:
/// - each planting is refused, and its refusal names the planted key;
/// - the board file holds 14 such tables, the people file 4, the tags file 19, the repositories file 4, the limits file 2 and the settings file 1.
#[test]
fn a_key_planted_in_any_table_refuses_its_file() {
    assert_eq!(
        [
            plant_in_each_table::<Boards>(BOARDS),
            plant_in_each_table::<People>(PEOPLE),
            plant_in_each_table::<Tags>(TAGS),
            plant_in_each_table::<Repositories>(REPOSITORIES),
            plant_in_each_table::<Limits>(LIMITS),
            plant_in_each_table::<SettingsSpec>(SETTINGS),
        ],
        [14, 4, 19, 4, 2, 1]
    );
}

/// Who may set a tag is a kind of session or an actor, each written with its own word before a colon.
///
/// Scenario: who may set a tag is read from each kind of session, from an actor's name with a colon in it, and from texts that are neither.
///
/// Expected behavior:
/// - `kind:build` and `kind:investigate` are the two kinds, and `actor:a:b` is the actor `a:b`;
/// - a kind that is not one, an actor with no name, another word, and a bare kind are each refused.
#[test]
fn who_may_set_a_tag_is_a_kind_or_an_actor() {
    let read = |text: &str| Setter::try_from(text.to_owned()).ok();

    assert_eq!(read("kind:build"), Some(Setter::Kind(Kind::Build)));
    assert_eq!(
        read("kind:investigate"),
        Some(Setter::Kind(Kind::Investigate))
    );
    assert_eq!(
        read("actor:a:b"),
        ActorName::try_from("a:b".to_owned())
            .ok()
            .map(Setter::Actor)
    );
    for text in ["kind:plan", "actor:", "person:ada", "build"] {
        assert_eq!(read(text), None, "{text}");
    }
}

/// A requirement is a check or a status, never both, before a stage that the board knows; a status names its repository, and a check never does.
///
/// Scenario: a tag requires a check and a status at once, neither, a check before a stage that is not one, and a check of a repository; then a status of a repository, and a status of none before `landing`.
///
/// Expected behavior:
/// - the first four files are refused;
/// - the status of a repository is read with it, and the status of none is read with none, for landing to judge.
#[test]
fn a_requirement_is_a_check_or_a_status() {
    for line in [
        r#"require = [{ check = "c", status = "s", before = "brief" }]"#,
        r#"require = [{ before = "brief" }]"#,
        r#"require = [{ check = "c", before = "lunch" }]"#,
        r#"require = [{ check = "c", repository = "multistable/site", before = "merge" }]"#,
    ] {
        assert!(toml::from_str::<Tags>(&one_tag(line)).is_err(), "{line}");
    }
    let requirement = |line: &str| {
        let read: Tags = toml::from_str(&one_tag(line)).unwrap();
        read.tag.into_values().next().unwrap().require
    };
    let named = requirement(
        r#"require = [{ status = "s", repository = "multistable/site", before = "merge" }]"#,
    );
    let none = requirement(r#"require = [{ status = "s", before = "landing" }]"#);

    assert!(matches!(
        named.as_slice(),
        [Requirement::Status { repository: Some(repository), .. }] if repository.as_str() == "multistable/site"
    ));
    assert!(matches!(
        none.as_slice(),
        [Requirement::Status {
            repository: None,
            ..
        }]
    ));
}

/// A repository's apply is named by the beginning of its statuses' names, which is never empty, so that no entry names every status as its apply.
///
/// Scenario: the sample's third repository is read with `applied_by` emptied.
///
/// Expected behavior:
/// - the file is refused, the refusal saying that the beginning is never empty.
#[test]
fn a_repositorys_apply_is_named_by_a_beginning_that_is_never_empty() {
    let message = refused::<Repositories>(
        &REPOSITORIES.replace(r#"applied_by = "apply/""#, r#"applied_by = """#),
    );

    assert!(message.contains("never empty"), "{message}");
}

/// Who may accept names its actors where creating the card accepts it, and only there.
///
/// Scenario: a tag's acceptance is read as by its creator with no actors, and as by the engineer with actors.
///
/// Expected behavior:
/// - each is refused;
/// - by its creator with one actor is read with that actor.
#[test]
fn only_acceptance_by_the_creator_names_actors() {
    for line in [
        r#"accept = { by = "creator" }"#,
        r#"accept = { by = "engineer", actors = ["night"] }"#,
    ] {
        assert!(toml::from_str::<Tags>(&one_tag(line)).is_err(), "{line}");
    }
    let read: Tags = toml::from_str(&one_tag(
        r#"accept = { by = "creator", actors = ["night"] }"#,
    ))
    .unwrap();
    assert_eq!(
        read.tag.values().next().and_then(|tag| tag.accept.clone()),
        Some(Acceptance::Creator {
            actors: vec![ActorName::try_from("night".to_owned()).unwrap()]
        })
    );
}
