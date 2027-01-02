// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/work-order.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a claim hands a runner (of a pool) for one attempt of a turn: what to run, for how long, and as what.
 */
export interface WorkOrder {
  /**
   * The shape of the order.
   */
  v: OrderVersion;
  /**
   * The organisation whose card it is.
   */
  org: OrganisationId;
  /**
   * The pool that the order is for, by its id.
   */
  pool: Id;
  /**
   * The card.
   */
  card: CardId;
  /**
   * The turn.
   */
  turn: TurnNumber;
  /**
   * The attempt.
   */
  attempt: AttemptNumber;
  /**
   * The kind of the turn's session.
   */
  kind: Kind;
  /**
   * Why the turn began, as its start says.
   */
  why: Occasion;
  /**
   * The session that the turn runs in.
   */
  session: OrderSession;
  /**
   * The repositories to clone, in the order of the policy. Empty where the turn clones none.
   */
  repositories: OrderRepository[];
  /**
   * How the turn runs, as the runner (of a tag) of its card's tags says.
   */
  runner: TagRunner;
  /**
   * What the attempt may take.
   */
  limits: OrderLimits;
  /**
   * The platform's sentence for why the turn begins, never a person's words.
   */
  opening: string;
  /**
   * The last time at which the attempt may be started from the order.
   */
  not_after: Time;
}

/**
 * The shape of a work order, from 1: this program writes and reads 1, and refuses any other.
 */
export type OrderVersion = number;

/**
 * An organisation, by its id: a lower-case letter, then 1 to 38 lower-case letters, digits or hyphens. It holds no underscore, so that a text whose parts an underscore sets off can hold it.
 */
export type OrganisationId = string;

/**
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * A card's id.
 */
export type CardId = string;

/**
 * The number of a turn on its card, from 1. A turn with a greater number began later.
 */
export type TurnNumber = number;

/**
 * The number of an attempt at its turn, from 1. Each attempt after the first has the number after the one before it.
 */
export type AttemptNumber = number;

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
 * The session that a work order's turn runs in.
 */
export interface OrderSession {
  /**
   * Its number on the card.
   */
  number: SessionNumber;
  /**
   * How its conversation starts.
   */
  start: ConversationStart;
  /**
   * The earlier attempt whose saved conversation and work the turn goes on from. Absent where it goes on from none.
   */
  from?: EarlierAttempt;
}

/**
 * The number of a session on its card, from 1. A session with a greater number opened later.
 */
export type SessionNumber = number;

/**
 * How a session's conversation starts in a turn, a closed set: another way to start is another shape of the order, since one who cannot tell how to start must not.
 */
export type ConversationStart = "new" | "resume" | "fork";

/**
 * An earlier attempt of the card that a work order names, by its turn and its attempt. Only that order's session refers to one: every other message names an attempt with its card.
 */
export interface EarlierAttempt {
  /**
   * Its turn.
   */
  turn: TurnNumber;
  /**
   * The attempt.
   */
  attempt: AttemptNumber;
}

/**
 * A repository that a work order's turn clones.
 */
export interface OrderRepository {
  /**
   * Its name.
   */
  name: RepositoryName;
  /**
   * The branch that the turn's work starts from.
   */
  base: BranchName;
  /**
   * The branch that the turn's work goes on.
   */
  branch: BranchName;
  /**
   * Whether the turn may push to it.
   */
  write: boolean;
}

/**
 * A repository, as `owner/name`: two parts, neither empty, with no space and no other `/`.
 */
export type RepositoryName = string;

/**
 * A branch of a repository, by its name.
 */
export type BranchName = string;

/**
 * How a work order's turn runs: what the runners (of a tag) of its card's tags come to together. It is not the policy's runner (of a tag), which is one tag's as a person wrote it; and it leaves out that one's `runs_as`, which nothing that starts an attempt reads yet.
 */
export interface TagRunner {
  /**
   * The model. Absent where the organisation's holds.
   */
  model?: string;
  /**
   * The model to take when the first is overloaded. Absent where there is none.
   */
  fallback?: string;
  /**
   * How hard the model works. Absent where the organisation's word holds.
   */
  effort?: string;
  /**
   * How many steps the turn may take. Absent where the organisation's limit holds.
   */
  steps?: number;
  /**
   * Whether the turn runs on the fake model, which costs nothing.
   */
  fake: boolean;
}

/**
 * What a work order's attempt may take.
 */
export interface OrderLimits {
  /**
   * What was left of the turn's limit when the attempt was offered, in whole minutes.
   */
  minutes: number;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;
