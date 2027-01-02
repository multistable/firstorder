// SPDX-License-Identifier: Apache-2.0
//! Every command that the program takes, as data: the one list that its answers, its listings, what it takes and the census of its tests read. A command is one entry that the list names and its leaf's file, which answers it from what its form read; where an entry stands, `.agents/skills/writing-clis/references/a-command.md` says. Its group (of commands) is read from its words.

use std::collections::BTreeMap;
use std::io::{self, BufRead};

use client::quoted;
use serde_json::{Map, Value, json};
use wire::landing::PullRef;
use wire::{Effect, Level, NextAction, Param, Saying};

use crate::answers::{Answer, PROGRAM, Program, misread, search};
use crate::asked::{list::ASK_LIST, show::ASK_SHOW};
use crate::automation::create::AUTOMATION_CREATE;
use crate::database::DATABASE_LOGIN;
use crate::feed::page::FEED;
use crate::org::{
    create::ORG_CREATE, invite::ORG_INVITE, list::ORG_LIST, migrate::MIGRATE, state::show::ORG_SHOW,
};
use crate::permission::PERMISSION_LIST;
use crate::policy::show::POLICY_SHOW;
use crate::pool::run::POOL_RUN;
use crate::read::guards::DEV_GUARDS;
use crate::repository::{get::REPOSITORY_GET, list::REPOSITORY_LIST};
use crate::serve::ListenFlag;
use crate::serving::{doctor::DOCTOR, smoke::SMOKE, up::UP};
use crate::skill::{install::SKILL_INSTALL, show::SKILL_SHOW};
use crate::token::{end::TOKEN_END, list::TOKEN_LIST};
use crate::words::{Flag, Form, Given, Place, Places, Takes, Values, Written};
use crate::{card, cases, describe, policy, read, replay, serve};

/// How a command is run: with the parts of the program, what its form read of the words after its own, the program's input and what writes a line that it says before its answer, it answers one line and the status to exit with. Only a command that goes on, `serve`, `up`, `smoke` or `pool run`, says before it answers; the sayer answers whether the line went out.
pub(crate) type Run = fn(
    &Program<'_>,
    &Given<'_>,
    &mut dyn BufRead,
    &mut dyn FnMut(&Saying) -> bool,
) -> io::Result<Answer>;

/// A command: what a caller types and reads of it, and its leaf, which answers from what the command's form read of the words after its own.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    /// The words that a caller types after the program's name, parted by a space.
    pub words: &'static str,
    /// What running it does, in one sentence.
    pub says: &'static str,
    /// What it does to what it reaches.
    pub effect: Effect,
    /// Whether what it does can be undone: true of a command that reads, which changes nothing. No command of the list puts back whole what another wrote, so each one that writes or destroys says false; and the first command that does put another's change back changes the census with it.
    pub reversible: bool,
    /// Whether it reaches outside the program's own: a system that another runs, as the forge, or a person. The program's own server, database and files are not outside.
    pub external: bool,
    /// Who meets it first: the program and each group (of commands) list it among those of its level, the lowest level first.
    pub level: Level,
    /// One to three lines that run it, each the words that a caller types after the program's name, as a caller would type them: the census holds each to be a line of this command that the program takes.
    pub examples: &'static [&'static str],
    /// What it takes after its words, as the fix of a line that its form does not take says it, after the command's words: each word by place by what it names, each flag that a line must give and each flag of its either, or that it takes nothing, which the tests of this file hold to its form.
    pub(crate) given: &'static str,
    /// What it takes after its words, as the one reader of words reads them: the program takes a line that the form takes, and refuses any other before the command runs.
    pub(crate) form: Form,
    /// Its run.
    pub(crate) run: Run,
}

impl Command {
    /// Returns the line that runs this command, the program's name and then its words, with nothing after them: the one way that its answer names it and a next action begins it.
    pub(crate) fn line(&self) -> String {
        format!("{PROGRAM} {}", self.words)
    }

    /// Returns the line that runs this command with `words` after its own, in their order, each one word of a shell: the one way that a next action is made of an entry and of words that the program holds. The line that its caller typed is run again by [`again`](Self::again), and a placeholder is added after what this returns, since a shell's quotes would hide it.
    pub(crate) fn with(&self, words: &[impl AsRef<str>]) -> String {
        words.iter().fold(self.line(), |line, word| {
            format!("{line} {}", quoted(word.as_ref()))
        })
    }

    /// Returns the arguments that a line gave this command, `given`, as its answer prints them, each under its name and as it was typed, but one that the form withholds, or that is not written as the form holds it to be: a word by place under the name of its place, and the words of a place that is repeated as a list under that name in the plural, but a command's words as one text; a flag's value under the flag's name, and `true` for one that stands alone; and the one given of an either under the either's name, as the `form` that the flag names and its `locator`, as the published language writes a link's target. It reads the form, so that no leaf lists what it was given, and none leaves an argument out.
    pub(crate) fn args(&self, given: &Given<'_>) -> Map<String, Value> {
        let mut args = Map::new();
        match self.form.places {
            Places::These(places) => {
                for (place, word) in places.iter().zip(&given.places) {
                    if place.values.says_back(word) {
                        args.insert(place.name.to_owned(), Value::from(*word));
                    }
                }
            }
            Places::OneOrMore(place) => {
                let mut words = given.places.iter();
                if words.all(|word| place.values.says_back(word)) {
                    let words = Value::from(given.places.clone());
                    args.insert(several(place.name), words);
                }
            }
            Places::Command(place, _) => {
                if !given.places.is_empty() {
                    args.insert(place.name.to_owned(), given.places.join(" ").into());
                }
            }
        }
        for flag in self.form.flags {
            match flag.takes {
                Takes::Nothing => {
                    if given.alone.contains(flag.name) {
                        args.insert(flag.printed(), Value::from(true));
                    }
                }
                Takes::Value(values) => {
                    let value = given.value(flag.name);
                    let value = value.filter(|value| values.says_back(value));
                    let Some(value) = value else {
                        continue;
                    };
                    let either = self.form.either;
                    let either =
                        either.filter(|either| [either.one, either.other].contains(&flag.name));
                    match either {
                        Some(either) => {
                            let chosen = json!({"form": flag.printed(), "locator": value});
                            args.insert(either.name.to_owned(), chosen);
                        }
                        None => {
                            args.insert(flag.printed(), Value::from(value));
                        }
                    }
                }
            }
        }
        args
    }

    /// Returns the line of this command that gave `given`, to be run again: its words by place, then each flag that it gave, in the order of the form, as they were typed, each one word of a shell. A value that the form withholds has a placeholder in its place, under the name that its argument has, which the caller fills with what it gave; and each of a flag that it gave again, one under that name and its number among them.
    pub(crate) fn again(&self, given: &Given<'_>) -> NextAction {
        let mut line = self.line();
        let mut params = BTreeMap::new();
        let mut written = |name: String, values: Values, value: &str| {
            if !values.withheld() {
                return quoted(value);
            }
            let placeholder = format!("<{name}>");
            let param = Param {
                description: Some(format!("The {name} that was given before.")),
                ..Param::default()
            };
            params.insert(name, param);
            placeholder
        };
        let places = match self.form.places {
            Places::These(places) => places.to_vec(),
            Places::OneOrMore(place) | Places::Command(place, _) => {
                vec![place; given.places.len()]
            }
        };
        for (place, word) in places.iter().zip(&given.places) {
            let word = written(place.name.to_owned(), place.values, word);
            line = format!("{line} {word}");
        }
        for flag in self.form.flags {
            match flag.takes {
                Takes::Nothing => {
                    if given.alone.contains(flag.name) {
                        line = format!("{line} {}", flag.name);
                    }
                }
                Takes::Value(values) => {
                    if let Some(value) = given.value(flag.name) {
                        let value = written(flag.printed(), values, value);
                        line = format!("{line} {} {value}", flag.name);
                    }
                    for (n, value) in (1..).zip(given.values(flag.name)) {
                        let name = format!("{}_{n}", flag.printed());
                        let value = written(name, values, value);
                        line = format!("{line} {} {value}", flag.name);
                    }
                }
            }
        }
        NextAction {
            params: (!params.is_empty()).then_some(params),
            ..NextAction::literal(&line, self.says)
        }
    }
}

/// Returns the name under which an answer lists several of what `name` names: `pulls` of `pull`, and `repositories` of `repository`.
pub(crate) fn several(name: &str) -> String {
    name.strip_suffix('y')
        .map_or_else(|| format!("{name}s"), |stem| format!("{stem}ies"))
}

/// Every command, in the order in which they are told. No two commands' words open one another, by whole words, so that a line names one command at most.
pub const COMMANDS: &[Command] = &[
    DESCRIBE,
    SEARCH,
    DEV_CASES,
    DEV_READ,
    DEV_GUARDS,
    DEV_REPLAY,
    MIGRATE,
    ORG_CREATE,
    ORG_INVITE,
    ORG_LIST,
    ORG_SHOW,
    AUTOMATION_CREATE,
    TOKEN_LIST,
    TOKEN_END,
    PERMISSION_LIST,
    POLICY_CHECK,
    POLICY_SHOW,
    REPOSITORY_LIST,
    REPOSITORY_GET,
    SKILL_SHOW,
    SKILL_INSTALL,
    SERVE,
    UP,
    POOL_RUN,
    DOCTOR,
    SMOKE,
    FEED,
    card::create::CARD_CREATE,
    card::show::CARD_SHOW,
    card::listing::list::CARD_LIST,
    card::waiting::why::CARD_WHY,
    card::moves::CARD_MOVE,
    card::marks::link::CARD_LINK,
    card::edit::CARD_EDIT,
    card::comment::CARD_COMMENT,
    card::edit_comment::CARD_EDIT_COMMENT,
    card::withdraw_comment::CARD_WITHDRAW_COMMENT,
    card::take::CARD_TAKE,
    card::hand_back::CARD_HAND_BACK,
    card::assign::CARD_ASSIGN,
    card::close::CARD_CLOSE,
    card::reopen::CARD_REOPEN,
    card::split::CARD_SPLIT,
    card::marks::tag::CARD_TAG,
    card::marks::untag::CARD_UNTAG,
    card::marks::pause::CARD_PAUSE,
    card::marks::resume::CARD_RESUME,
    card::marks::unlink::CARD_UNLINK,
    card::marks::note::CARD_NOTE,
    card::evidence::check::CARD_CHECK,
    card::evidence::waive::CARD_WAIVE,
    card::evidence::proof::CARD_PROOF,
    card::turns::consult::CARD_CONSULT,
    card::turns::handover::CARD_HANDOVER,
    card::asks::ask::CARD_ASK,
    card::asks::withdraw_ask::CARD_WITHDRAW_ASK,
    card::asks::answer::CARD_ANSWER,
    ASK_LIST,
    ASK_SHOW,
];

/// The program, described; or one command, whole.
pub(crate) const DESCRIBE: Command = Command {
    words: "describe",
    says: "Say what the program is, and the parts that it is made of; or, with a command's words after it, say that command whole.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["describe", "describe card show"],
    given: "and at most the words of one command",
    form: Form {
        places: Places::Command(Place::any("command"), |words| {
            describe::asked(words).map(|_| ())
        }),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| match describe::asked(&given.places) {
        Ok(command) => Answer::of(&describe::answer(
            program.version,
            COMMANDS,
            command.as_ref(),
        )),
        Err(unread) => Answer::of(&misread::<()>(&DESCRIBE, &unread)),
    },
};

/// The commands that fit what a caller wants to do, found by it.
pub(crate) const SEARCH: Command = Command {
    words: "search",
    says: "Find the commands that fit what you want to do, said in your own words, and list the best first, twelve at most.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Zero,
    examples: &["search \"policy\""],
    given: "and one intent, between quotes where it holds a space",
    form: Form {
        places: Places::These(&[Place::any("intent")]),
        flags: &[],
        either: None,
    },
    run: |_, given, _, _| Answer::of(&search::answer(given)),
};

/// The recorded cases, answered by the program's own rules.
pub(crate) const DEV_CASES: Command = Command {
    words: "dev cases",
    says: "Answer each recorded case of standard input, one a line, by the rule that it names, and give the answers in their order; refuse all where one line cannot be answered.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Three,
    examples: &["dev cases"],
    given: "and nothing after it",
    form: Form::NOTHING,
    run: |program, _, input, _| Answer::of(&cases::answer(program.rules, input)?),
};

/// A pull, written as the published language reads one, so that what the form holds a word to and what `dev read` reads cannot disagree.
pub(crate) const PULL: Written = Written {
    how: "owner/name#number",
    reads: |word| word.parse::<PullRef>().is_ok(),
    found: None,
};

/// The pulls named, as the forge holds them.
pub(crate) const DEV_READ: Command = Command {
    words: "dev read",
    says: "Ask the forge once for each pull named after these words, as `owner/name#number`, and for none after it refuses the token, says that it is limited, does not answer or answers in a form that cannot be read, and give each as found, or why it was not found, in the order named; the token in `FIRSTORDER_FORGE_TOKEN`, where it is set, says who asks.",
    effect: Effect::Reads,
    reversible: true,
    external: true,
    level: Level::Three,
    examples: &[
        "dev read example/widgets#12",
        "dev read example/widgets#12 example/widgets#13",
    ],
    given: "and one or more pulls written `owner/name#number`",
    form: Form {
        places: Places::OneOrMore(Place::written("pull", PULL)),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&read::answer(program.dev_read, given)),
};

/// The log of each organisation replayed and held to its chain, and each card's fold compared with the card as kept. The host's replay names it by its words.
pub const DEV_REPLAY: Command = Command {
    words: "dev replay",
    says: "Fold every card of every organisation from its lines, on the database that `--database` or `FIRSTORDER_DATABASE` names, and compare each with the card as kept, and hold each organisation's log to its chain, each line to its own digest and to the line before it, writing nothing; say how many organisations and lines it read, how many cards it folded and how many hold a line of a newer program, or refuse naming, with its organisation, each card as kept that differs, each log whose chain is broken, by the first line where it is, and each line that does not read. It holds the log's head to the number of its last line too, and does not find a log that was written again from some line on, nor an end that was taken away with the head moved. With `--database-login token` it logs in there by a token in the place of a password, which it signs with the identity that the cloud gives its workload.",
    effect: Effect::Reads,
    reversible: true,
    external: true,
    level: Level::Three,
    examples: &[
        "dev replay",
        "dev replay --database postgresql://db.example/firstorder",
    ],
    given: "and at most `--database` with its address and `--database-login` with `token`",
    form: Form {
        places: Places::These(&[]),
        flags: &[Flag::valued("--database").withheld(), DATABASE_LOGIN],
        either: None,
    },
    run: |program, given, _, _| {
        Answer::of(&replay::answer(program.dev_replay, program.database, given))
    },
};

/// The policy in a folder, read and judged. Its level is `org create`'s, which offers it where the policy that it is given does not hold.
pub(crate) const POLICY_CHECK: Command = Command {
    words: "policy check",
    says: "Read the policy in the folder named after these words, and refuse it with each problem that keeps it from holding, or say the files that it read; it is given no card, so it lists none.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Three,
    examples: &["policy check policy"],
    given: "and one folder",
    form: Form {
        places: Places::These(&[Place::path("folder")]),
        flags: &[],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&policy::answer(program.judgements, given)),
};

/// One of the program's two parts, the front, which serves the API, or the engine, run until a signal stops it. It is published so that the host's server can name it by its words, as the host's replay names `dev replay`. Those who run a deployment meet it first; one person on one machine has `up`, which runs both parts.
pub const SERVE: Command = Command {
    words: "serve",
    says: "Run one of the program's two parts on the database that `--database` or `FIRSTORDER_DATABASE` names, as the database role that the address logs in as: with `--part front` the front, which serves the API for each organisation that the database keeps, and signs the tokens that it hands to what runs an attempt by the private key in the file that `--signing-key` names, taking too those of the key whose public half is in the file that `--checking-key` names, and with `--part engine` the engine, which listens nowhere, and signs the work order of each attempt that it offers by the private key in the file that `--order-signing-key` names, which is never the front's; `up` runs both on one machine. The front speaks plain HTTP alone, and a client on another machine calls a server over TLS alone, so for such a client TLS is ended before the front, by a proxy or a cluster's way in. Given `--metrics`, the front listens at that address too, whose port is its own and not 0, and answers there `/metrics` alone, which says when the engine's lease runs out, the count of its beats that failed, one after another, and since when the card and the act owed outside that have been due longest are due; it asks no token, so where no chart guards the address it is open to all that reach it. Given `--delivery-secret`, the front takes the deliveries of the forge's app as well, each by its signature alone, which the forge makes with the secret in the file that the flag names: the secret is what that file holds, but for one end of a line after it; a front that is given none takes no delivery. Given `--issuer`, `--client` and `--public-address`, all three or none, the front signs people in from a browser: `--issuer` names the issuer that it sends them to, whose word it takes for who they are, `--client` gives the id by which that issuer knows this program, as a client with no secret, and `--public-address` the address at which their browsers reach it, to which the issuer sends them back; with none of the three no person signs in from a browser. Given `--pool-issuer`, once for each, the front takes that issuer's word for which program calls it as a pool's runner, where the pool is kept with that issuer, and asks no other; each other pool's runner calls by the pool's own token. Given `--app-secret` and `--app-client`, both or neither, the engine binds an installation of the forge's app to the organisation whose member consented to it, once the forge says that the installation is theirs, though no endpoint keeps a consent yet: `--app-client` gives the client id by which the forge knows the app, which is no secret, and `--app-secret` names the file of the secret that the forge gave it, which is what that file holds, but for one end of a line after it; with neither no installation is bound. It says on a line of its own, once it serves, where the front listens or that the engine beats, and on another each time the engine begins to stand by while another program's holds the lease, until a signal stops it, or the engine's loop ends, which is a fault, waiting 10 s at most for the requests that it is answering, and as long again for the engine's beat and calls in flight and the give-back of its lease, and its answer says the address that the front listened on, and none of the engine. A role that passes the program's row rule by, or whose waits for a lock or in an idle transaction have no limit, is refused before anything is served. A database that lacks one of this program's migrations is refused and left as it was, for `migrate` to bring to its tables, and one that keeps no organisation is served with none, for `org create` to make. A signal that comes while it starts ends it, with no line. With `--database-login token` it logs in to the database by a token in the place of a password, which it signs with the identity that the cloud gives its workload.",
    effect: Effect::Writes,
    reversible: false,
    external: true,
    level: Level::Three,
    examples: &[
        "serve --part front --signing-key signing-key.pem",
        "serve --part front --listen 127.0.0.1:0 --signing-key signing-key.pem --checking-key last-key.pub.pem --delivery-secret delivery-secret --issuer https://id.example --client firstorder --public-address https://firstorder.example --pool-issuer https://cluster.example",
        "serve --part engine --order-signing-key order-signing-key.pem --app-secret app-secret --app-client made-up-client-id --database postgresql://db.example/firstorder",
    ],
    given: "and `--part` with the part to run; beside `--part front`, `--signing-key` with the file of the key that signs, and at most `--checking-key` with that of one more, `--delivery-secret` with that of the secret of the forge's app, `--listen` and `--metrics`, each with its address, and `--issuer`, `--client` and `--public-address`, each with its value, or none of the three, and `--pool-issuer` with its value, once for each issuer of pools; beside `--part engine`, `--order-signing-key` with the file of the key that signs its work orders, and `--app-secret` with that of the client secret of the forge's app and `--app-client` with its client id, or neither; and at most `--database` with its own and `--database-login` with `token`",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            serve::PART,
            Flag::written(ListenFlag::REQUESTS.name, serve::ADDRESS)
                .not_with("--part", serve::ENGINE),
            Flag::written(ListenFlag::METRICS.name, serve::METRICS)
                .not_with("--part", serve::ENGINE),
            serve::SIGNING_KEY,
            serve::CHECKING_KEY,
            serve::DELIVERY_SECRET,
            serve::ORDER_SIGNING_KEY,
            serve::APP_SECRET,
            serve::APP_CLIENT,
            serve::ISSUER,
            serve::CLIENT,
            serve::PUBLIC_ADDRESS,
            serve::POOL_ISSUER,
            Flag::valued("--database").withheld(),
            DATABASE_LOGIN,
        ],
        either: None,
    },
    run: |program, given, _, say| {
        Answer::of(&serve::answer(program.database, program.serve, given, say))
    },
};

#[cfg(test)]
mod tests;
