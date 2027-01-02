// SPDX-License-Identifier: Apache-2.0
//! The published language: the shapes that leave the program, and the schemas by which other languages read them.
//!
//! The types here, and the table of the endpoints, are the source. The files that [`generated`] lists are written from them, and every other language's types are written from those files. This crate imports nothing of the workspace, so that whatever speaks the language needs nothing else of the program.

pub mod access;
pub mod board;
mod cases;
mod description;
mod envelope;
pub mod flow;
mod generated;
mod map;
mod next;
mod open;
pub mod policy;
mod refusal;
mod sample;
mod time;

/// The log's shapes: an entry, one line of the log; the one sum of its events, each case the payload of the context that states it; and a line of the feed, an entry as its reader may see it or the end of a page. The module stands above the contexts' modules: it reads the board's, the flow's and access's, and none of them reads it. Its files stand in `src/log/`, and it has no file of its own, since this folder holds as many files as a folder may.
pub mod log {
    mod entry;
    mod event;
    mod feed;

    pub use entry::Entry;
    pub use event::Event;
    pub use feed::{FeedAnswer, FeedEnd, FeedItem, FeedLine, FeedPage, FeedWhy};
}

/// The page that a list is answered in, whatever it lists. Its file stands in `src/list/`, and it has no file of its own, as the log has none.
mod list {
    mod page;

    pub use page::Page;
}

/// Landing's shapes: a pull as the forge was read; a pull as found, or the failure (of the forge) that says why it was not found, which `dev read` answers; what guards a repository, which `dev guards` answers; a delivery (of the forge) as the inbox holds it, and what the forge is answered of one; and the names that they are written in.
///
/// The forge is the service that holds the repositories and their pull requests. What it says of a pull is read into these types where landing reads it, so that nothing further in speaks the forge's own words. Each word is stated on landing's page, `docs/spec/landing.md`. A schema is written of the one that a line of the log carries, the commit that `pull.merged` names, of what `dev read` and `dev guards` each answer, of a delivery as the inbox holds it, and of what the forge is answered of one. None is written of a pull as read: no line of the log carries one, and the one answer that does is a `dev cases` answer, whose `ok` is the case's own words. Its files stand in `src/landing/`, and it has no file of its own, as the log has none.
pub mod landing {
    mod delivery;
    mod found;
    mod guards;
    mod names;
    mod read;

    pub use delivery::{DeliveryAnswer, DeliveryArrival, DeliveryOutcome};
    pub use found::{ForgeAnswer, ForgeAnswers, ForgeFailure, PullFound, PullState};
    pub use guards::{GuardLine, Guards, RepositoryGuards};
    pub use names::{
        BranchName, Commit, EventName, FilePath, Login, PullNumber, PullRef, RepositoryName,
        RepositoryNumber, StatusBeginning, StatusName,
    };
    pub use read::{
        Account, Dismissal, FileEdit, OpenPull, PullFile, PullFiles, PullRead, Review, Rights,
        StatusRun, StatusState, Thread, Was,
    };
}

/// The endpoints that `serve` answers: the table that declares each once, with its method, its path, what a caller needs to call it, which credentials open it, the word that its answer goes by, and the shapes that it reads and answers, and the name of the cookie by which a browser shows its sign-in; and, of the cards', where a router mounts each, the headers that it reads, the name that a command's query may hold, and the most bytes of body that it reads, with the commands that it takes, read from the one list of them; where a router mounts the read by which a caller is told who they are, the one path that a credential opens and that names no organisation; where a router mounts the list of the open cards, the names that its query may hold, and how a holder is written there; where a router mounts the list of the asks that wait for a person; where a router mounts the read of the feed, the names that its query may hold and the media type of its lines; where a router mounts the read of an organisation's settings; where one mounts the two reads of its boards, a page of them and one, the two of its tags and the two of its repositories; where one mounts the read of its whole policy, with its row, whose permissions the board asks each by itself; where one mounts the read of how the organisation stands; where one mounts the list of its tokens and the end of one; where one mounts the making of a pool, with the header by which a request says that it makes an object, and the one value that it takes; what each read that lists a collection shares, the name of the query that says how many objects a page holds and the most bytes of an answer; where one mounts each of the four calls of a pool's runner (of a pool), with the longest id that a runner may give itself; where one mounts each endpoint of a turn host; and where one mounts the endpoint that a forge sends its deliveries to, with its row and the most bytes of one's body. Their files stand in `src/endpoints/`, and it has no file of its own, as the log has none.
pub mod endpoints {
    /// Those that access answers.
    mod access {
        pub(super) mod caller;
        pub(super) mod tokens;
    }
    mod asked;
    mod boards;
    mod cards;
    mod deliveries;
    mod feed;
    mod pages;
    mod policy;
    mod pools;
    mod repositories;
    mod settings;
    mod state;
    mod table;
    mod tags;
    mod turns;

    pub use access::caller::CALLER_AT;
    pub use access::tokens::{TOKEN_AT, TOKENS_AT};
    pub use asked::ASKS_AT;
    pub use boards::{BOARD_AT, BOARDS_AT};
    pub use cards::listed::{
        CARDS_AT, OF_BOARD, OF_HOLDER, OF_OWNER, OF_ROLE, OF_TAG, OF_TYPE, holder, written_holder,
    };
    pub use cards::{
        CARD, CARD_AT, COMMAND, COMMAND_AT, CREATE, CREATE_AT, EXPECT, KEY, LIMIT, TOKEN, WHY,
        WHY_AT, commands, read, revision,
    };
    pub use deliveries::{DELIVERY, DELIVERY_AT, DELIVERY_LIMIT};
    pub use feed::{AFTER, FEED, FEED_AT, OF_CARD, after};
    pub use pages::{LONGEST_ANSWER, PAGE_LIMIT, number, page_limit};
    pub use policy::{POLICY_AT, WHOLE_POLICY};
    pub use pools::POOL_AT;
    pub use pools::runners::{CLAIM_AT, LONGEST_RUNNER, REGISTER_AT, RETIRE_AT, RETURN_AT};
    pub use repositories::{REPOSITORIES_AT, REPOSITORY_AT};
    pub use settings::{SETTINGS, SETTINGS_AT};
    pub use state::STATE_AT;
    pub use table::{
        ABSENT, Address, Answers, Asks, Credential, Endpoint, IF_NONE_MATCH, LINES, Method, Query,
        REFUSED, SIGN_IN_COOKIE, SIGN_IN_COOKIE_HERE, Shape, Takes, declared,
    };
    pub use tags::{TAG_AT, TAGS_AT};
    pub use turns::{END_AT, REPORT_AT, TURN_CARD_AT, TURN_COMMAND_AT};
}

/// The shape that every object has, whatever its collection: its id, its etag, its generation, who manages it, its spec, the defaults in force beside the spec, and its status; a client's write of one, how it is judged and what it is answered; the collections, a board as an object, an organisation's settings as one, a tag as one, whose spec is the policy's own `Tag`, a repository as one, and a pool as one; and what each field of an object states before its contract is written. Their files stand in `src/object/`, and it has no file of its own, as the log has none.
pub mod object {
    mod board;
    mod fields;
    mod pool;
    mod repository;
    mod settings;
    mod shape;
    mod tag;
    mod write;

    pub use board::BoardSpec;
    pub use fields::unstated;
    pub use pool::{PoolSlots, PoolSpec, PoolToken};
    pub use repository::RepositorySpec;
    pub use settings::SettingsSpec;
    pub use shape::{
        Condition, Etag, Generation, Holds, Id, InForce, ManagedBy, Manager, ManagerId, Object,
        Source, Status,
    };
    pub use write::{Expect, Write, Written, judged};

    pub(crate) use shape::{Ending, slug};
}

/// What is wrong with what a judge refused, said one way by every judge that finds every problem before it answers: a problem, where it is, the one refusal that says them all, whose `details` are the problems, and the capital that opens a problem's sentence. Its files stand in `src/problem/`, and it has no file of its own, as the log has none.
mod problem {
    mod location;
    mod problems;
    mod sentence;

    pub use location::Location;
    pub use problems::{Problem, Problems};
    pub use sentence::capital;
}

/// What `serve`, `up`, `smoke` and `pool run` say before their answer, what each of them and `doctor` answers, what `/readyz` answers of the program, and the credentials file that `up` and `org create` each write a token to, with the organisation that a token names, and the text of an attempt's token. Their files stand in `src/serve/`, and it has no file of its own, as the log has none.
mod serve {
    mod credentials;
    mod doctor;
    mod ran;
    mod ready;
    mod saying;
    mod served;
    mod smoke;
    mod up;

    pub use credentials::{AttemptText, Credentials, CredentialsFile, organisation_of};
    pub use doctor::{Doctor, DoctorCheck, DoctorLine, LineLevel};
    pub use ran::{PoolRan, RunnerEnd};
    pub use ready::Readiness;
    pub use saying::{OpenAt, Saying, Whom};
    pub use served::Served;
    pub use smoke::{Smoke, Step, Unfinished, Walked};
    pub use up::Up;
}

/// How the command line tells its commands: a command's effect and its level, one command whole, and the listing that the bare program, a group (of commands) alone and a search answer; and what is answered of a skill, the page by which the program teaches them to an agent, shown and installed. Their files stand in `src/tree/`, and it has no file of its own, as the log has none.
mod tree {
    mod effect;
    mod level;
    mod listing;
    mod skill;
    mod whole;

    pub use effect::Effect;
    pub use level::Level;
    pub use listing::{Listed, Listing};
    pub use skill::{SkillInstalled, SkillShown};
    pub use whole::{CommandEither, CommandFlag, CommandPlace, CommandWhole};
}

pub use cases::{CaseAnswer, CaseAnswers, Outcome, Raised};
pub use description::Description;
pub use envelope::{Answered, Envelope, Refused};
pub use generated::{Generated, generated};
pub use list::Page;
pub use map::{Context, Layer, Row};
pub use next::{NextAction, Param, Scalar};
pub use open::{Grows, Open};
pub use problem::{Location, Problem, Problems, capital};
pub use refusal::{CONSULT_STANDS, Class, Code, NO_CONSULT_STANDS, Refusal};
pub use sample::Sample;
pub use serve::{
    AttemptText, Credentials, CredentialsFile, Doctor, DoctorCheck, DoctorLine, LineLevel, OpenAt,
    PoolRan, Readiness, RunnerEnd, Saying, Served, Smoke, Step, Unfinished, Up, Walked, Whom,
    organisation_of,
};
pub use time::Time;
pub use tree::{
    CommandEither, CommandFlag, CommandPlace, CommandWhole, Effect, Level, Listed, Listing,
    SkillInstalled, SkillShown,
};
