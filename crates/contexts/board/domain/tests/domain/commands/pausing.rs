// SPDX-License-Identifier: Apache-2.0
//! A card's pause and its resume: what each writes, what a second pause writes, or is told of the first, which pause an agent on a laptop resumes, that a paused card is not split, and that no other command names the tag `paused`.

use firstorder_board_domain::{Attempt, Card, Declared, Given, Setter, decide, evolve};
use serde_json::{Value, json};
use wire::Code;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    ActorId, Close, Closing, Command, Create, Pause, Piece, Resume, Role, Split, Tag, TagAdded,
    TagRemoved, Untag,
};
use wire::log::Event;
use wire::policy::{Hold, Stops};

use crate::fixtures::{
    a_bug, ada, apply, at, bug, code_of, declared, engineer, entry, given, grace, id, in_role, now,
    pausable, person, turn,
};

/// Returns a pause for `reason`, or one that gives none.
fn pause(reason: Option<&str>) -> Command {
    Command::Pause(Pause {
        reason: reason.map(str::to_owned),
    })
}

/// Returns a resume for `reason`, or one that gives none.
fn resume(reason: Option<&str>) -> Command {
    Command::Resume(Resume {
        reason: reason.map(str::to_owned),
    })
}

/// Returns the line that puts `paused` on a card in effect, for `reason`.
fn added(reason: Option<&str>) -> Event {
    Event::TagAdded(TagAdded {
        tag: "paused".parse().unwrap(),
        plain: false,
        reason: reason.map(str::to_owned),
    })
}

/// Returns the line that puts `paused` on a card plain, as a `tag` did while no policy declared it.
fn added_plain() -> Event {
    Event::TagAdded(TagAdded {
        tag: "paused".parse().unwrap(),
        plain: true,
        reason: None,
    })
}

/// Returns the line that takes `paused` off a card, for `reason`.
fn removed(reason: Option<&str>) -> Event {
    Event::TagRemoved(TagRemoved {
        tag: "paused".parse().unwrap(),
        reason: reason.map(str::to_owned),
    })
}

/// Returns the bug once ada wrote `event` on it, an hour ago, at eleven.
fn after(event: &Event) -> Card {
    written_by(&engineer(), event)
}

/// Returns the bug once `caller` wrote `event` on it, an hour ago, at eleven.
fn written_by(caller: &Caller, event: &Event) -> Card {
    let line = entry(9, caller, at("2026-12-19T11:00:00Z"), event);
    evolve(Some(bug().0), &line).unwrap()
}

/// Returns an agent's session on the laptop of the engineer `actor`.
fn laptop(actor: ActorId) -> Caller {
    Caller::Laptop {
        actor,
        role: PersonRole::Engineer,
    }
}

/// Returns what `command` by `caller` writes on `card`, by the facts `given`, or the code of its refusal.
fn met(card: &Card, command: &Command, caller: &Caller, given: &Given) -> Result<Vec<Event>, Code> {
    decide(Some(card), command, caller, given, now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refusal| code_of(&refusal))
}

/// Returns what a pause of `card` by `caller`, for the reason `It is mine.`, writes; or the code and the `details` of its refusal.
fn paused_again(card: &Card, caller: &Caller) -> Result<Vec<Event>, (Code, Value)> {
    let second = pause(Some("It is mine."));
    decide(Some(card), &second, caller, &pausable(), now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refused| (code_of(&refused), json!(refused)["details"].clone()))
}

/// A pause puts the tag `paused` on the card in effect, and a resume takes it off, each for the reason that its person gives, where they give one.
///
/// Scenario: an engineer pauses the bug and resumes it once paused, each with a reason, with none, and with one that is white space.
///
/// Expected behavior:
/// - the pause writes one `tag.added` of `paused`, not plain, with the reason, or with none;
/// - the resume writes one `tag.removed` of `paused`, with the reason, or with none;
/// - white space is refused `empty_words`, to both.
#[test]
fn a_pause_puts_the_tag_on_and_a_resume_takes_it_off() {
    let (bug, paused) = (bug().0, after(&added(None)));
    let reasons = [None, Some("The brief names the wrong table."), Some(" ")];

    let by = |card: &Card, command: &Command| met(card, command, &engineer(), &pausable());
    let to_pause = reasons.map(|reason| by(&bug, &pause(reason)));
    let to_resume = reasons.map(|reason| by(&paused, &resume(reason)));

    let [none, some, _] = reasons;
    let empty = Err(Code::EmptyWords);
    assert_eq!(
        to_pause,
        [Ok(vec![added(none)]), Ok(vec![added(some)]), empty.clone()]
    );
    assert_eq!(
        to_resume,
        [Ok(vec![removed(none)]), Ok(vec![removed(some)]), empty]
    );
}

/// A second pause of one person's, by an act of theirs or by an agent of theirs, writes nothing while their first stands, whoever paused the card before it, and is told of that first: since when, by whom, and why, where that was said.
///
/// Scenario: ada paused the bug at eleven, with a reason, and with none, and once grace's laptop had paused it; ada pauses each at noon, and so does her laptop, with a reason of their own.
///
/// Expected behavior:
/// - each is refused `already_paused`, whose `details` give eleven as `since` and ada as `by`, and nothing of grace's;
/// - they give ada's `reason` where she gave one, and no `reason` where she gave none.
#[test]
fn a_second_pause_of_one_persons_writes_nothing_and_is_told_of_the_first() {
    let why = "The brief is wrong.";
    let first = entry(
        9,
        &laptop(grace()),
        at("2026-12-19T10:00:00Z"),
        &added(None),
    );
    let hers = entry(
        10,
        &engineer(),
        at("2026-12-19T11:00:00Z"),
        &added(Some(why)),
    );
    let beside = evolve(evolve(Some(bug().0), &first), &hers).unwrap();
    let since = "2026-12-19T11:00:00Z";
    let said = json!({ "since": since, "by": ada(), "reason": why });
    let cases = [
        (after(&added(Some(why))), said.clone()),
        (after(&added(None)), json!({ "since": since, "by": ada() })),
        (beside, said),
    ];

    for (card, told) in cases {
        for caller in [engineer(), laptop(ada())] {
            let again = paused_again(&card, &caller);

            assert_eq!(
                again,
                Err((Code::AlreadyPaused, told.clone())),
                "{caller:?}"
            );
        }
    }
}

/// A pause of a card that somebody else paused, or the program by itself, is written beside theirs, for its own reason.
///
/// Scenario: ada paused the bug, and so did her laptop, and the program by itself; grace pauses each, with a reason of her own, and so does her laptop.
///
/// Expected behavior:
/// - each writes one `tag.added` of `paused`, not plain, with grace's reason.
#[test]
fn a_pause_beside_somebody_elses_is_written() {
    let pausers = [
        engineer(),
        laptop(ada()),
        Caller::Platform { actor: id(70) },
    ];

    for pauser in &pausers {
        for caller in [person(grace(), PersonRole::Engineer), laptop(grace())] {
            let card = written_by(pauser, &added(Some("The brief is wrong.")));

            let written = paused_again(&card, &caller);

            let hers = Ok(vec![added(Some("It is mine."))]);
            assert_eq!(written, hers, "{pauser:?}, then {caller:?}");
        }
    }
}

/// An agent on an engineer's laptop pauses a card, and resumes what its own person paused, by an act of theirs or by an agent of theirs, and no other pause: what somebody else paused, or the program by itself, a person resumes by their own act, whoever they are.
///
/// Scenario: ada's laptop pauses the bug. Then ada's laptop, and ada by an act of her own, each resume the bug as ada paused it, as her laptop did, as grace did, as grace's laptop did, and as the program did by itself.
///
/// Expected behavior:
/// - the laptop's pause writes one `tag.added` of `paused`, not plain;
/// - the laptop's resume of what ada or her laptop paused writes one `tag.removed` of `paused`;
/// - its resume of the others is refused `person_only`, by a sentence that says that the pause is somebody else's, of grace's two, and the program's, of the last;
/// - ada's own resume of each of the five writes the `tag.removed`.
#[test]
fn an_agent_resumes_what_its_own_person_paused_and_a_person_resumes_every_pause() {
    let pausers = [
        engineer(),
        laptop(ada()),
        person(grace(), PersonRole::Engineer),
        laptop(grace()),
        Caller::Platform { actor: id(70) },
    ];
    let resumed_by = |caller: &Caller| {
        pausers.each_ref().map(|pauser| {
            let card = written_by(pauser, &added(None));
            decide(Some(&card), &resume(None), caller, &pausable(), now())
                .map(|lines| lines[0].event.clone())
                .map_err(|refused| (code_of(&refused), refused.to_string()))
        })
    };

    let to_pause = met(&bug().0, &pause(None), &laptop(ada()), &pausable());
    let by_the_laptop = resumed_by(&laptop(ada()));
    let by_ada = resumed_by(&engineer());

    let lifted = || Ok(removed(None));
    let left = |whose: &str| {
        let sentence =
            format!("The pause is {whose}, and an agent ends only one that its own person made.");
        Err((Code::PersonOnly, sentence))
    };
    assert_eq!(to_pause, Ok(vec![added(None)]));
    assert_eq!(
        by_the_laptop,
        [
            lifted(),
            lifted(),
            left("somebody else's"),
            left("somebody else's"),
            left("the program's"),
        ]
    );
    assert_eq!(by_ada, [(); 5].map(|()| lifted()));
}

/// A card that stands paused is not split, whoever asks, since a piece of it would carry the pause as the splitter's own, which an agent of theirs could let go on; once it is resumed it is split, and its piece is born with no pause.
///
/// Scenario: ada paused the bug, which is working; an engineer, an engineer's laptop and a build's turn each split it into the piece 101, and each again once it is resumed.
///
/// Expected behavior:
/// - each split of the paused bug is refused `held`, and writes nothing;
/// - each split of the resumed one writes about the piece its `card.created` alone.
#[test]
fn a_paused_card_is_not_split_until_it_is_resumed() {
    let paused = in_role(&after(&added(None)), Role::Working);
    let line = entry(10, &engineer(), now(), &removed(None));
    let resumed = evolve(Some(paused.clone()), &line).unwrap();
    let split = Command::Split(Split {
        pieces: vec![Piece {
            card: id(101),
            title: "Read the export".to_owned(),
        }],
    });
    let build = turn(Kind::Build, Attempt::Live);

    for splitter in [&engineer(), &laptop(grace()), &build] {
        let held = met(&paused, &split, splitter, &pausable());
        let written = decide(Some(&resumed), &split, splitter, &pausable(), now()).unwrap();

        assert_eq!(held, Err(Code::Held), "{splitter:?}");
        let of_the_piece = written.iter().filter(|line| line.card == id(101));
        let lines: Vec<&Event> = of_the_piece.map(|line| &line.event).collect();
        assert!(
            matches!(lines.as_slice(), [Event::CardCreated(_)]),
            "{splitter:?}: {lines:?}"
        );
    }
}

/// A closed card is paused, and resumed, as an open one is, since a turn may run on it still.
///
/// Scenario: an engineer closes the bug, which is working, as merged; they pause it, and resume it once paused.
///
/// Expected behavior:
/// - the pause writes one `tag.added` of `paused`, not plain;
/// - the resume writes one `tag.removed` of `paused`.
#[test]
fn a_closed_card_is_paused_and_resumed_as_an_open_one_is() {
    let close = Command::Close(Close {
        how: Closing::Merged,
        words: None,
    });
    let working = in_role(&bug().0, Role::Working);
    let (closed, _) = apply(Some(working), &close, &engineer(), now(), &mut 10);
    let line = entry(20, &engineer(), now(), &added(None));
    let paused = evolve(closed.clone(), &line).unwrap();

    let by = |card: &Card, command: &Command| met(card, command, &engineer(), &pausable());
    let to_pause = by(&closed.unwrap(), &pause(None));
    let to_resume = by(&paused, &resume(None));

    assert_eq!(to_pause, Ok(vec![added(None)]));
    assert_eq!(to_resume, Ok(vec![removed(None)]));
}

/// No command that names a tag puts `paused` on a card or takes it off, whoever sends it and whatever the policy says of the tag; so an actor whom the tag's `set_by` names gains nothing by it.
///
/// Scenario: the policy declares `paused`, which an extension and builds set, and then declares it not at all. An engineer, their laptop, a build's turn and that extension each tag the bug `paused`, untag it from the bug that carries it, and create a card with it, but for the build, which creates none. The extension and the build's turn pause the bug, and resume the paused one.
///
/// Expected behavior:
/// - each tag, untag and create is refused `reserved_tag`, under both policies;
/// - each pause and each resume is refused `not_yours`.
#[test]
fn paused_is_put_on_and_taken_off_by_no_other_command() {
    let mut declaring = pausable();
    let setters = vec![Setter::Actor(id(60)), Setter::Kind(Kind::Build)];
    for paused in declaring.tags.values_mut() {
        paused.setters.clone_from(&setters);
    }
    let (extension, laptop) = (Caller::Extension { actor: id(60) }, laptop(ada()));
    let build = turn(Kind::Build, Attempt::Live);
    let (bug, paused) = (bug().0, after(&added(None)));
    let tag = || "paused".parse().unwrap();
    let create = Command::Create(Create {
        tags: vec![tag()],
        ..a_bug()
    });

    for given in [&declaring, &given()] {
        for caller in [&engineer(), &laptop, &build, &extension] {
            let marks = [
                met(&bug, &Command::Tag(Tag { tag: tag() }), caller, given),
                met(
                    &paused,
                    &Command::Untag(Untag { tag: tag() }),
                    caller,
                    given,
                ),
            ];
            let reserved = Err(Code::ReservedTag);
            assert_eq!(marks, [reserved.clone(), reserved], "{caller:?}");
        }
        for caller in [&engineer(), &laptop, &extension] {
            let created = decide(None, &create, caller, given, now()).unwrap_err();
            assert_eq!(code_of(&created), Code::ReservedTag, "{caller:?}");
        }
    }
    for caller in [&extension, &build] {
        let to_pause = met(&bug, &pause(None), caller, &declaring);
        let to_resume = met(&paused, &resume(None), caller, &declaring);
        let not_yours = Err(Code::NotYours);
        assert_eq!([to_pause, to_resume], [not_yours.clone(), not_yours]);
    }
}

/// A resume lifts the tag whoever put it on the card and however, and a pause gives effect to a tag that was put on plain, which holds nothing.
///
/// Scenario: the bug carries `paused` as a `tag` of an engineer's put it there, in effect, and as one put it there plain, while no policy declared it; an engineer pauses and resumes each, and the bug that carries no such tag. The laptop of another engineer resumes the plain one.
///
/// Expected behavior:
/// - the one in effect is refused a second pause, `already_paused`, and a resume removes the tag;
/// - the plain one is paused, by a `tag.added` that is not plain, and a resume removes the tag, the laptop's too, since it stops nothing;
/// - a resume of the bug that carries none is refused `not_paused`.
#[test]
fn a_resume_lifts_a_tag_put_on_by_hand_and_a_pause_gives_a_plain_one_effect() {
    let both = |card: &Card| {
        [pause(None), resume(None)].map(|command| met(card, &command, &engineer(), &pausable()))
    };
    let lifted = || Ok(vec![removed(None)]);
    let paused = || Ok(vec![added(None)]);

    assert_eq!(
        both(&after(&added(None))),
        [Err(Code::AlreadyPaused), lifted()]
    );
    assert_eq!(both(&after(&added_plain())), [paused(), lifted()]);
    let graces = met(
        &after(&added_plain()),
        &resume(None),
        &laptop(grace()),
        &pausable(),
    );
    assert_eq!(graces, lifted());
    assert_eq!(both(&bug().0), [paused(), Err(Code::NotPaused)]);
}

/// A pause that would stop nothing is refused, since the policy in force declares no `paused` with a hold of turns; a resume asks nothing of the policy.
///
/// Scenario: an engineer pauses the bug, and resumes it once paused, under a policy that declares no tag, one whose `paused` holds nothing, and one whose `paused` holds writes.
///
/// Expected behavior:
/// - each pause is refused `no_such_move`;
/// - each resume removes the tag.
#[test]
fn a_pause_is_refused_where_the_policys_tag_holds_no_turns() {
    let holding = |hold| Given {
        tags: [("paused".parse().unwrap(), Declared { hold, ..declared() })].into(),
        ..given()
    };
    let writes = Hold {
        what: Stops::Writes,
    };
    let paused = after(&added(None));

    for given in [given(), holding(None), holding(Some(writes))] {
        let to_pause = met(&bug().0, &pause(None), &engineer(), &given);
        let to_resume = met(&paused, &resume(None), &engineer(), &given);

        assert_eq!(to_pause, Err(Code::NoSuchMove), "{:?}", given.tags);
        assert_eq!(to_resume, Ok(vec![removed(None)]), "{:?}", given.tags);
    }
}
