// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/work-order.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a claim hands a runner (of a pool) for one attempt of a turn: what to run, where, for how long, and as what.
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
  limits: Limits;
  /**
   * The platform's sentence for why the turn begins, never a person's words.
   */
  opening: string;
  /**
   * The time after which no runner (of a pool) starts a Job from the order.
   */
  not_after: Time;
  /**
   * The engine's signature over the rest of the order.
   */
  signature: Signature;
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
 * A kind of session: what a session may read and do, as the policy states it for each kind, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `build`: A session that changes code, and reads no confidential data. `investigate`: A session that may read production, and changes nothing.
 */
export type Kind = string;

/**
 * Why a turn began, from a set that may grow. A turn begun again after a stop keeps the occasion of the turn that the stop ended. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `first`: It is the card's first turn of its kind. `declined`: It tells the card's reporter that a person declined the card. `reopened`: The card was opened again after its close. `news`: News woke its session.
 */
export type Occasion = string;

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
  start: Start;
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
 * How a session's conversation starts in a turn, a closed set.
 */
export type Start = "new" | "resume" | "fork";

/**
 * An earlier attempt of the same card, by its turn and its attempt.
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
 * How a work order's turn runs: the runner (of a tag) of its card's tags.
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
export interface Limits {
  /**
   * What is left of the turn's time, in whole minutes, which the runner (of a pool) counts from the claim: no time of day is known at the offer, before any claim.
   */
  minutes: number;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

/**
 * The engine's signature over a work order, as its signer writes it.
 */
export type Signature = string;
