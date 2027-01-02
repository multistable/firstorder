// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/events.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * One line of the log.
 */
export interface Entry {
  /**
   * The line's number in the whole log, which orders every line.
   */
  seq: Seq;
  /**
   * The card that the line is about. Absent from a line about the organisation, and present where `revision` is.
   */
  card?: CardId;
  /**
   * The card's revision after the line: how many lines the card has, this one the last, from 1. Absent from a line about the organisation, and present where `card` is.
   */
  revision?: number;
  /**
   * When the line was written, by the database's clock.
   */
  at: Time;
  /**
   * Who did what the line says.
   */
  actor: ActorId;
  /**
   * Through which door the act came.
   */
  via: Via;
  /**
   * The number of the policy that judged the act.
   */
  policy: PolicyNumber;
  /**
   * The `seq` of the line that led to this one. Absent from a line that no other line led to.
   */
  cause?: Seq;
  /**
   * Which case this is, from a set that may grow. The definition named for it is what `payload` holds. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card.created`: A card was created. `card.edited`: A card's title, body, type or priority changed. `card.moved`: A card moved from one role to another. `card.accepted`: A person accepted a card, and its work may begin. `card.declined`: A person declined a card. `card.closed`: A card was closed. `card.reopened`: A closed card was opened again. `card.split`: A card's work was split among new cards. `card.taken`: A person took a card, and the program stopped acting on it. `card.handed_back`: A person handed a card back to the program. `card.assigned`: A card was given an engineer. `comment.added`: Words were added to a card. `comment.edited`: A comment was written again. `comment.withdrawn`: A comment was withdrawn. `note.added`: An agent noted a step that it took, for people to see. `tag.added`: A tag was added to a card. `tag.removed`: A tag was taken away from a card. `link.added`: A card was tied to a thing outside it, or to another card. `link.removed`: A link was taken away. `file.attached`: A file was attached to a card. `ask.put`: An ask was put to a person. `ask.shown`: An ask reached its addressee. `ask.answered`: An ask was answered. `ask.withdrawn`: An ask was withdrawn. `check.set`: A check was set, or its state changed. `check.waived`: A check was waived. `turn.started`: A turn began, in a session of its card. `attempt.lost`: An attempt of a turn went without a result, and the turn goes on with its next. `turn.stopping`: The program asked a turn to stop. `turn.ended`: A turn ended. `card.handed_on`: The program handed a card to a person, since its work on it could go no further. `pull.opened`: The engine found open a pull that a link ties to the card. `pull.merged`: The engine found merged a pull that a link ties to the card. `pull.closed`: The engine found closed without merging a pull that a link ties to the card. `attempt.claimed`: A pool claimed an attempt of a turn. `attempt.started`: An attempt of a turn was heard to run. `grant.given`: A role was given to a member, at the organisation or at one board. `grant.revoked`: A grant was revoked. `card.owner_set`: A card was given another owner. `org.created`: An organisation was made, with its first admin. `policy.changed`: Objects of the policy were written or removed, and the policy took its next number. `identity.bound`: A member was bound to the identity by which they sign in. `identity.unbound`: A member was unbound from the identity by which they signed in. `effect.failed`: An act that the program owes outside for a card has failed for an hour, and the program goes on trying. `proof.given`: A card's proof was given: what whoever gave it says ran on the card's change, one entry for each repository that it names. `token.ended`: A token was ended before its time, by its id. `consult.asked`: A build's turn put a question to an investigation of its own card. `consult.unanswered`: The program said that no investigation answers a consult, and why. `installation.bound`: An installation of the program's app was bound to the organisation, by a member's consent. `org.paused`: A person paused the organisation: no turn of it begins, and each that runs is stopped, until it is resumed. `org.resumed`: A person resumed an organisation that was paused. `handover.given`: An investigation's turn answered the consult that stood on its own card, by a comment.
   */
  kind: string;
  /**
   * The case's own fields, as the definition named for its `kind` says.
   */
  payload: {};
}

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * A card's id.
 */
export type CardId = string;

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * An actor's id: a person's, an agent's, an automation's or the platform's.
 */
export type ActorId = string;

/**
 * The door through which an act came, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `page`: The web page. `cli`: A person's command line. `laptop`: An agent on a person's own machine. `turn`: An agent that the program started, in a pod of its own. `linear`: The connector to Linear, for the person it heard. `slack`: The connector to Slack, for the person it heard. `extension`: An extension. `automation`: An automation: a program of the organisation's own, such as its CI. `engine`: The program itself, on its own account.
 */
export type Via = string;

/**
 * Each value of `Via` that its contract knows.
 */
export const VIA_VALUES = [
  "page",
  "cli",
  "laptop",
  "turn",
  "linear",
  "slack",
  "extension",
  "automation",
  "engine",
] as const;

/**
 * A value of `Via` that its contract knows.
 */
export type KnownVia = (typeof VIA_VALUES)[number];

/**
 * A board's id, which its policy gives it.
 */
export type BoardId = string;

/**
 * The name of a type of card, which a board's policy declares.
 */
export type CardType = string;

/**
 * How urgent a card is, from 0 to 4: `0` says that no one has said, and is never the most urgent; `1` is the most urgent, then `2` and `3`, and `4` is the least.
 */
export type Priority = number;

/**
 * Who may act on a card, from a set that may grow.
 */
export interface Holder {
  /**
   * Which case this is, from a set that may grow. The definition named `Holder.` and the case states the case's other fields. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `program`: The program: its agents may work on the card. `person`: A person, and no agent acts on the card. `no_one`: No one, and nothing works on the card.
   */
  who: string;
}

/**
 * What a column means to the program, from a set that may grow. Every rule is written against the role, and a board has one column for each. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `intake`: Where a card comes in, before anyone sorts it. `waiting_for_yes`: Where a card's brief waits for a person to accept the card or decline it. `waiting_to_start`: Where an accepted card waits for its work to begin. `working`: Where a card's work is done. `needs_person`: Where a card waits on a person. `awaiting_signoff`: Where a card's work waits for a person's sign-off. `landing`: Where a card's work is merged. `done`: Where a card ends once its work is done. `dropped`: Where a card ends that no one will work on.
 */
export type Role = string;

/**
 * Each value of `Role` that its contract knows.
 */
export const ROLE_VALUES = [
  "intake",
  "waiting_for_yes",
  "waiting_to_start",
  "working",
  "needs_person",
  "awaiting_signoff",
  "landing",
  "done",
  "dropped",
] as const;

/**
 * A value of `Role` that its contract knows.
 */
export type KnownRole = (typeof ROLE_VALUES)[number];

/**
 * The id of a channel, by which a card names the one that it came through: a slug that the channel's maker chooses and that never changes, in the form of every object's id. Each board has the channel `direct`, for its own people and their agents.
 */
export type ChannelId = string;

/**
 * Why the platform moved a card, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `accepted`: A person accepted the card. `declined`: A person declined the card. `duplicate`: The card asks what another card asks, and that one goes on. `withdrawn`: Its reporter or its owner withdrew the card. `begun`: Work on the card began. `signoff_needed`: The card's work needs a person's sign-off. `signed_off`: A person signed the card's work off. `changes_asked`: A person asked for changes to the card's work. `signoff_voided`: The card's work changed after its sign-off, which no longer holds. `build_owed`: The card's work must be built again before it can merge. `handed_on`: The card was handed on to a person. `answered`: A person answered what the card waited on. `all_merged`: Every pull request of the card merged. `reverted`: A merged pull request of the card was reverted. `pull_opened`: A pull request was opened for a card that a person holds. `last_merged`: The last open pull request of a card that a person holds merged.
 */
export type Why = string;

/**
 * Each value of `Why` that its contract knows.
 */
export const WHY_VALUES = [
  "accepted",
  "declined",
  "duplicate",
  "withdrawn",
  "begun",
  "signoff_needed",
  "signed_off",
  "changes_asked",
  "signoff_voided",
  "build_owed",
  "handed_on",
  "answered",
  "all_merged",
  "reverted",
  "pull_opened",
  "last_merged",
] as const;

/**
 * A value of `Why` that its contract knows.
 */
export type KnownWhy = (typeof WHY_VALUES)[number];

/**
 * A comment's id.
 */
export type CommentId = string;

/**
 * How a card was closed, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `merged`: Its work merged. `data`: Its work was done to data, outside any repository. `answer`: It was answered, in words. `duplicate`: It asks what another card asks, and that one goes on. `not_planned`: It ended with nothing done, since no one plans its work.
 */
export type Closing = string;

/**
 * Each value of `Closing` that its contract knows.
 */
export const CLOSING_VALUES = [
  "merged",
  "data",
  "answer",
  "duplicate",
  "not_planned",
] as const;

/**
 * A value of `Closing` that its contract knows.
 */
export type KnownClosing = (typeof CLOSING_VALUES)[number];

/**
 * One new card that a split makes.
 */
export interface Piece {
  /**
   * The new card's id.
   */
  card: CardId;
  /**
   * The new card's title.
   */
  title: string;
}

/**
 * How a card got its engineer, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `round_robin`: By the round robin over the engineers that the policy lists, or to an admin of the organisation where it lists none who can act. `mover`: As the engineer who moved the card. `person`: A person named the engineer.
 */
export type Assignment = string;

/**
 * Each value of `Assignment` that its contract knows.
 */
export const ASSIGNMENT_VALUES = [
  "round_robin",
  "mover",
  "person",
] as const;

/**
 * A value of `Assignment` that its contract knows.
 */
export type KnownAssignment = (typeof ASSIGNMENT_VALUES)[number];

/**
 * Whom words or an ask are for: who, never where, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `everyone`: Everyone on the card. `reporter`: The card's reporter. `engineer`: The card's engineer. `duplicate_reporters`: The reporters of the cards closed as duplicates of this one.
 */
export type Addressee = string;

/**
 * Each value of `Addressee` that its contract knows.
 */
export const ADDRESSEE_VALUES = [
  "everyone",
  "reporter",
  "engineer",
  "duplicate_reporters",
] as const;

/**
 * A value of `Addressee` that its contract knows.
 */
export type KnownAddressee = (typeof ADDRESSEE_VALUES)[number];

/**
 * Whom an agent meant held words for. They are kept private, for the card's engineer, because the agent may have read private data as it wrote them; this is what the agent asked for.
 */
export interface HeldFor {
  /**
   * Whom the agent meant the words for.
   */
  to: Addressee;
  /**
   * Whether the agent sent them as private.
   */
  private: boolean;
}

/**
 * A tag's id, by which the policy declares the tag and a card carries it: a slug, in the form of every object's id, that names one tag in the whole organisation. A tag that the policy does not declare has an id of the same form, since the policy may declare it later, and it is then the same tag.
 */
export type TagId = string;

/**
 * A link's id.
 */
export type LinkId = string;

/**
 * What sort of thing a link ties a card to: any name. A kind that the program does not know is taken and kept, and no rule judges it. Known values: `duplicate`: The card asks what the card that the link points at asks, and that card is the one that goes on. `pull`: The link's address names a pull request of the card, written `owner/name#number`, whose state the card's log follows.
 */
export type LinkKind = string;

/**
 * Each value of `LinkKind` that its contract knows.
 */
export const LINK_KIND_VALUES = [
  "duplicate",
  "pull",
] as const;

/**
 * A value of `LinkKind` that its contract knows.
 */
export type KnownLinkKind = (typeof LINK_KIND_VALUES)[number];

/**
 * What a link points at, in one of a set of forms that may grow.
 */
export interface Target {
  /**
   * Which case this is, from a set that may grow. The definition named `Target.` and the case is what `locator` holds. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card`: Another card, by its id. `address`: A thing outside the board, by its address.
   */
  form: string;
  /**
   * The case's own value, as the definition named for the sum and its `form` says.
   */
  locator: unknown;
}

/**
 * A file's id.
 */
export type FileId = string;

/**
 * A size in bytes, from 0 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly.
 */
export type Bytes = number;

/**
 * An ask's id.
 */
export type AskId = string;

/**
 * What sort of question an ask is, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `question`: A plain question, which words answer. `acceptance`: Whether to accept a card's brief. `signoff`: Whether to sign a card's work off. `trial`: Whether what a person tried out does what they asked. `held`: Whether to pass on an agent's words, a comment that is held for the card's engineer: its question is that comment's words, and its id the comment's id. The board alone puts one, with the comment, and no answer settles it: the first comment that passes the words on does, and so does its withdrawal, with the reason that they are not passed on.
 */
export type AskKind = string;

/**
 * Each value of `AskKind` that its contract knows.
 */
export const ASK_KIND_VALUES = [
  "question",
  "acceptance",
  "signoff",
  "trial",
  "held",
] as const;

/**
 * A value of `AskKind` that its contract knows.
 */
export type KnownAskKind = (typeof ASK_KIND_VALUES)[number];

/**
 * One answer that an ask offers.
 */
export interface AskOption {
  /**
   * The option's key, which an answer names.
   */
  key: OptionKey;
  /**
   * What the option says.
   */
  text: string;
}

/**
 * The key of one option of an ask, which an answer names.
 */
export type OptionKey = string;

/**
 * The option that an ask takes when no one answers it in time.
 */
export interface AskDefault {
  /**
   * The option taken.
   */
  option: OptionKey;
  /**
   * How long after the ask was shown it is taken, in whole seconds: the unit is in the name, so that no caller sends minutes.
   */
  after_seconds: Seconds;
}

/**
 * A wait, in whole seconds, from 1.
 */
export type Seconds = number;

/**
 * What an agent needs of a person, which makes it ask, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `product_decision`: Business, scope or behaviour that only a person may decide. `missing_context`: A fact that only a person knows or can reach. `missing_access`: The agent cannot act or check: it lacks a place, an account or a right. `friction`: The program's own tools got in the agent's way. `governance`: A rule asks for a person: a sign-off, an approval or a decision that someone must own. `findable`: The agent could have found the answer itself, and chose to confirm it.
 */
export type Need = string;

/**
 * Each value of `Need` that its contract knows.
 */
export const NEED_VALUES = [
  "product_decision",
  "missing_context",
  "missing_access",
  "friction",
  "governance",
  "findable",
] as const;

/**
 * A value of `Need` that its contract knows.
 */
export type KnownNeed = (typeof NEED_VALUES)[number];

/**
 * A check's name, which is its id among the checks of one subject.
 */
export type CheckName = string;

/**
 * What a check is said of, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card`: The card itself.
 */
export type Subject = string;

/**
 * Each value of `Subject` that its contract knows.
 */
export const SUBJECT_VALUES = [
  "card",
] as const;

/**
 * A value of `Subject` that its contract knows.
 */
export type KnownSubject = (typeof SUBJECT_VALUES)[number];

/**
 * What a check holds up until it passes, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `brief`: Handing in the brief. `build`: The first build. `landing`: The move into landing. `merge`: Every merge. `done`: Closing the card.
 */
export type Stage = string;

/**
 * Each value of `Stage` that its contract knows.
 */
export const STAGE_VALUES = [
  "brief",
  "build",
  "landing",
  "merge",
  "done",
] as const;

/**
 * A value of `Stage` that its contract knows.
 */
export type KnownStage = (typeof STAGE_VALUES)[number];

/**
 * Where a check stands, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `pending`: It is not judged yet. `passed`: It holds. `failed`: It does not hold, and the agent looks. `rejected`: It does not hold, and a person looks. `waived`: A person let it go. `not_needed`: The card does not need it.
 */
export type CheckState = string;

/**
 * Each value of `CheckState` that its contract knows.
 */
export const CHECK_STATE_VALUES = [
  "pending",
  "passed",
  "failed",
  "rejected",
  "waived",
  "not_needed",
] as const;

/**
 * A value of `CheckState` that its contract knows.
 */
export type KnownCheckState = (typeof CHECK_STATE_VALUES)[number];

/**
 * The number of a turn on its card, from 1. A turn with a greater number began later.
 */
export type TurnNumber = number;

/**
 * The number of a session on its card, from 1. A session with a greater number opened later.
 */
export type SessionNumber = number;

/**
 * A kind of session: what a session may read and do, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `build`: A session that changes code, and reads no confidential data. `investigate`: A session that may read production, and changes nothing.
 */
export type Kind = string;

/**
 * Each value of `Kind` that its contract knows.
 */
export const KIND_VALUES = [
  "build",
  "investigate",
] as const;

/**
 * A value of `Kind` that its contract knows.
 */
export type KnownKind = (typeof KIND_VALUES)[number];

/**
 * Why a turn began, from a set that may grow. A turn begun again after a stop keeps the occasion of the turn that the stop ended; a build that had asked an investigation a question goes on for what became of that. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `first`: It is the card's first turn of its kind, but for those that a consult began, which work on a build's question and not on the card. `declined`: It tells the card's reporter that a person declined the card. `reopened`: The card was opened again after its close. `news`: News woke its session. `consulted`: A build of the card asked an investigation a question, by a consult that stood as the turn began. `unanswered`: A question that a build of the card asked went unanswered, and a build goes on without an answer. `answered`: An investigation answered a question that a build of the card asked, by a hand-over, and a build goes on.
 */
export type Occasion = string;

/**
 * Each value of `Occasion` that its contract knows.
 */
export const OCCASION_VALUES = [
  "first",
  "declined",
  "reopened",
  "news",
  "consulted",
  "unanswered",
  "answered",
] as const;

/**
 * A value of `Occasion` that its contract knows.
 */
export type KnownOccasion = (typeof OCCASION_VALUES)[number];

/**
 * A classification of data: how restricted it is, from the least to the most, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `public`: What anyone may read, as a public repository's code. `internal`: What the organisation's own people may read, as a private repository's code. `confidential`: Private data, which some of the organisation's people may read. `restricted`: Private data of the most restricted sort, which the fewest may read.
 */
export type Classification = string;

/**
 * Each value of `Classification` that its contract knows.
 */
export const CLASSIFICATION_VALUES = [
  "public",
  "internal",
  "confidential",
  "restricted",
] as const;

/**
 * A value of `Classification` that its contract knows.
 */
export type KnownClassification = (typeof CLASSIFICATION_VALUES)[number];

/**
 * The number of an attempt at its turn, from 1. Each attempt after the first has the number after the one before it.
 */
export type AttemptNumber = number;

/**
 * What took an attempt, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `crashed`: Where it ran crashed, or it stopped with nothing asking it to: the attempt counts against its turn. `preempted`: Where it ran was taken back, to make room for other work: the attempt counts nothing against its turn. `never_started`: It was handed out to run, and never began to: the attempt counts against its turn. `vanished`: It went with no word of what took it: the attempt counts against its turn. `unreachable`: It gave up, since it could not reach the program: the attempt counts nothing against its turn. `lapsed`: Nothing was heard of it for as long as a claim lasts, and it was then removed: the attempt counts nothing against its turn.
 */
export type Loss = string;

/**
 * Each value of `Loss` that its contract knows.
 */
export const LOSS_VALUES = [
  "crashed",
  "preempted",
  "never_started",
  "vanished",
  "unreachable",
  "lapsed",
] as const;

/**
 * A value of `Loss` that its contract knows.
 */
export type KnownLoss = (typeof LOSS_VALUES)[number];

/**
 * What a turn, or one attempt of it, is known to have cost. In `turn.ended` it is the whole turn's, over all of its attempts. In `attempt.lost`, and in what an attempt's end tells the program, it is that attempt's alone, and holds nothing of what the attempts before it spent, since the program adds those.
 */
export interface Spend {
  /**
   * The cost, in millionths of a US dollar.
   */
  usd_micros: UsdMicros;
}

/**
 * An amount of money, in whole millionths of a US dollar, from 0 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly.
 */
export type UsdMicros = number;

/**
 * How a turn ended, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `stopped`: The program asked it to stop, and its attempt is gone. `lost`: Its attempts were lost past what a turn survives. `completed`: It did its work, and ended by itself. `over_deadline`: It ran past its limit, counted from when a pool first claimed one of its attempts, whatever became of them. `failed`: It could not go on with its work, as where its model refused it. `out_of_steps`: It took every step that it may take. `out_of_money`: It spent all that it may spend.
 */
export type Ending = string;

/**
 * Each value of `Ending` that its contract knows.
 */
export const ENDING_VALUES = [
  "stopped",
  "lost",
  "completed",
  "over_deadline",
  "failed",
  "out_of_steps",
  "out_of_money",
] as const;

/**
 * A value of `Ending` that its contract knows.
 */
export type KnownEnding = (typeof ENDING_VALUES)[number];

/**
 * A commit, by its id: forty lowercase hexadecimal digits.
 */
export type Commit = string;

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * A runner (of a pool), by the id that it gives itself.
 */
export type RunnerId = string;

/**
 * A grant's id, which its giver makes, and by which it is revoked.
 */
export type GrantId = string;

/**
 * Whom a grant gives its role to, from a set that may grow, written as one field named for the case: a member (of an organisation), by their actor's id, alone today. A reader that meets a field that it does not know keeps the object as it came, and decides nothing on it until a newer release knows it.
 */
export interface To {
  /**
   * A member of the organisation, by their actor's id.
   */
  member?: ActorId;
}

/**
 * A role, by its id: the default roles' today, and an organisation's own later. A role is an object of the policy, so its id is an object's id: a slug of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most. It is a type of its own, so that a role's id is never taken for a board's.
 */
export type RoleId = string;

/**
 * Where a grant gives its role, from a set that may grow: at the organisation, and so on every board of it, or at one board alone.
 */
export type At =
  | string
  | {
      /**
       * One board, and no other.
       */
      board?: BoardId;
    };

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;

/**
 * The number of a policy that the install took, from 1. A policy with a greater number was taken later.
 */
export type PolicyNumber = number;

/**
 * The manager of an object that one manages, and that manager's own id.
 */
export interface ManagedBy {
  /**
   * Which manager it is.
   */
  manager: Manager;
  /**
   * The manager's own id.
   */
  id: ManagerId;
}

/**
 * Who manages an object, from a set that may grow: a manager that writes it with no person at hand. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `files`: A folder's applier, which writes the objects of a folder of files. `terraform`: A Terraform workspace.
 */
export type Manager = string;

/**
 * Each value of `Manager` that its contract knows.
 */
export const MANAGER_VALUES = [
  "files",
  "terraform",
] as const;

/**
 * A value of `Manager` that its contract knows.
 */
export type KnownManager = (typeof MANAGER_VALUES)[number];

/**
 * A manager's own id: which folder's applier, or which Terraform workspace.
 */
export type ManagerId = string;

/**
 * An object of the policy as a change left it.
 */
export interface ChangedObject {
  /**
   * Its collection, as an address names it.
   */
  collection: string;
  /**
   * Its id.
   */
  id: Id;
  /**
   * Its spec now, whole, as a client wrote it. Absent where the change removed the object.
   */
  written?: {
    [k: string]: unknown;
  };
  /**
   * Who manages it from this change on. Absent where it is managed by hand, or was removed.
   */
  managed_by?: ManagedBy;
}

/**
 * What an effect, an act that the program owes outside for a card, does there, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `read_pulls`: It reads the card's pulls from the forge.
 */
export type OwedAct = string;

/**
 * Each value of `OwedAct` that its contract knows.
 */
export const OWED_ACT_VALUES = [
  "read_pulls",
] as const;

/**
 * A value of `OwedAct` that its contract knows.
 */
export type KnownOwedAct = (typeof OWED_ACT_VALUES)[number];

/**
 * What a proof says of one repository.
 */
export interface EntryGiven {
  /**
   * The repository.
   */
  repository: RepositoryName;
  /**
   * What is said of it: that something ran, or that nothing did.
   */
  said: ProofSaid;
}

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * What a proof says of a repository, from a set that may grow, written as one field named for the case. A reader that meets a field that it does not know keeps the object as it came, and decides nothing on it until a newer release knows it.
 */
export interface ProofSaid {
  /**
   * Something ran, on one commit.
   */
  ran?: Ran;
  /**
   * Nothing ran, for a reason.
   */
  not_run?: NotRun;
}

/**
 * A run, in one repository.
 */
export interface Ran {
  /**
   * The commit that it ran on.
   */
  commit: Commit;
  /**
   * The command that ran, as it was given.
   */
  command: string;
  /**
   * How it ended.
   */
  ended: Ended;
}

/**
 * How a run ended, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `passed`: It passed. `failed`: It failed.
 */
export type Ended = string;

/**
 * Each value of `Ended` that its contract knows.
 */
export const ENDED_VALUES = [
  "passed",
  "failed",
] as const;

/**
 * A value of `Ended` that its contract knows.
 */
export type KnownEnded = (typeof ENDED_VALUES)[number];

/**
 * Why nothing ran, in one repository.
 */
export interface NotRun {
  /**
   * Why nothing ran, in words.
   */
  reason: string;
  /**
   * The commit on which nothing ran. Absent where there is none.
   */
  commit?: Commit;
}

/**
 * A token's id, which the store draws at random as it keeps the token, and by which whoever lists the tokens or ends one names it. It opens nothing, and nothing of the token is read from it.
 */
export type TokenId = string;

/**
 * The type (of a token): whom a token is given to, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `laptop`: A person's own machine, which acts as that person. `pool`: A pool, whose runner (of a pool) shows it. `automation`: An automation: a program of the organisation's own, such as its CI, which acts as itself.
 */
export type TokenType = string;

/**
 * Each value of `TokenType` that its contract knows.
 */
export const TOKEN_TYPE_VALUES = [
  "laptop",
  "pool",
  "automation",
] as const;

/**
 * A value of `TokenType` that its contract knows.
 */
export type KnownTokenType = (typeof TOKEN_TYPE_VALUES)[number];

/**
 * A consult's id.
 */
export type ConsultId = string;

/**
 * Why no investigation answers a consult, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `turn_ended`: The investigation that was begun for it ended, and settled it by nothing that it wrote. `no_slot`: The pool that the card's turns go to has no slot for an investigation, so none was begun.
 */
export type UnansweredWhy = string;

/**
 * Each value of `UnansweredWhy` that its contract knows.
 */
export const UNANSWERED_WHY_VALUES = [
  "turn_ended",
  "no_slot",
] as const;

/**
 * A value of `UnansweredWhy` that its contract knows.
 */
export type KnownUnansweredWhy = (typeof UNANSWERED_WHY_VALUES)[number];

/**
 * The payload of `card.created`: the card as it was created. Its tags and links follow in lines of their own.
 */
export interface CardCreated {
  /**
   * The card's id.
   */
  id: CardId;
  /**
   * The board that it is on.
   */
  board: BoardId;
  /**
   * Its number on its board, which its key is written with.
   */
  number: number;
  /**
   * Its title.
   */
  title: string;
  /**
   * What it asks, in words.
   */
  body: string;
  /**
   * Its type. Absent while it has none.
   */
  type?: CardType;
  /**
   * Its priority.
   */
  priority: Priority;
  /**
   * Who asked for it.
   */
  reporter: ActorId;
  /**
   * The engineer who answers for it. Absent while it has none.
   */
  engineer?: ActorId;
  /**
   * Who may act on it.
   */
  holder: Holder;
  /**
   * The role of the column that it stands in: a role, never the name that an install gives the column.
   */
  role: Role;
  /**
   * The card that it grew out of. Absent from a card that grew out of none.
   */
  from?: CardId;
  /**
   * The channel that it came through. Absent from a line that an earlier program wrote, whose card came through `direct`.
   */
  channel?: ChannelId;
  /**
   * Who answers for what it asks, and for whether the outcome is right. Absent from a line that an earlier program wrote, whose card its reporter owns.
   */
  owner?: ActorId;
}

/**
 * The payload of `card.edited`: each field that changed, at its new value.
 */
export interface CardEdited {
  /**
   * The new title. Absent where it did not change.
   */
  title?: string;
  /**
   * The new body. Absent where it did not change.
   */
  body?: string;
  /**
   * The new type. Absent where it did not change.
   */
  type?: CardType;
  /**
   * The new priority. Absent where it did not change.
   */
  priority?: Priority;
}

/**
 * The payload of `card.moved`.
 */
export interface CardMoved {
  /**
   * The role that the card left.
   */
  from: Role;
  /**
   * The role that the card entered.
   */
  to: Role;
  /**
   * Why the platform moved the card. Absent from a move that the platform did not make.
   */
  why?: Why;
  /**
   * The person's words that allowed the move, which the mover cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent from a move that cited none.
   */
  cites?: CommentId;
}

/**
 * The payload of `card.accepted`: a person said yes to the card, and its work may begin.
 */
export interface CardAccepted {
  /**
   * The revision of the brief that was accepted. Absent where the card had no brief.
   */
  brief_revision?: number;
  /**
   * The person's words that accepted it, which an agent cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent where the person accepted it themself.
   */
  cites?: CommentId;
}

/**
 * The payload of `card.declined`: a person said no to the card.
 */
export interface CardDeclined {
  /**
   * The revision of the brief that was declined. Absent where the card had no brief.
   */
  brief_revision?: number;
  /**
   * The person's words that declined it, which an agent cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent where the person declined it themself.
   */
  cites?: CommentId;
  /**
   * Why it was declined.
   */
  reason: string;
}

/**
 * The payload of `card.closed`.
 */
export interface CardClosed {
  /**
   * How it was closed.
   */
  how: Closing;
  /**
   * What its closer said of it. Absent where they said nothing.
   */
  words?: string;
}

/**
 * The payload of `card.reopened`.
 */
export interface CardReopened {
  /**
   * Why it was opened again.
   */
  reason: string;
}

/**
 * The payload of `card.split`: the new cards that take the card's work over.
 */
export interface CardSplit {
  /**
   * The new cards.
   */
  pieces: Piece[];
}

/**
 * The payload of `card.taken`: a person took the card.
 */
export interface CardTaken {
  /**
   * Who held the card before.
   */
  from: Holder;
}

/**
 * The payload of `card.handed_back`, which says nothing more than its kind: the program may work on the card again.
 */
export interface CardHandedBack {}

/**
 * The payload of `card.assigned`.
 */
export interface CardAssigned {
  /**
   * The card's new engineer.
   */
  engineer: ActorId;
  /**
   * How it got that engineer.
   */
  how: Assignment;
}

/**
 * The payload of `comment.added`.
 */
export interface CommentAdded {
  /**
   * The comment's id.
   */
  comment: CommentId;
  /**
   * The comment that it answers. Absent where it answers none.
   */
  reply_to?: CommentId;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * Whom its words were meant for, where they are held: the words of an agent that may have read private data, kept private for the card's engineer. Absent where they are not held.
   */
  held_for?: HeldFor;
  /**
   * The held comment whose words it passes on, as they were held or changed: which of the two, no line says. Absent where it passes none on.
   */
  passes?: CommentId;
  /**
   * Its words.
   */
  body: string;
}

/**
 * The payload of `comment.edited`: a comment written again.
 */
export interface CommentEdited {
  /**
   * The comment.
   */
  comment: CommentId;
  /**
   * The comment's revision: which writing of it this is, the first being 1.
   */
  revision: number;
  /**
   * Its new words.
   */
  body: string;
}

/**
 * The payload of `comment.withdrawn`.
 */
export interface CommentWithdrawn {
  /**
   * The comment.
   */
  comment: CommentId;
}

/**
 * The payload of `note.added`: a step that an agent took, for people to see.
 */
export interface NoteAdded {
  /**
   * What the agent did, in words.
   */
  text: string;
  /**
   * Whether it is private, since the agent may have read private data as it wrote it: it is shown to the card's engineer, to whoever wrote it and to whoever holds `private.read` on the card's board, and to nobody else. Absent where it is not.
   */
  private?: boolean;
}

/**
 * The payload of `tag.added`.
 */
export interface TagAdded {
  /**
   * The tag.
   */
  tag: TagId;
  /**
   * Whether the policy declared no tag of that id when it was added, so that it had no effect then, and keeps none.
   */
  plain: boolean;
  /**
   * Why, in words, as the `pause` that added it gave. Absent from the line of any other command, and of a pause that gave none.
   */
  reason?: string;
}

/**
 * The payload of `tag.removed`.
 */
export interface TagRemoved {
  /**
   * The tag.
   */
  tag: TagId;
  /**
   * Why, in words, as the `resume` that removed it gave. Absent from the line of any other command, and of a resume that gave none.
   */
  reason?: string;
}

/**
 * The payload of `link.added`.
 */
export interface LinkAdded {
  /**
   * The link's id.
   */
  link: LinkId;
  /**
   * What sort of thing it ties the card to.
   */
  kind: LinkKind;
  /**
   * What it points at.
   */
  target: Target;
}

/**
 * The payload of `link.removed`.
 */
export interface LinkRemoved {
  /**
   * The link.
   */
  link: LinkId;
  /**
   * Why it was taken away, in words.
   */
  reason: string;
}

/**
 * The payload of `file.attached`.
 */
export interface FileAttached {
  /**
   * The file's id.
   */
  file: FileId;
  /**
   * Its name.
   */
  name: string;
  /**
   * Its media type, as `text/plain`.
   */
  media_type: string;
  /**
   * Its size, in bytes.
   */
  bytes: Bytes;
  /**
   * The SHA-256 of its content, in hexadecimal.
   */
  sha256: string;
}

/**
 * The payload of `ask.put`.
 */
export interface AskPut {
  /**
   * The ask's id.
   */
  ask: AskId;
  /**
   * What sort of question it is.
   */
  kind: AskKind;
  /**
   * Whom it is for.
   */
  to: Addressee;
  /**
   * Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
   */
  private: boolean;
  /**
   * Whom its words were meant for, where they are held: the words of an agent that may have read private data, kept private for the card's engineer. Absent where they are not held.
   */
  held_for?: HeldFor;
  /**
   * The question, in words.
   */
  question: string;
  /**
   * The answers that it offers. Empty where words answer it.
   */
  options: AskOption[];
  /**
   * The option that the asker recommends. Absent where it recommends none.
   */
  recommend?: OptionKey;
  /**
   * The option that it takes when no one answers in time. Absent where it waits for an answer.
   */
  default?: AskDefault;
  /**
   * Whether what its answer decides can be undone.
   */
  reversible: boolean;
  /**
   * Whether the card waits on it.
   */
  blocking: boolean;
  /**
   * What the agent needs, which made it ask.
   */
  need: Need;
}

/**
 * The payload of `ask.shown`: the ask reached its addressee.
 */
export interface AskShown {
  /**
   * The ask.
   */
  ask: AskId;
  /**
   * Through which door it reached them.
   */
  where: Via;
}

/**
 * The payload of `ask.answered`.
 */
export interface AskAnswered {
  /**
   * The ask.
   */
  ask: AskId;
  /**
   * The option chosen. Absent where words alone answered it.
   */
  option?: OptionKey;
  /**
   * The words of the answer. Absent where an option alone answered it.
   */
  words?: string;
}

/**
 * The payload of `ask.withdrawn`.
 */
export interface AskWithdrawn {
  /**
   * The ask.
   */
  ask: AskId;
  /**
   * Why it was withdrawn, in words.
   */
  reason: string;
}

/**
 * The payload of `check.set`: a check was set, or its state changed.
 */
export interface CheckSet {
  /**
   * The check's name.
   */
  check: CheckName;
  /**
   * What it is said of.
   */
  subject: Subject;
  /**
   * What it holds up until it passes.
   */
  stages: Stage[];
  /**
   * Where it stands.
   */
  state: CheckState;
  /**
   * Where to read more of it. Absent where there is no such place.
   */
  url?: string;
  /**
   * What its owner says of its state. Absent where they say nothing.
   */
  detail?: string;
}

/**
 * The payload of `check.waived`.
 */
export interface CheckWaived {
  /**
   * The check's name.
   */
  check: CheckName;
  /**
   * What it is said of.
   */
  subject: Subject;
  /**
   * Why it was waived.
   */
  reason: string;
  /**
   * The person's words that waived it, which an agent cited. Nothing writes it any longer, and a log that holds one reads as it did. Absent where a person waived it themself.
   */
  cites?: CommentId;
}

/**
 * The payload of `turn.started`: a turn began, in a session of its card, with its first attempt.
 */
export interface TurnStarted {
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * The session that it runs in.
   */
  session: SessionNumber;
  /**
   * The kind of its session.
   */
  kind: Kind;
  /**
   * Why it began.
   */
  occasion: Occasion;
  /**
   * The most restricted data that the policy let its kind read as it began. Absent, the line says nothing of it, as an earlier program wrote each, and it is then what every policy gave the kind: internal data for a build, and restricted data for an investigation.
   */
  may_read?: Classification;
}

/**
 * The payload of `attempt.lost`: an attempt of a turn was lost, whatever took it, and the turn goes on with its next attempt.
 */
export interface AttemptLost {
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * The attempt that was lost.
   */
  attempt: AttemptNumber;
  /**
   * What took it.
   */
  how: Loss;
  /**
   * What this attempt alone had spent when it was last heard of, where that is known. Its turn's end names what the whole turn spent, over all of its attempts.
   */
  spend?: Spend;
}

/**
 * The payload of `turn.stopping`: the program asked a turn to stop. Its entry's `cause` names the line (of the log) that led to it, where its writer names one: the engine names the line that put the hold on the card, where a hold of turns stops the turn, that of the organisation's pause, where the pause alone does, and none where anything else does.
 */
export interface TurnStopping {
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * The attempt that it asked.
   */
  attempt: AttemptNumber;
}

/**
 * The payload of `turn.ended`: a turn ended.
 */
export interface TurnEnded {
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * Its attempt that ended it.
   */
  attempt: AttemptNumber;
  /**
   * How it ended.
   */
  how: Ending;
  /**
   * What the whole turn cost, over all of its attempts.
   */
  spend: Spend;
  /**
   * The `seq` of a line (of the log) that its session is known to have read through. Present, the session's read through moves to it, unless a consult began the turn, which then leaves the session where it stood. Absent, the end tells nothing new of what the session read, and it stays where it stood. An end that brought no result names none.
   */
  read_through?: Seq;
}

/**
 * The payload of `card.handed_on`: the program handed the card to a person.
 */
export interface CardHandedOn {
  /**
   * Why, in words.
   */
  reason: string;
}

/**
 * The payload of `pull.opened`: the engine found open a pull that a link ties to the card. The link names the pull, and the line carries no copy of it.
 */
export interface PullOpened {
  /**
   * The link that ties the pull to the card.
   */
  link: LinkId;
}

/**
 * The payload of `pull.merged`: the engine found merged a pull that a link ties to the card.
 */
export interface PullMerged {
  /**
   * The link that ties the pull to the card.
   */
  link: LinkId;
  /**
   * The commit that its merge made.
   */
  commit: Commit;
}

/**
 * The payload of `pull.closed`: the engine found closed without merging a pull that a link ties to the card.
 */
export interface PullClosed {
  /**
   * The link that ties the pull to the card.
   */
  link: LinkId;
}

/**
 * The payload of `attempt.claimed`: a pool claimed an attempt of a turn, by one of its runners (of a pool).
 */
export interface AttemptClaimed {
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * The attempt that was claimed.
   */
  attempt: AttemptNumber;
  /**
   * The pool that claimed it, by its id.
   */
  pool: Id;
  /**
   * The runner (of a pool) that made the call.
   */
  runner: RunnerId;
}

/**
 * The payload of `attempt.started`: an attempt of a turn was heard to run.
 */
export interface AttemptStarted {
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * The attempt that was heard to run.
   */
  attempt: AttemptNumber;
}

/**
 * The payload of `grant.given`: a role was given to a member at a place.
 */
export interface GrantGiven {
  /**
   * The grant's id.
   */
  grant: GrantId;
  /**
   * Whom the role is given to.
   */
  to: To;
  /**
   * The role given, by its id.
   */
  role: RoleId;
  /**
   * Where the role is given.
   */
  at: At;
}

/**
 * The payload of `grant.revoked`: a grant was revoked, and gives nothing from its line on.
 */
export interface GrantRevoked {
  /**
   * The grant revoked.
   */
  grant: GrantId;
}

/**
 * The payload of `card.owner_set`, whose line says by its actor who set the owner.
 */
export interface CardOwnerSet {
  /**
   * The person who owns the card from this line on.
   */
  owner: ActorId;
}

/**
 * The payload of `org.created`: an organisation was made, with its first admin. It is the first line of the organisation's log. When it was made is the line's own time. `org create` answers it too, of the organisation that it made.
 */
export interface OrgCreated {
  /**
   * The organisation's id.
   */
  organisation: OrganisationId;
  /**
   * Its first admin, by their actor's id.
   */
  admin: ActorId;
}

/**
 * The payload of `policy.changed`: a write of the policy's objects was kept, and made the next number of the policy.
 */
export interface PolicyChanged {
  /**
   * The number that the policy took with this change.
   */
  number: PolicyNumber;
  /**
   * The manager that wrote it, which the line's actor stands for. Absent where a person wrote it by hand.
   */
  manager?: ManagedBy;
  /**
   * Each object that changed, and no other.
   */
  changed: ChangedObject[];
}

/**
 * The payload of `identity.bound`: a member was bound to an identity, by which alone they sign in from then on.
 */
export interface IdentityBound {
  /**
   * The member, by their actor's id.
   */
  member: ActorId;
  /**
   * The issuer that knows them by the identity, by its name.
   */
  issuer: string;
}

/**
 * The payload of `identity.unbound`: a member was unbound, and the identity that they were bound to signs nobody in until it is bound again.
 */
export interface IdentityUnbound {
  /**
   * The member, by their actor's id.
   */
  member: ActorId;
  /**
   * The issuer that knew them by the identity, by its name.
   */
  issuer: string;
}

/**
 * The payload of `effect.failed`: an act that the program owes outside for the card has failed for an hour, with no try that did what it was to do. The program goes on trying, and nothing of the card has changed.
 */
export interface EffectFailed {
  /**
   * What the act does.
   */
  effect: OwedAct;
  /**
   * The time from which its tries fail. The card's log says this once for each such time: an act that did what it was to do, and fails again, fails from another.
   */
  since: Time;
}

/**
 * The payload of `proof.given`: what whoever gave it says ran on the card's change, one entry for each repository that it names. It takes the place of the proof before it, whole.
 */
export interface ProofGiven {
  /**
   * One entry for each repository that it names, in the order given.
   */
  entries: EntryGiven[];
}

/**
 * The payload of `token.ended`: a token was ended before its time, and opens no request that comes after. Who ended it, and when, are the line's own actor and time.
 */
export interface TokenEnded {
  /**
   * The token, by its id.
   */
  token: TokenId;
  /**
   * Its type.
   */
  type: TokenType;
  /**
   * Whose it was, by their actor's id. Absent for a pool's, which is no actor's.
   */
  actor?: ActorId;
  /**
   * The pool whose it was, by the pool's id. Absent for any other.
   */
  pool?: Id;
}

/**
 * The payload of `consult.asked`: a build's turn put a question to an investigation of its own card.
 */
export interface ConsultAsked {
  /**
   * The consult's id.
   */
  consult: ConsultId;
  /**
   * What the turn asks, in its own words.
   */
  question: string;
}

/**
 * The payload of `consult.unanswered`: the program says that no investigation answers a consult.
 */
export interface ConsultUnanswered {
  /**
   * The consult.
   */
  consult: ConsultId;
  /**
   * Why nothing answers it.
   */
  why: UnansweredWhy;
}

/**
 * The payload of `installation.bound`: an installation of the program's app was bound to the organisation, by the consent of a member who may manage its installations, so that what the service sends of that installation is the organisation's from then on.
 */
export interface InstallationBound {
  /**
   * The member who brought the consent back, by their actor's id.
   */
  member: ActorId;
  /**
   * The installation, by the number that the service gives it, as the service writes it.
   */
  installation: string;
}

/**
 * The payload of `org.paused`: a person paused the organisation. Until it is resumed, no turn of it begins, and each that runs is stopped.
 */
export interface OrgPaused {
  /**
   * Why, in their own words. Absent where they gave no reason.
   */
  reason?: string;
}

/**
 * The payload of `org.resumed`: a person resumed the organisation, which was paused. Its turns may begin again.
 */
export interface OrgResumed {
  /**
   * Why, in their own words. Absent where they gave no reason.
   */
  reason?: string;
}

/**
 * The payload of `handover.given`: an investigation's turn answered the consult that stood on its own card, by a comment. It holds none of the answer's words: the comment's own line, of the same unit, does.
 */
export interface HandoverGiven {
  /**
   * The consult that it answers.
   */
  consult: ConsultId;
  /**
   * The comment that holds the answer.
   */
  comment: CommentId;
}

/**
 * A card's id.
 */
export type TargetCard = string;

export type TargetAddress = string;

export interface HolderProgram {}

export interface HolderPerson {
  /**
   * The person.
   */
  actor: ActorId;
}

export interface HolderNoOne {}
