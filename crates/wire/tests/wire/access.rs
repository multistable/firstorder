// SPDX-License-Identifier: Apache-2.0
//! The caller, the door that an entry writes of it, the credentials that a laptop calls with, an organisation's id, the permissions, and a grant's two lines.

use firstorder_wire::access::{
    Caller, Connector, GrantGiven, GrantRevoked, KeptOrganisation, Kind, OrganisationId,
    Organisations, Permission, Role, RoleId, Surface, Turn,
};
use firstorder_wire::board::{ActorId, CardId, Via};
use firstorder_wire::{Code, Credentials, CredentialsFile, Open, Sample};
use jiff::Timestamp;
use serde_json::{Value, json};

use crate::contracts::{EVENTS, ORGANISATION_ID, PERMISSIONS, admits, definition, schema};
use crate::ids::slugs::{NO_SLUGS, SLUGS};

/// Returns the actor whose id is `last` in its final group.
fn actor(last: &str) -> ActorId {
    format!("6f9619ff-8b86-4011-b42d-{last:0>12}")
        .parse()
        .unwrap()
}

/// Each sort of caller comes through one door, and an entry names the person for whom a laptop or a connector acts.
///
/// Scenario: a caller of each sort, a person on the page and at the command line, a laptop, a turn, an extension, each connector and the platform, each with its own actor, gives its door and its actor.
///
/// Expected behavior:
/// - the doors are, in order, `page`, `cli`, `laptop`, `turn`, `extension`, `linear`, `slack` and `engine`;
/// - each caller gives its own actor, the person's for the laptop and the connectors.
#[test]
fn each_sort_of_caller_comes_through_one_door() {
    let card: CardId = "6f9619ff-8b86-4011-b42d-00c04fc964ff".parse().unwrap();
    let callers = [
        Caller::Person {
            actor: actor("1"),
            role: Role::Engineer,
            surface: Surface::Page,
        },
        Caller::Person {
            actor: actor("2"),
            role: Role::Reporter,
            surface: Surface::CommandLine,
        },
        Caller::Laptop {
            actor: actor("3"),
            role: Role::Owner,
        },
        Caller::Turn(Turn {
            actor: actor("4"),
            kind: Kind::Build,
            card,
            live: true,
        }),
        Caller::Extension { actor: actor("5") },
        Caller::Connector {
            connector: Connector::Linear,
            actor: actor("6"),
            role: Role::Guest,
        },
        Caller::Connector {
            connector: Connector::Slack,
            actor: actor("7"),
            role: Role::Engineer,
        },
        Caller::Platform { actor: actor("8") },
    ];

    let doors: Vec<Via> = callers.iter().map(Caller::via).collect();
    let actors: Vec<&ActorId> = callers.iter().map(Caller::actor).collect();

    assert_eq!(
        doors,
        [
            Via::Page,
            Via::Cli,
            Via::Laptop,
            Via::Turn,
            Via::Extension,
            Via::Linear,
            Via::Slack,
            Via::Engine,
        ]
    );
    let expected: Vec<ActorId> = (1..=8).map(|n| actor(&n.to_string())).collect();
    assert_eq!(actors, expected.iter().collect::<Vec<_>>());
}

/// The `Debug` of credentials writes the server's address, and nothing of the token, so that no value printed for a person or a test shows it.
///
/// Scenario: credentials of an invented server's address and an invented token are written by `Debug`, plainly and in its alternate form, and so is a credentials file that holds them first and again among the others.
///
/// Expected behavior:
/// - each holds the address;
/// - none holds the token, nor its 49 characters after its organisation.
#[test]
fn the_debug_of_credentials_writes_the_address_alone() {
    let secret = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdEfGhIjK";
    let credentials = Credentials {
        url: "http://127.0.0.1:7171".to_owned(),
        token: format!("fo_laptop_acme_{secret}"),
    };
    let file = CredentialsFile {
        first: credentials.clone(),
        others: vec![credentials.clone()],
    };

    let written = [format!("{credentials:?}"), format!("{credentials:#?}")];
    let filed = [format!("{file:?}"), format!("{file:#?}")];

    for text in written.into_iter().chain(filed) {
        assert!(text.contains("http://127.0.0.1:7171"), "{text}");
        assert!(!text.contains(secret), "{text}");
        assert!(!text.contains("fo_laptop_"), "{text}");
    }
}

/// The texts that are an organisation's id: the shortest, the longest, and ones with a digit and a hyphen at each place after the first.
const IDS: [&str; 5] = [
    "ab",
    "a23456789012345678901234567890123456789",
    "acme",
    "a-1",
    "z9-",
];

/// The texts that are no organisation's id: the empty text, one letter, one character past the longest, a digit, a hyphen or a capital first, a capital, an underscore, a dot or a space later, a line feed after it, and a letter of another script.
const NO_IDS: [&str; 12] = [
    "",
    "a",
    "a234567890123456789012345678901234567890",
    "1acme",
    "-acme",
    "Acme",
    "acMe",
    "ac_me",
    "ac.me",
    "ac me",
    "acme\n",
    "acm\u{e9}",
];

/// An organisation's id is a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens, and nothing else.
///
/// Scenario: each of [`IDS`] and of [`NO_IDS`] is read as an organisation's id, from text and from JSON.
///
/// Expected behavior:
/// - each of [`IDS`] is read, and written back as it came, as text and as JSON;
/// - each of [`NO_IDS`] is refused with `bad_ref`, from text and from JSON.
#[test]
fn an_organisations_id_is_a_letter_then_1_to_38_letters_digits_or_hyphens() {
    for text in IDS {
        let id: OrganisationId = text.parse().unwrap();

        assert_eq!(id.as_str(), text);
        assert_eq!(id.to_string(), text);
        assert_eq!(serde_json::to_value(&id).unwrap(), json!(text));
        assert_eq!(
            serde_json::from_value::<OrganisationId>(json!(text)).unwrap(),
            id
        );
    }
    for text in NO_IDS {
        assert_eq!(
            text.parse::<OrganisationId>().unwrap_err().code(),
            Code::BadRef,
            "{text:?}"
        );
        assert!(serde_json::from_value::<OrganisationId>(json!(text)).is_err());
    }
}

/// The published schema of an organisation's id admits each text that the program reads as one, and no other, so that the program writes no id that its contract refuses and refuses none that it admits.
///
/// Scenario: each text `a?c`, `?bc` and `ab?`, with `?` each character of the Basic Multilingual Plane in turn, is read by the type and held to the committed contract; so are [`IDS`], [`NO_IDS`] and a number.
///
/// Expected behavior:
/// - for each, the type reads it exactly where the contract admits it;
/// - the contract admits each of [`IDS`], none of [`NO_IDS`], and no number.
#[test]
fn an_organisations_id_is_refused_alike_by_its_type_and_its_contract() {
    let contract = schema(ORGANISATION_ID);
    let published = jsonschema::options().build(&contract).unwrap();
    let both = |text: &str| {
        (
            text.parse::<OrganisationId>().is_ok(),
            published.is_valid(&json!(text)),
        )
    };

    let apart: Vec<String> = (0..=0xffff_u32)
        .filter_map(char::from_u32)
        .flat_map(|letter| {
            [
                format!("a{letter}c"),
                format!("{letter}bc"),
                format!("ab{letter}"),
            ]
        })
        .filter(|text| {
            let (read, admitted) = both(text);
            read != admitted
        })
        .collect();

    assert_eq!(apart, Vec::<String>::new());
    for text in IDS {
        assert_eq!(both(text), (true, true), "{text}");
    }
    for text in NO_IDS {
        assert_eq!(both(text), (false, false), "{text:?}");
    }
    assert!(!published.is_valid(&json!(12)));
}

/// Each permission is named once, as a noun, a dot and a verb, and the published list knows each of them, in the list's order, and no other.
///
/// Scenario: every permission of the list is named, and the committed contract's known values are read.
///
/// Expected behavior:
/// - there are 73 names, no two alike;
/// - each is lower-case letters or `_`, a dot, then lower-case letters or `_`, each side begun by a letter;
/// - the contract's known values are those names, in the list's order, so that the list holds every case of the type.
#[test]
fn each_permission_is_a_noun_and_a_verb_named_once_and_published() {
    let names: Vec<String> = Permission::ALL.iter().map(ToString::to_string).collect();
    let part = |text: &str| {
        text.chars()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
            && text
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter == '_')
    };

    let mut once = names.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), 73);
    assert_eq!(names.len(), 73);
    for name in &names {
        let (noun, verb) = name.split_once('.').unwrap();
        assert!(part(noun) && part(verb), "{name}");
    }
    let contract = schema(PERMISSIONS);
    let known: Vec<&String> = contract["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(known, names.iter().collect::<Vec<_>>());
}

/// The published list says of each permission what the type says: whether it is personal, of the configuration, and given by a relation.
///
/// Scenario: what the committed contract publishes of each permission is read, and those of four permissions written out: one of each sort the list holds but a plain one, and a plain one.
///
/// Expected behavior:
/// - the contract says of each of the 73 permissions whether it is personal, of the configuration and given by a relation, as the type does, and nothing else;
/// - `card.read` is given by a relation alone of the three; `card.signoff` is personal and given by a relation; `card.accept` is personal alone; `grant.give` is of the configuration alone; `card.edit` is none of them.
#[test]
fn the_published_list_says_what_each_permission_is() {
    let contract = schema(PERMISSIONS);
    let published = contract["x-permissions"].as_object().unwrap();
    let three = |personal: bool, configuration: bool, by_relation: bool| json!({ "personal": personal, "configuration": configuration, "by_relation": by_relation });

    assert_eq!(published.len(), 73);
    for permission in Permission::ALL {
        assert_eq!(
            published[&permission.to_string()],
            three(
                permission.personal(),
                permission.configuration(),
                permission.by_relation()
            ),
            "{permission:?}"
        );
    }
    assert_eq!(published["card.read"], three(false, false, true));
    assert_eq!(published["card.signoff"], three(true, false, true));
    assert_eq!(published["card.accept"], three(true, false, false));
    assert_eq!(published["grant.give"], three(false, true, false));
    assert_eq!(published["card.edit"], three(false, false, false));
}

/// A permission is shown as text by the name that it is written by, and read back as it was written; a name that the program does not know is refused as a permission, and the published list takes it, so that a reader keeps a permission that a newer program names.
///
/// Scenario: each permission is shown, written and read back; then `card.fly` is read as a permission and held to the committed contract.
///
/// Expected behavior:
/// - each permission is shown by its written name, `card.accept` among them, and reads back as itself;
/// - `card.fly` is no permission to the program, and the contract admits it.
#[test]
fn a_permission_reads_back_and_the_list_takes_a_newer_one() {
    for permission in Permission::ALL {
        let written = serde_json::to_value(permission).unwrap();

        assert_eq!(written, permission.to_string());
        assert_eq!(
            serde_json::from_value::<Permission>(written).unwrap(),
            *permission
        );
    }
    assert_eq!(Permission::CardAccept.to_string(), "card.accept");
    let newer = Value::from("card.fly");
    assert!(serde_json::from_value::<Permission>(newer.clone()).is_err());
    assert!(admits(&schema(PERMISSIONS), &newer));
}

/// A grant's two lines are written in their published forms, which the definitions named for their kinds admit, and read back: a place is `"organisation"` or one board, and whom a grant is to is one field named for its case.
///
/// Scenario: each sample of `grant.given` and of `grant.revoked` is written as JSON, held to the committed definition named for its kind, and read again.
///
/// Expected behavior:
/// - the grants are written, in order, as `engineer` given to the member numbered 4 at the board `factory` under the grant numbered 41, and as `admin` given to the member numbered 3 at the organisation under the grant numbered 42; the revocation names the grant numbered 41;
/// - each definition admits its payload, and each payload reads back as its sample.
#[test]
fn a_grants_lines_are_written_in_their_published_forms_and_read_back() {
    let root = schema(EVENTS);
    let given: Vec<Value> = GrantGiven::samples()
        .iter()
        .map(|grant| serde_json::to_value(grant).unwrap())
        .collect();
    let revoked: Vec<Value> = GrantRevoked::samples()
        .iter()
        .map(|grant| serde_json::to_value(grant).unwrap())
        .collect();

    assert_eq!(
        given,
        [
            json!({
                "grant": "00000000-0000-0000-0000-000000000029",
                "to": {"member": "00000000-0000-0000-0000-000000000004"},
                "role": "engineer",
                "at": {"board": "factory"},
            }),
            json!({
                "grant": "00000000-0000-0000-0000-00000000002a",
                "to": {"member": "00000000-0000-0000-0000-000000000003"},
                "role": "admin",
                "at": "organisation",
            }),
        ]
    );
    assert_eq!(
        revoked,
        [json!({"grant": "00000000-0000-0000-0000-000000000029"})]
    );
    for (sample, written) in GrantGiven::samples().iter().zip(&given) {
        assert!(
            admits(&definition(&root, "grant.given"), written),
            "{written}"
        );
        assert_eq!(
            &serde_json::from_value::<GrantGiven>(written.clone()).unwrap(),
            sample
        );
    }
    for (sample, written) in GrantRevoked::samples().iter().zip(&revoked) {
        assert!(
            admits(&definition(&root, "grant.revoked"), written),
            "{written}"
        );
        assert_eq!(
            &serde_json::from_value::<GrantRevoked>(written.clone()).unwrap(),
            sample
        );
    }
}

/// Whom a grant is to and its place, each of a case that the program does not know, are kept as they came, and malformed ones are refused.
///
/// Scenario: the first sample grant is given `{"automation": "deploys"}` as whom it is to, then `"everywhere"`, `{"group": "night"}` and `{"organisation": null}`, a field of the name that is a place as a word alone, as its place, none of which the program knows, and is read and written again; then, as whom, a member whose id is words, no field, and two fields; and, as its place, a board whose id is empty, no field, two fields, and a number.
///
/// Expected behavior:
/// - the definition of `grant.given` admits each newer grant, which reads with the newer value kept as unknown, and is written back as it was read;
/// - each malformed one is refused by the definition and by the type.
#[test]
fn whom_a_grant_is_to_and_its_place_are_kept_when_newer_and_refused_when_malformed() {
    let published = definition(&schema(EVENTS), "grant.given");
    let with = |field: &str, value: Value| {
        let mut grant = serde_json::to_value(&GrantGiven::samples()[0]).unwrap();
        grant[field] = value;
        grant
    };
    let read = |line: &Value| serde_json::from_value::<GrantGiven>(line.clone());

    let whom = with("to", json!({"automation": "deploys"}));
    let kept = read(&whom).unwrap();
    assert!(admits(&published, &whom), "{whom}");
    assert_eq!(kept.to, Open::Unknown(whom["to"].clone()));
    assert_eq!(serde_json::to_value(&kept).unwrap(), whom);
    for place in [
        json!("everywhere"),
        json!({"group": "night"}),
        json!({"organisation": null}),
    ] {
        let line = with("at", place.clone());
        let kept = read(&line).unwrap();
        assert!(admits(&published, &line), "{line}");
        assert_eq!(kept.at, Open::Unknown(place));
        assert_eq!(serde_json::to_value(&kept).unwrap(), line);
    }
    for malformed in [
        with("to", json!({"member": "card twelve"})),
        with("to", json!({})),
        with(
            "to",
            json!({"member": ActorId::numbered(4), "automation": "deploys"}),
        ),
        with("at", json!({"board": ""})),
        with("at", json!({})),
        with("at", json!({"board": "factory", "group": "night"})),
        with("at", json!(12)),
    ] {
        assert!(!admits(&published, &malformed), "{malformed}");
        assert!(read(&malformed).is_err(), "{malformed}");
    }
}

/// A role's id is a slug, as an object's id is, and the published definition admits each text that the type reads as one, and no other.
///
/// Scenario: each of [`SLUGS`] and of [`NO_SLUGS`] is read as a role's id, from text and from JSON; then each text `a?c`, `?bc` and `ab?`, with `?` each character of the Basic Multilingual Plane in turn, is read by the type and held to the committed definition `RoleId`.
///
/// Expected behavior:
/// - each of [`SLUGS`] is read, and written back as it came;
/// - each of [`NO_SLUGS`] is refused with `bad_ref`, from text and from JSON;
/// - the type reads each text exactly where the definition admits it, and the definition admits each of [`SLUGS`], none of [`NO_SLUGS`], and no number.
#[test]
fn a_roles_id_is_a_slug_as_an_objects_id_is() {
    let published = jsonschema::options()
        .build(&definition(&schema(EVENTS), "RoleId"))
        .unwrap();
    let both = |text: &str| {
        (
            text.parse::<RoleId>().is_ok(),
            published.is_valid(&json!(text)),
        )
    };

    for text in SLUGS {
        let id: RoleId = text.parse().unwrap();

        assert_eq!(id.as_str(), text);
        assert_eq!(serde_json::to_value(&id).unwrap(), json!(text));
        assert_eq!(serde_json::from_value::<RoleId>(json!(text)).unwrap(), id);
        assert_eq!(both(text), (true, true), "{text}");
    }
    for text in NO_SLUGS {
        assert_eq!(
            text.parse::<RoleId>().unwrap_err().code(),
            Code::BadRef,
            "{text:?}"
        );
        assert!(serde_json::from_value::<RoleId>(json!(text)).is_err());
        assert_eq!(both(text), (false, false), "{text:?}");
    }
    let apart: Vec<String> = (0..=0xffff_u32)
        .filter_map(char::from_u32)
        .flat_map(|letter| {
            [
                format!("a{letter}c"),
                format!("{letter}bc"),
                format!("ab{letter}"),
            ]
        })
        .filter(|text| {
            let (read, admitted) = both(text);
            read != admitted
        })
        .collect();

    assert_eq!(apart, Vec::<String>::new());
    assert!(!published.is_valid(&json!(12)));
}

/// A list of organisations holds a hundred at most, and names the last of them where more follow it.
///
/// Scenario: a list is made of 100 organisations, `org-0` to `org-99`, and of those and `org-100`.
///
/// Expected behavior:
/// - each holds the first 100, and the second alone names `org-99`, to list from.
#[test]
fn a_list_of_organisations_names_its_last_where_more_follow() {
    let kept = |count: usize| -> Vec<KeptOrganisation> {
        (0..count)
            .map(|n| KeptOrganisation {
                id: format!("org-{n}").parse().unwrap(),
                made: Timestamp::UNIX_EPOCH.into(),
                removed: None,
            })
            .collect()
    };
    let whole = Organisations::of(kept(100));
    let cut = Organisations::of(kept(101));

    assert_eq!((&whole.organisations, whole.after), (&kept(100), None));
    assert_eq!(cut.organisations, kept(100));
    assert_eq!(cut.after, Some("org-99".parse().unwrap()));
}
