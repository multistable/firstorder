// SPDX-License-Identifier: Apache-2.0
//! A card's pause and its resume: what each writes, what a second pause is told of the first, and that no other command puts the tag `paused` on a card or takes it off.

use firstorder_board_domain::{Attempt, Card, Declared, Given, Setter, decide, evolve};
use serde_json::{Value, json};
use wire::Code;
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{Command, Create, Pause, Resume, Tag, TagAdded, TagRemoved, Untag};
use wire::log::Event;
use wire::policy::{Hold, Stops};

use crate::fixtures::{
    a_bug, ada, at, bug, code_of, declared, engineer, entry, given, grace, id, now, pausable,
    person, turn,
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
    let line = entry(9, &engineer(), at("2026-12-19T11:00:00Z"), event);
    evolve(Some(bug().0), &line).unwrap()
}

/// Returns what `command` by `caller` writes on `card`, by the facts `given`, or the code of its refusal.
fn met(card: &Card, command: &Command, caller: &Caller, given: &Given) -> Result<Vec<Event>, Code> {
    decide(Some(card), command, caller, given, now())
        .map(|lines| lines.into_iter().map(|line| line.event).collect())
        .map_err(|refusal| code_of(&refusal))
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

/// A pause of a card that is paused already writes nothing, and is told of the pause that stands: since when, by whom, and why, where that was said.
///
/// Scenario: ada paused the bug at eleven, with a reason, and with none; grace pauses each at noon, with a reason of her own.
///
/// Expected behavior:
/// - each is refused `already_paused`, whose `details` give eleven as `since` and ada as `by`;
/// - they give ada's `reason` where she gave one, and no `reason` where she gave none.
#[test]
fn a_second_pause_writes_nothing_and_is_told_of_the_first() {
    let again = |reason| {
        let grace = person(grace(), PersonRole::Engineer);
        let (card, second) = (after(&added(reason)), pause(Some("It is mine.")));
        let refused = decide(Some(&card), &second, &grace, &pausable(), now()).unwrap_err();
        let details: Value = json!(refused)["details"].clone();
        (code_of(&refused), details)
    };
    let since = "2026-12-19T11:00:00Z";

    assert_eq!(
        again(Some("The brief is wrong.")),
        (
            Code::AlreadyPaused,
            json!({ "since": since, "by": ada(), "reason": "The brief is wrong." })
        )
    );
    assert_eq!(
        again(None),
        (Code::AlreadyPaused, json!({ "since": since, "by": ada() }))
    );
}

/// No command but `pause` puts `paused` on a card, and none but `resume` takes it off, whoever sends it and whatever the policy says of the tag; so an actor whom the tag's `set_by` names gains nothing by it.
///
/// Scenario: the policy declares `paused`, which an extension and builds set, and then declares it not at all. An engineer, their laptop, a build's turn and that extension each tag the bug `paused`, untag it from the bug that carries it, and create a card with it, but for the build, which creates none. The extension and the laptop pause the bug, and resume the paused one.
///
/// Expected behavior:
/// - each tag, untag and create is refused `reserved_tag`, under both policies;
/// - the extension's pause and resume are refused `not_yours`, and the laptop's `person_only`.
#[test]
fn paused_is_put_on_and_taken_off_by_no_other_command() {
    let mut declaring = pausable();
    let setters = vec![Setter::Actor(id(60)), Setter::Kind(Kind::Build)];
    for paused in declaring.tags.values_mut() {
        paused.setters.clone_from(&setters);
    }
    let (extension, laptop) = (
        Caller::Extension { actor: id(60) },
        Caller::Laptop {
            actor: ada(),
            role: PersonRole::Engineer,
        },
    );
    let (bug, paused) = (bug().0, after(&added(None)));
    let tag = || "paused".parse().unwrap();
    let create = Command::Create(Create {
        tags: vec![tag()],
        ..a_bug()
    });

    for given in [&declaring, &given()] {
        let build = turn(Kind::Build, Attempt::Live);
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
    for (caller, code) in [(&extension, Code::NotYours), (&laptop, Code::PersonOnly)] {
        let to_pause = met(&bug, &pause(None), caller, &declaring);
        let to_resume = met(&paused, &resume(None), caller, &declaring);
        assert_eq!([to_pause, to_resume], [Err(code), Err(code)], "{caller:?}");
    }
}

/// A resume lifts the tag whoever put it on the card and however, and a pause gives effect to a tag that was put on plain, which holds nothing.
///
/// Scenario: the bug carries `paused` as a `tag` of an engineer's put it there, in effect, and as one put it there plain, while no policy declared it; an engineer pauses and resumes each, and the bug that carries no such tag.
///
/// Expected behavior:
/// - the one in effect is refused a second pause, `already_paused`, and a resume removes the tag;
/// - the plain one is paused, by a `tag.added` that is not plain, and a resume removes the tag;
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
