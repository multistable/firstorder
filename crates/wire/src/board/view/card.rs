// SPDX-License-Identifier: Apache-2.0
//! The card view: a card as the endpoint `GET /v1/orgs/{org}/cards/{card}` answers it, folded from its lines; and the same as a turn is told it, with the people whom it names and the last of its lines.
//!
//! It holds all of the card but what a person, or a rule a person set, decided of it, which it shows as the gate that the card's board gives it: whether its work waits for a person's yes.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{
    ActorId, Addressee, AskId, AskPut, BoardId, CardCreated, CardId, CardKey, CardType, ChannelId,
    CheckSet, Closing, CommentId, FileAttached, HeldFor, Holder, LinkAdded, OptionKey, PausedView,
    Prefix, Priority, ProofGiven, Role, Seq, TagAdded, Via,
};
use crate::sample::Sample;
use crate::{Grows, Open, Time};

/// A card as an endpoint answers it: its fields, and the comments, tags, links, files, asks and checks on it, each in the order of its id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardView {
    /// Its id.
    pub id: CardId,
    /// Its key: its board's prefix, `-`, and its number.
    pub key: CardKey,
    /// Its board.
    pub board: BoardId,
    /// Its number on the board.
    pub number: NonZeroU32,
    /// Its title.
    pub title: String,
    /// Whether its title holds hidden text. Absent where it holds none, and from the answer of an earlier program, which did not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub title_hides: bool,
    /// Its body.
    pub body: String,
    /// Whether its body holds hidden text. Absent where it holds none, and from the answer of an earlier program, which did not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body_hides: bool,
    /// Its type. Absent until someone gives it one.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CardType>,
    /// How urgent it is.
    pub priority: Priority,
    /// Who asked for it.
    pub reporter: ActorId,
    /// The actor that created it.
    pub creator: ActorId,
    /// Who answers for its work. Absent until someone is given it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engineer: Option<ActorId>,
    /// Who may act on it.
    pub holder: Open<Holder>,
    /// The role of its column.
    pub role: Open<Role>,
    /// The card that it grew out of. Absent where it grew out of none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<CardId>,
    /// How many lines of the log are about it.
    pub revision: NonZeroU32,
    /// Whether its work waits for a person's yes, as its board judges it. Absent where the policy states no board of the card's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate: Option<Open<Gate>>,
    /// When it last entered done or dropped, and how. Absent while it is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<ClosedView>,
    /// The pieces that it was split into, in their order.
    pub pieces: Vec<CardId>,
    /// Its tags, in the order of their ids.
    pub tags: Vec<TagAdded>,
    /// Who paused it, and when, for as long as it stands paused. Absent where it does not, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<PausedView>,
    /// Its links, in the order of their ids.
    pub links: Vec<LinkAdded>,
    /// Its comments, in the order of their ids.
    pub comments: Vec<CommentView>,
    /// Its files, in the order of their ids.
    pub files: Vec<FileAttached>,
    /// Its asks, in the order of their ids.
    pub asks: Vec<AskView>,
    /// Its checks, each with its setter.
    pub checks: Vec<CheckView>,
    /// Its latest proof, whole. Absent until one is given, and from the answer of an earlier program, which said none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof: Option<ProofGiven>,
    /// Its latest brief. Absent until one is handed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brief: Option<BriefView>,
    /// The channel that it came through. Absent from the answer of an earlier program, which said none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<ChannelId>,
    /// Who answers for what it asks, and for whether the outcome is right. Absent from the answer of an earlier program, which said none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<ActorId>,
}

/// Whether a card's work waits for a person's yes, as its board judges it, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Gate {
    /// It waits.
    Gated,
    /// It does not.
    Ungated,
    /// The card has no type that its board knows.
    Untyped,
}

impl Grows for Gate {}

/// When and how a card was closed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ClosedView {
    /// When it entered done or dropped.
    pub at: Time,
    /// How it was closed. Absent where a move closed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub how: Option<Open<Closing>>,
}

/// A comment on a card, as last written: with its words, unless they are private and the reader neither wrote them, nor is whom they are for, nor holds `private.read` on the card's board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommentView {
    /// Its id.
    pub comment: CommentId,
    /// Who wrote it.
    pub author: ActorId,
    /// The door that they came through.
    pub via: Open<Via>,
    /// When it was first written.
    pub at: Time,
    /// The comment that it answers. Absent where it answers none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<CommentId>,
    /// Whom it is for.
    pub to: Open<Addressee>,
    /// Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else.
    pub private: bool,
    /// Whom its words were meant for, where they are held for the card's engineer. Absent where they are not held, and where its words are left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_for: Option<HeldFor>,
    /// Its words, as last written. Absent where they are private, and the reader neither wrote them, nor is whom they are for, nor holds `private.read` on the card's board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Whether its words hold hidden text. Absent where they hold none, where they are left out, and from the answer of an earlier program, which did not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body_hides: bool,
    /// How many times it was written, from 1.
    pub revision: NonZeroU32,
    /// Whether it stands or was withdrawn.
    pub standing: Open<Standing>,
}

/// Whether a comment or an ask still stands, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// It stands.
    Stands,
    /// Its author withdrew it.
    Withdrawn,
}

impl Grows for Standing {}

/// An ask on a card: whom it is for, as it was put, and where it stands: open, or settled, with how, by whom, when and in what words, where any were said. Where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board, it stands without what it asks and without what was said to it: the ask as it was put, the option and the words that answered it, and the reason that it was withdrawn for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskView {
    /// Its id.
    pub ask: AskId,
    /// Whom it is for.
    pub to: Open<Addressee>,
    /// Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
    pub private: bool,
    /// The ask, as it was put. Absent where it is private, and the reader neither asked it, nor is whom it is for, nor holds `private.read` on the card's board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put: Option<AskPut>,
    /// Whether its question, or the key or the text of an option of it, holds hidden text. Absent where none does, where the ask as it was put is left out, and from the answer of an earlier program, which did not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub put_hides: bool,
    /// Who asked.
    pub asker: ActorId,
    /// When it reached its addressee. Absent until then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<Time>,
    /// How it was settled. Absent while it is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled: Option<Open<Settling>>,
    /// Who settled it: who answered it, who did what it asked for, or who withdrew it. Absent while it is open, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_by: Option<ActorId>,
    /// When it was settled. Absent while it is open, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<Time>,
    /// The option that answered it. Absent where words alone, or the act that it asked for, answered it, it is not answered, or the ask as it was put is absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option: Option<OptionKey>,
    /// The words that answered it. Absent where an option alone, or the act that it asked for, answered it, it is not answered, or the ask as it was put is absent, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// Why it was withdrawn, in words. Absent where it is not withdrawn, or the ask as it was put is absent, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether what was said as it was settled, the words that answered it or the reason that it was withdrawn for, holds hidden text. Absent where it holds none, where neither is there, and from the answer of an earlier program, which did not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub settled_hides: bool,
}

/// How an ask was settled, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Settling {
    /// Answered, by an option, words or both, or, of an ask of an acceptance or of a sign-off, by the act that it asked for, which gives neither.
    Answered,
    /// Withdrawn, by who asked or by an engineer.
    Withdrawn,
}

impl Grows for Settling {}

/// A check on a card: its latest state, and its setter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckView {
    /// The actor that first set it on the card, who alone sets its state after.
    pub setter: ActorId,
    /// Its latest state, with its stages, as the last line that set it or waived it left it.
    pub set: CheckSet,
}

/// A card's brief.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BriefView {
    /// The comment that holds it.
    pub comment: CommentId,
    /// Its revision.
    pub revision: NonZeroU32,
    /// When it was handed in.
    pub at: Time,
}

/// A card as the endpoint `GET /v1/orgs/{org}/turns/{card}/{turn}/card` answers it to a turn that works on it, with whom it names and how far it was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnCard {
    /// The card, as the turn may read it. Every text of it stands without hidden text, so that a mark that says that one holds some speaks of the text as it was given. A text that has no such mark is told without it too.
    pub card: CardView,
    /// Everyone whom the card names by their actor, each once, in the order of their actors' ids.
    pub people: Vec<OnCard>,
    /// The number of the last line of the log that is about the card, as it was read.
    pub through: Seq,
}

/// Whoever a card names, with their name and their parts on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OnCard {
    /// Their actor, as the card names them.
    pub actor: ActorId,
    /// Their name. Absent where the policy in force lists no person of that actor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Their parts on the card, in one order: reporter, engineer, owner, creator, holder. Empty for whoever only wrote on it, or settled or set something there.
    pub parts: Vec<Open<Part>>,
}

/// What a person is to a card, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// Asked for it.
    Reporter,
    /// Answers for its work.
    Engineer,
    /// Answers for what it asks, and for whether the outcome is right.
    Owner,
    /// Created it.
    Creator,
    /// Holds it, so that no agent acts on it.
    Holder,
}

impl Grows for Part {}

impl Sample for TurnCard {
    /// Returns each card of the card view's samples, the first with its reporter, who created it, its engineer and someone whom the policy does not list, and the second with its reporter alone.
    fn samples() -> Vec<Self> {
        let person = |n: u128, name: Option<&str>, parts: &[Part]| OnCard {
            actor: ActorId::numbered(n),
            name: name.map(str::to_owned),
            parts: parts.iter().copied().map(Open::Known).collect(),
        };
        let reporter = person(3, Some("Grace"), &[Part::Reporter, Part::Creator]);
        let people = [
            vec![
                reporter.clone(),
                person(4, Some("Ada"), &[Part::Engineer]),
                person(6, None, &[]),
            ],
            vec![reporter],
        ];
        CardView::samples()
            .into_iter()
            .zip(people)
            .filter_map(|(card, people)| {
                Some(Self {
                    card,
                    people,
                    through: Seq::new(9)?,
                })
            })
            .collect()
    }
}

impl Sample for CardView {
    /// Returns a closed card that is paused, with a comment, a link, a file, an ask, a check, a proof and a brief, whose title, body, first comment and first ask each hold hidden text, and an open one that leaves out each field that it may.
    fn samples() -> Vec<Self> {
        let open = Self {
            id: CardId::numbered(1),
            key: CardKey::of(&Prefix::named("FO"), NonZeroU32::MIN),
            board: BoardId::named("factory"),
            number: NonZeroU32::MIN,
            title: "Export the log".to_owned(),
            title_hides: false,
            body: String::new(),
            body_hides: false,
            r#type: None,
            priority: CardCreated::samples().remove(0).priority,
            reporter: ActorId::numbered(3),
            creator: ActorId::numbered(3),
            engineer: None,
            holder: Holder::Program.into(),
            role: Role::Intake.into(),
            from: None,
            revision: NonZeroU32::MIN,
            gate: None,
            closed: None,
            pieces: Vec::new(),
            tags: Vec::new(),
            paused: None,
            links: Vec::new(),
            comments: Vec::new(),
            files: Vec::new(),
            asks: Vec::new(),
            checks: Vec::new(),
            proof: None,
            brief: None,
            channel: None,
            owner: None,
        };
        let closed = Self {
            title: "Export the log\u{e0041}".to_owned(),
            title_hides: true,
            body: "Every line.\u{202e}".to_owned(),
            body_hides: true,
            r#type: Some(CardType::named("feature")),
            engineer: Some(ActorId::numbered(4)),
            from: Some(CardId::numbered(10)),
            gate: Some(Gate::Gated.into()),
            closed: Some(ClosedView {
                at: Time::sample(),
                how: Some(Closing::Merged.into()),
            }),
            pieces: vec![CardId::numbered(11)],
            tags: TagAdded::samples(),
            paused: PausedView::samples().into_iter().next(),
            links: LinkAdded::samples(),
            comments: comments(),
            files: FileAttached::samples(),
            asks: AskView::samples(),
            checks: CheckSet::samples()
                .into_iter()
                .map(|set| CheckView {
                    setter: ActorId::numbered(6),
                    set,
                })
                .collect(),
            proof: ProofGiven::samples().into_iter().next(),
            brief: Some(BriefView {
                comment: CommentId::numbered(30),
                revision: NonZeroU32::MIN,
                at: Time::sample(),
            }),
            channel: Some(ChannelId::direct()),
            owner: Some(ActorId::numbered(5)),
            ..open.clone()
        };
        vec![closed, open]
    }
}

/// Returns the samples' comments: one for everyone, with its words, one private, without them, and one held, with them.
fn comments() -> Vec<CommentView> {
    let private = CommentView {
        comment: CommentId::numbered(31),
        author: ActorId::numbered(4),
        via: Via::Cli.into(),
        at: Time::sample(),
        reply_to: None,
        to: Addressee::Reporter.into(),
        private: true,
        held_for: None,
        body: None,
        body_hides: false,
        revision: NonZeroU32::MIN,
        standing: Standing::Stands.into(),
    };
    let held = CommentView {
        comment: CommentId::numbered(32),
        via: Via::Turn.into(),
        to: Addressee::Engineer.into(),
        held_for: HeldFor::samples().into_iter().next(),
        body: Some("The export is empty where a customer has no policy.".to_owned()),
        ..private.clone()
    };
    vec![
        CommentView {
            comment: CommentId::numbered(30),
            author: ActorId::numbered(4),
            via: Via::Cli.into(),
            at: Time::sample(),
            reply_to: Some(CommentId::numbered(29)),
            to: Addressee::Everyone.into(),
            private: false,
            held_for: None,
            body: Some("The export writes every line.\u{e0041}".to_owned()),
            body_hides: true,
            revision: NonZeroU32::MIN,
            standing: Standing::Stands.into(),
        },
        private,
        held,
    ]
}

impl Sample for AskView {
    /// Returns an ask answered, by an option and by words that hold hidden text, as it was put; one private and open, without it; one withdrawn, for a reason that holds hidden text; and one private and answered, without it and without what answered it.
    fn samples() -> Vec<Self> {
        let put = AskPut::samples().remove(0);
        let private = Self {
            ask: AskId::numbered(53),
            to: Addressee::Engineer.into(),
            private: true,
            put: None,
            put_hides: false,
            asker: ActorId::numbered(5),
            shown: None,
            settled: None,
            settled_by: None,
            settled_at: None,
            option: None,
            words: None,
            reason: None,
            settled_hides: false,
        };
        let answered = Self {
            ask: put.ask,
            to: put.to.clone(),
            private: put.private,
            put: Some(AskPut {
                question: "Does the export keep the policy column?\u{e0041}".to_owned(),
                ..put.clone()
            }),
            put_hides: true,
            shown: Some(Time::sample()),
            settled: Some(Settling::Answered.into()),
            settled_by: Some(ActorId::numbered(4)),
            settled_at: Some(Time::sample()),
            option: put.options.first().map(|option| option.key.clone()),
            words: Some("Keep it, and its name.\u{e0041}".to_owned()),
            settled_hides: true,
            ..private.clone()
        };
        let withdrawn = Self {
            ask: AskId::numbered(54),
            to: put.to.clone(),
            private: false,
            put: Some(AskPut {
                ask: AskId::numbered(54),
                private: false,
                ..put
            }),
            settled: Some(Settling::Withdrawn.into()),
            settled_by: Some(ActorId::numbered(5)),
            settled_at: Some(Time::sample()),
            reason: Some("The export's schema says so.\u{202e}".to_owned()),
            settled_hides: true,
            ..private.clone()
        };
        let withheld = Self {
            ask: AskId::numbered(55),
            settled: Some(Settling::Answered.into()),
            settled_by: Some(ActorId::numbered(4)),
            settled_at: Some(Time::sample()),
            ..private.clone()
        };
        vec![answered, private, withdrawn, withheld]
    }
}
