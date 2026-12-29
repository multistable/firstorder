// SPDX-License-Identifier: Apache-2.0
//! `card ask`: an ask put on a card, to whom the line names, under the run's key, expecting the card's revision where it is given, as the server answers it.

use client::Read;
use serde_json::Value;
use wire::board::{
    Ask, AskDefault, AskId, AskKind, AskOption, Committed, Need, OptionKey, Seconds,
};
use wire::{Effect, Envelope, Level};

use crate::Refused;
use crate::answers::{Answer, Program};
use crate::card::{
    ADDRESSED, EXPECTED, Made, Sending, Unsent, addressee, chosen, names, objects, private,
    refusing,
};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Place, Places, Unread, Written};

/// An ask put on a card, on the server. Nothing takes it off it whole: an ask withdrawn stands on the card as withdrawn.
pub(crate) const CARD_ASK: Command = Command {
    words: "card ask",
    says: "Ask a person on the card named after these words, by its id or the card's key: put the question of `--question`, an ask of the kind of `--kind`, to whom `--to` names, and to them alone with `--private`, for what `--need` says is needed; offer the options of `--options` where it is given, a JSON list of objects of a `key` and a `text`, recommend the one whose key is that of `--recommend`, and give as its default, for when no one answers within the seconds of `--after-seconds` after it was shown, the one whose key is that of `--default`; say with `--reversible` that what its answer decides can be undone, and with `--blocking` that the card waits on it; expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the ask wrote.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &[
        "card ask ABC-1 --kind question --to reporter --need missing_context --question 'Which browser?'",
        "card ask ABC-1 --kind question --to engineer --need product_decision --question 'Keep the column?' --options '[{\"key\":\"keep\",\"text\":\"Keep it\"},{\"key\":\"drop\",\"text\":\"Drop it\"}]' --recommend keep",
    ],
    given: "and one card with `--kind`, `--to`, `--need` and `--question`",
    form: Form {
        places: Places::These(&[Place::any("card")]),
        flags: &[
            Flag::one_of("--kind", KIND).required(),
            ADDRESSED.required(),
            Flag::alone("--private"),
            Flag::one_of("--need", NEED).required(),
            Flag::valued("--question").withheld().required(),
            Flag::valued("--options").withheld(),
            Flag::valued("--recommend"),
            Flag::valued("--default").together_with("--after-seconds"),
            Flag::written("--after-seconds", WAIT).together_with("--default"),
            Flag::alone("--reversible"),
            Flag::alone("--blocking"),
            EXPECTED,
            Flag::valued("--key"),
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// What sort of question an ask may be.
const KIND: Choice = Choice {
    valid: || names(&KINDS),
};

/// Each kind of ask of the published language, which gives no list of them, so that a test holds this one to the kinds that its contract publishes.
const KINDS: [AskKind; 4] = [
    AskKind::Question,
    AskKind::Acceptance,
    AskKind::Signoff,
    AskKind::Trial,
];

/// What an ask may say is needed.
const NEED: Choice = Choice {
    valid: || names(&NEEDS),
};

/// Each need of the published language, held as [`KINDS`] is.
const NEEDS: [Need; 6] = [
    Need::ProductDecision,
    Need::MissingContext,
    Need::MissingAccess,
    Need::Friction,
    Need::Governance,
    Need::Findable,
];

/// A wait in seconds, as a word of a line, which [`seconds`] reads.
const WAIT: Written = Written {
    how: "a whole number from 1 to 4294967295",
    reads: |word| seconds(word).is_some(),
    found: None,
};

/// Returns the wait that `word` names in decimal digits alone, as a revision is read, so that neither a sign nor a space is; none where it names none.
fn seconds(word: &str) -> Option<Seconds> {
    Some(word)
        .filter(|word| word.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|word| word.parse().ok())
        .map(Seconds::new)
}

/// Answers `card ask` with what its form read of the words after its own, the card, `--kind`, `--to`, `--need` and `--question`, then each other flag where it is given: what the ask wrote, or the refusal whole. The ask's id is made from the run's key, so the same line sent again under the key that it printed is the same command.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Read<Committed>> {
    let sending = Sending {
        entry: &CARD_ASK,
        given,
    };
    sending.sent(program, |key| {
        let ask = client::ask(key);
        Ok(Made {
            command: wire::board::Command::Ask(put(given, ask)?),
            ids: vec![("ask", Value::from(ask.to_string()))],
        })
    })
}

/// Returns the ask that `given` puts, under the id `ask`. Whether it is private, can be undone or holds its card up is absent where the line leaves out the flag that says so.
///
/// # Errors
///
/// Why the form does not take a value, which the program said before the leaf ran; and the refusal of private words for everyone, of options that do not read, and of an empty key of an option, each with what to do about it.
fn put(given: &Given<'_>, ask: AskId) -> Result<Ask, Unsent> {
    let value = |flag| given.value(flag).ok_or(Unread::Missing(flag));
    let said = |flag| given.alone.contains(flag).then_some(true);
    let to = addressee(value(ADDRESSED.name)?)?;
    let recommend = given.value("--recommend").map(|word| {
        option_named(
            word,
            "Give `--recommend` the key of an option of `--options`, or leave it out.",
        )
    });
    Ok(Ask {
        ask,
        kind: chosen(&KINDS, "--kind", value("--kind")?)?,
        to,
        private: private(&CARD_ASK, given, Some(to))?,
        question: value("--question")?.to_owned(),
        options: options(given)?,
        recommend: recommend.transpose()?,
        default: default(given)?,
        reversible: said("--reversible"),
        blocking: said("--blocking"),
        need: chosen(&NEEDS, "--need", value("--need")?)?,
    })
}

/// Returns the options that `given` offers by `--options`, as the published language writes them; none where it leaves the flag out, since words then answer the ask.
///
/// # Errors
///
/// `usage`, with what to do about it, where the value is no such list. It says nothing of the value, which may hold a card's words.
fn options(given: &Given<'_>) -> Result<Vec<AskOption>, Box<Refused>> {
    let Some(list) = given.value("--options") else {
        return Ok(Vec::new());
    };
    let options: Option<Vec<AskOption>> = objects(list).and_then(|options| {
        let options = options.into_iter().map(Value::Object);
        options
            .map(|option| serde_json::from_value(option).ok())
            .collect()
    });
    options.ok_or_else(|| {
        Refused::usage(
            "This line gives `--options` a value that is no JSON list of the options of an ask.",
            "Give `card ask` `--options` a JSON list with an object for each option, its `key`, which is not empty, and its `text`, as `[{\"key\":\"keep\",\"text\":\"Keep it\"}]`, in one word of the line; or leave `--options` out, so that words answer the ask.",
        )
        .told([("argument", Value::from("--options"))])
    })
}

/// Returns the default that `given` gives the ask, the option and its wait, which the form takes together or not at all.
///
/// # Errors
///
/// Why the form does not take one without the other, or a wait that is none, which the program said before the leaf ran; and the refusal of an empty key.
fn default(given: &Given<'_>) -> Result<Option<AskDefault>, Unsent> {
    let (option, wait) = match (given.value("--default"), given.value("--after-seconds")) {
        (None, None) => return Ok(None),
        (Some(option), Some(wait)) => (option, wait),
        (Some(_), None) => return Err(Unread::Apart("--default", "--after-seconds").into()),
        (None, Some(_)) => return Err(Unread::Apart("--after-seconds", "--default").into()),
    };
    Ok(Some(AskDefault {
        option: option_named(
            option,
            "Give `--default` the key of an option of `--options`, or leave out both it and `--after-seconds`.",
        )?,
        after_seconds: seconds(wait).ok_or_else(|| WAIT.unread("--after-seconds"))?,
    }))
}

/// Returns the key of an option that `word` gives, as the board reads one.
///
/// # Errors
///
/// The refusal of an empty key, `bad_ref`, with `fix`.
fn option_named(word: &str, fix: &'static str) -> Result<OptionKey, Box<Refused>> {
    word.parse().map_err(refusing(fix))
}
