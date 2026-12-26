// SPDX-License-Identifier: Apache-2.0
//! The commands that make cards: a create's tags and acceptance, and a split of an open card into numbered pieces; and a card's tags in effect, which a create and every later rule read alike.

#[cfg(test)]
mod conflicts;
#[cfg(test)]
mod owners;
#[cfg(test)]
mod split;
#[cfg(test)]
mod tags;

use firstorder_board_domain::{
    Acceptance, Attempt, Card, Decision, Declared, Given, Route, Setter, TagType, Written, decide,
    evolve,
};
use wire::access::{Caller, Connector, Kind, Role as PersonRole};
use wire::board::{
    CardCreated, CardSplit, Close, Closing, Command, Create, Holder, Piece, Priority, Role, Split,
    Tag, TagAdded,
};
use wire::log::Event;
use wire::policy::Runner;
use wire::{Code, Open};

use crate::fixtures::{
    ada, apply, bug, card_id, code_of, declared, engineer, entry, given, grace, id, in_role, now,
    person, reporter, turn,
};

/// Returns the pieces 101 and 102 of a split.
fn pieces() -> Vec<Piece> {
    vec![
        Piece {
            card: id(101),
            title: "Read the export".to_owned(),
        },
        Piece {
            card: id(102),
            title: "Write the export".to_owned(),
        },
    ]
}

/// Returns the `card.created` of the piece `n`, titled `title` and numbered `number`, as a split of the working bug makes it.
fn piece(n: u128, title: &str, number: u32) -> Written {
    Written {
        card: id(n),
        event: Event::CardCreated(CardCreated {
            id: id(n),
            board: "fo".parse().unwrap(),
            number: std::num::NonZeroU32::new(number).unwrap(),
            title: title.to_owned(),
            body: String::new(),
            r#type: Some("bug".parse().unwrap()),
            priority: Priority::try_from(0).unwrap(),
            reporter: reporter(),
            engineer: None,
            holder: Open::Known(Holder::Program),
            role: Open::Known(Role::Working),
            from: Some(card_id()),
            channel: Some("direct".parse().unwrap()),
            owner: Some(reporter()),
        }),
    }
}

/// A split is made of an open card alone, and its pieces are new cards that take the given number and the numbers after it, one each, in their order.
///
/// Scenario: the bug, working, is split by an engineer into pieces 101 and 102, with the number 7 given; the bug closed as merged is split the same way.
///
/// Expected behavior:
/// - the open bug's split writes `card.split` of both pieces about the bug, then `card.created` of piece 101, numbered 7, and of piece 102, numbered 8, each about itself, in the bug's role, with its board, channel, type, priority, reporter, owner, engineer and holder, grown out of it;
/// - the closed bug's split is refused `no_such_move`.
#[test]
fn a_split_makes_numbered_pieces_of_an_open_card_alone() {
    let split = Command::Split(Split { pieces: pieces() });
    let working = in_role(&bug().0, Role::Working);
    let mut seq = 10;
    let close = Command::Close(Close {
        how: Closing::Merged,
        words: None,
    });
    let closed = apply(Some(working.clone()), &close, &engineer(), now(), &mut seq)
        .0
        .unwrap();

    let written = decide(Some(&working), &split, &engineer(), &given(), now());
    let refused = decide(Some(&closed), &split, &engineer(), &given(), now());

    assert_eq!(
        written.unwrap(),
        [
            Written {
                card: card_id(),
                event: Event::CardSplit(CardSplit { pieces: pieces() }),
            },
            piece(101, "Read the export", 7),
            piece(102, "Write the export", 8),
        ]
    );
    assert_eq!(refused.unwrap_err().code(), Code::NoSuchMove);
}

/// Returns the `tag.added` of the tags `hold`, `later` and `nobody` about the piece `n`, as the card carries them: `later` plain, the others declared.
fn tags_on(n: u128) -> [Written; 3] {
    [("hold", false), ("later", true), ("nobody", false)].map(|(name, plain)| Written {
        card: id(n),
        event: Event::TagAdded(TagAdded {
            name: name.parse().unwrap(),
            plain,
        }),
    })
}

/// A split is made of a card past the gate alone, and each piece carries its card's tags, so that what a tag carries, a hold or who accepts, stands on every piece; a tag's cap for the day refuses no split, and a piece takes no decision of its own.
///
/// Scenario: the bug carries the declared `hold`, which routes with a cap of 1 that today's one card has reached, the declared `nobody`, which says that no one accepts, and the plain `later`. An engineer splits it into pieces 101 and 102, with the number 7 given, in intake, in waiting for a yes and in working; the piece 101 of the split in working is folded.
///
/// Expected behavior:
/// - in intake and in waiting for a yes, the split is refused `before_acceptance`;
/// - in working, it writes `card.split`, then of each piece its `card.created` and a `tag.added` of `hold`, `later` and `nobody`, each as the card carries it;
/// - the piece 101 carries the card's three tags, and nothing is decided on it.
#[test]
fn a_split_is_made_past_the_gate_and_each_piece_carries_its_cards_tags() {
    let mut given = given();
    let hold = Declared {
        route: Some(Route {
            lead: ada(),
            cap_per_day: std::num::NonZeroU32::new(1),
        }),
        ..declared()
    };
    let nobody = Declared {
        acceptance: Some(Acceptance::Nobody),
        ..declared()
    };
    given.tags.insert("hold".parse().unwrap(), hold);
    given.tags.insert("nobody".parse().unwrap(), nobody);
    given.today.insert("hold".parse().unwrap(), 1);
    let mut bug = bug().0;
    for (name, plain) in [("hold", false), ("later", true), ("nobody", false)] {
        let name: wire::board::TagName = name.parse().unwrap();
        bug.tags.insert(name.clone(), TagAdded { name, plain });
    }
    let split = Command::Split(Split { pieces: pieces() });
    let refused = [Role::Intake, Role::WaitingForYes].map(|role| {
        decide(
            Some(&in_role(&bug, role)),
            &split,
            &engineer(),
            &given,
            now(),
        )
        .unwrap_err()
        .code()
    });

    let written = decide(
        Some(&in_role(&bug, Role::Working)),
        &split,
        &engineer(),
        &given,
        now(),
    )
    .unwrap();
    let piece_101 = written
        .iter()
        .filter(|line| line.card == id(101))
        .zip(1_u64..)
        .fold(None, |card, (line, seq)| {
            evolve(card, &entry(seq, &engineer(), now(), &line.event))
        })
        .unwrap();

    let mut expected = vec![Written {
        card: card_id(),
        event: Event::CardSplit(CardSplit { pieces: pieces() }),
    }];
    expected.push(piece(101, "Read the export", 7));
    expected.extend(tags_on(101));
    expected.push(piece(102, "Write the export", 8));
    expected.extend(tags_on(102));
    assert_eq!(refused, [Code::BeforeAcceptance, Code::BeforeAcceptance]);
    assert_eq!(written, expected);
    assert_eq!(piece_101.tags, bug.tags);
    assert_eq!(piece_101.decision, Decision::Awaited);
}

/// Returns a create of the card of the tests that names `tags`.
fn create_tagged(tags: &[&str]) -> Command {
    Command::Create(Create {
        id: card_id(),
        title: "Can the export keep the last line?".to_owned(),
        body: None,
        r#type: None,
        priority: None,
        tags: tags.iter().map(|name| name.parse().unwrap()).collect(),
        board: None,
        from: None,
        take: None,
        channel: None,
    })
}

/// Returns the bug, carrying each tag of `tags`, plain where its flag says so.
fn carrying(tags: &[(&str, bool)]) -> Card {
    let mut card = bug().0;
    for (name, plain) in tags {
        let name: wire::board::TagName = name.parse().unwrap();
        card.tags.insert(
            name.clone(),
            TagAdded {
                name,
                plain: *plain,
            },
        );
    }
    card
}

/// Returns a tag of `name`.
fn tag(name: &str) -> Command {
    Command::Tag(Tag {
        name: name.parse().unwrap(),
    })
}

/// A create judges its tags as a whole: two tags of one group are refused, and a tag lets its creator accept only where the creator is one of its actors; an ended turn creates no card.
///
/// Scenario: `p1` and `p2` are of one group, and `form` may be set by the extensions 60 and 61 and lets 60 accept by creating. An engineer creates a card with `p1` and `p2`; the extension 61 creates one with `form`; an investigation's ended turn creates one with no tags.
///
/// Expected behavior:
/// - the create with `p1` and `p2` is refused `tag_conflict`;
/// - the extension 61's create writes `card.created` and `tag.added` of `form`, and no `card.accepted`;
/// - the ended turn's create is refused `not_live`.
#[test]
fn a_create_judges_its_tags_as_a_whole_and_its_creator_by_the_tags_actors() {
    let mut given = given();
    let grouped = Declared {
        group: Some("priority".parse().unwrap()),
        ..declared()
    };
    let form = Declared {
        setters: vec![Setter::Actor(id(60)), Setter::Actor(id(61))],
        acceptance: Some(Acceptance::Creator(vec![id(60)])),
        ..declared()
    };
    given.tags.insert("p1".parse().unwrap(), grouped.clone());
    given.tags.insert("p2".parse().unwrap(), grouped);
    given.tags.insert("form".parse().unwrap(), form);
    let other = Caller::Extension { actor: id(61) };
    let ended = turn(Kind::Investigate, Attempt::Ended);

    let conflict = decide(
        None,
        &create_tagged(&["p1", "p2"]),
        &engineer(),
        &given,
        now(),
    );
    let created = decide(None, &create_tagged(&["form"]), &other, &given, now());
    let late = decide(None, &create_tagged(&[]), &ended, &given, now());

    let kinds: Vec<&str> = created
        .unwrap()
        .iter()
        .map(|line| line.event.kind())
        .collect();
    assert_eq!(conflict.unwrap_err().code(), Code::TagConflict);
    assert_eq!(kinds, ["card.created", "tag.added"]);
    assert_eq!(late.unwrap_err().code(), Code::NotLive);
}

/// Returns the kinds of what `command` by `caller` writes, joined by spaces, or the code of its refusal.
fn written(command: &Command, caller: &Caller, given: &Given) -> Result<String, Code> {
    decide(None, command, caller, given, now())
        .map(|lines| {
            lines
                .iter()
                .map(|line| line.event.kind())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .map_err(|refused| code_of(&refused))
}

/// A create accepts the card only where one of its tags lets its creator accept and names them, and the creator is a person, from a page, the command line or a connector, or an extension: a turn's, a laptop's and the platform's create never accepts.
///
/// Scenario: the tag `form` lets its creator accept, and names as its actors and its setters ada, the reporter, the turns' actor 50, the extension 60 and the platform 70; the turns of both kinds may set it too. Each sort of caller creates a card with `form`: ada on a page, ada through a connector, the reporter, ada's laptop, the reporter's laptop, a build's turn, an investigation's turn, the extension 60 and the platform.
///
/// Expected behavior:
/// - ada, on a page and through a connector, the reporter and the extension write `card.created`, `tag.added` and `card.accepted`;
/// - the investigation's turn and the platform write `card.created` and `tag.added` alone: the card is created waiting;
/// - each laptop is refused `person_only`, since a declared tag is never a laptop's;
/// - the build's turn is refused `not_yours`, since it creates no card.
#[test]
fn a_create_accepts_only_by_a_person_or_an_extension_that_its_tag_names() {
    let actors = vec![ada(), reporter(), id(50), id(60), id(70)];
    let mut given = given();
    let mut setters: Vec<Setter> = actors.iter().copied().map(Setter::Actor).collect();
    setters.extend([Setter::Kind(Kind::Build), Setter::Kind(Kind::Investigate)]);
    let form = Declared {
        setters,
        acceptance: Some(Acceptance::Creator(actors)),
        ..declared()
    };
    given.tags.insert("form".parse().unwrap(), form);
    let callers = [
        engineer(),
        Caller::Connector {
            connector: Connector::Slack,
            actor: ada(),
            role: PersonRole::Engineer,
        },
        person(reporter(), PersonRole::Reporter),
        Caller::Laptop {
            actor: ada(),
            role: PersonRole::Engineer,
        },
        Caller::Laptop {
            actor: reporter(),
            role: PersonRole::Reporter,
        },
        turn(Kind::Build, Attempt::Live),
        turn(Kind::Investigate, Attempt::Live),
        Caller::Extension { actor: id(60) },
        Caller::Platform { actor: id(70) },
    ];

    let met: Vec<Result<String, Code>> = callers
        .iter()
        .map(|caller| written(&create_tagged(&["form"]), caller, &given))
        .collect();

    let accepted = Ok("card.created tag.added card.accepted".to_owned());
    let waiting = Ok("card.created tag.added".to_owned());
    assert_eq!(
        met,
        [
            accepted.clone(),
            accepted.clone(),
            accepted.clone(),
            Err(Code::PersonOnly),
            Err(Code::PersonOnly),
            Err(Code::NotYours),
            waiting.clone(),
            accepted,
            waiting,
        ]
    );
}

/// Returns, for each effect that takes one value on a card, its name and two declared tags that give it two values: for `accept`, one that lets its creator ada accept and one that says that no one accepts.
fn two_values() -> [(&'static str, Declared, Declared); 4] {
    let route = |lead| Declared {
        route: Some(Route {
            lead,
            cap_per_day: None,
        }),
        ..declared()
    };
    let typed = |is: &str| Declared {
        card_type: Some(TagType {
            is: is.parse().unwrap(),
            gated: None,
        }),
        ..declared()
    };
    let accept = |acceptance| Declared {
        acceptance: Some(acceptance),
        ..declared()
    };
    let runner = |model: &str| Declared {
        runner: Some(Runner {
            model: Some(model.to_owned()),
            fallback: None,
            effort: None,
            steps: None,
            fake: false,
            runs_as: None,
        }),
        ..declared()
    };
    [
        ("route", route(ada()), route(grace())),
        ("type", typed("bug"), typed("question")),
        (
            "accept",
            accept(Acceptance::Creator(vec![ada()])),
            accept(Acceptance::Nobody),
        ),
        ("runner", runner("a-model"), runner("another-model")),
    ]
}

/// A card takes one value of each of `route`, `type`, `accept` and `runner`: a tag that gives one of them a value that differs from another tag's is refused `tag_conflict`, at create and at tag, as a second tag of a group is; one that gives the same value passes. So a tag that says that no one accepts never meets one that lets the creator accept.
///
/// Scenario: for each of the four effects, the tags `one` and `two` give it two values, and `same` the value that `one` gives. Ada creates a card with `one` and `two`, and one with `one` and `same`, and tags the bug that carries `one` with `two`.
///
/// Expected behavior:
/// - for each effect, the create with `one` and `two` and the tag of `two` are refused `tag_conflict`;
/// - the create with `one` and `same` writes `card.created` and both `tag.added`, and for `accept`, the creator's `card.accepted` after them.
#[test]
fn a_card_takes_one_route_type_acceptance_and_runner_at_create_and_at_tag() {
    let tag_two = Command::Tag(Tag {
        name: "two".parse().unwrap(),
    });
    let mut bug = bug().0;
    bug.tags.insert(
        "one".parse().unwrap(),
        TagAdded {
            name: "one".parse().unwrap(),
            plain: false,
        },
    );

    let met: Vec<_> = two_values()
        .into_iter()
        .map(|(effect, one, two)| {
            let mut given = given();
            given.tags.insert("same".parse().unwrap(), one.clone());
            given.tags.insert("one".parse().unwrap(), one);
            given.tags.insert("two".parse().unwrap(), two);
            let tagged = decide(Some(&bug), &tag_two, &engineer(), &given, now());
            (
                effect,
                written(&create_tagged(&["one", "two"]), &engineer(), &given),
                code_of(&tagged.unwrap_err()),
                written(&create_tagged(&["one", "same"]), &engineer(), &given),
            )
        })
        .collect();

    let both = Ok("card.created tag.added tag.added".to_owned());
    let conflict = Err(Code::TagConflict);
    assert_eq!(
        met,
        [
            ("route", conflict.clone(), Code::TagConflict, both.clone()),
            ("type", conflict.clone(), Code::TagConflict, both.clone()),
            (
                "accept",
                conflict.clone(),
                Code::TagConflict,
                Ok("card.created tag.added tag.added card.accepted".to_owned()),
            ),
            ("runner", conflict, Code::TagConflict, both),
        ]
    );
}

/// A tag's value is compared with every tag's, on the card or named before it by the same create, and a tag that says nothing of a value is no conflict.
///
/// Scenario: `one` routes to ada and `two` to grace; `aside` says nothing of a route. Ada creates a card with `one` and `aside`, and one with `one`, `aside` and `two`. The bug carries `aside` and `one`, and ada tags it `two`; the bug that carries `one` alone is tagged `aside`.
///
/// Expected behavior:
/// - the create with `one` and `aside` writes `card.created` and both `tag.added`;
/// - the create with all three is refused `tag_conflict`, since `two` differs from `one`, though not from `aside` before it;
/// - the tag of `two` on the bug that carries `aside` and `one` is refused `tag_conflict`, since it differs from its second tag;
/// - the tag of `aside` writes `tag.added`.
#[test]
fn a_tags_value_meets_every_tags_and_silence_is_no_conflict() {
    let mut given = given();
    let route = |lead| Declared {
        route: Some(Route {
            lead,
            cap_per_day: None,
        }),
        ..declared()
    };
    given.tags.insert("one".parse().unwrap(), route(ada()));
    given.tags.insert("two".parse().unwrap(), route(grace()));
    given.tags.insert("aside".parse().unwrap(), declared());
    let tag_on = |card: &Card, name: &str| {
        decide(Some(card), &tag(name), &engineer(), &given, now())
            .map(|lines| {
                lines
                    .iter()
                    .map(|line| line.event.kind())
                    .collect::<Vec<_>>()
            })
            .map_err(|refused| code_of(&refused))
    };

    let quiet = written(&create_tagged(&["one", "aside"]), &engineer(), &given);
    let three = written(
        &create_tagged(&["one", "aside", "two"]),
        &engineer(),
        &given,
    );
    let second = tag_on(&carrying(&[("aside", false), ("one", false)]), "two");
    let silent = tag_on(&carrying(&[("one", false)]), "aside");

    assert_eq!(quiet, Ok("card.created tag.added tag.added".to_owned()));
    assert_eq!(three, Err(Code::TagConflict));
    assert_eq!(second, Err(Code::TagConflict));
    assert_eq!(silent, Ok(vec!["tag.added"]));
}
