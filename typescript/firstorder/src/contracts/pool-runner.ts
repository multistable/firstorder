// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/pool-runner.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a pool's four calls take and answer, each a definition named for its type.
 */
export interface PoolRunner {
  [k: string]: unknown;
}

/**
 * A runner (of a pool), by the id that it gives itself.
 */
export type RunnerId = string;

/**
 * A release of the program, by its version: `1.2.3`.
 */
export type Version = string;

/**
 * One build of a release, by the id that its build gave it.
 */
export type Build = string;

/**
 * What `register` takes: a runner (of a pool) that becomes its pool's active one.
 */
export interface Register {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: Version;
  /**
   * The build of that release.
   */
  build: Build;
}

/**
 * An attempt, by its card, its turn and its number.
 */
export interface AttemptRef {
  /**
   * Its card.
   */
  card: CardId;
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
 * A wait, in whole seconds, from 1.
 */
export type Seconds = number;

/**
 * What `claim` takes: the attempts that a pool holds, and a wait for new claims.
 */
export interface Claim {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: Version;
  /**
   * The build of that release.
   */
  build: Build;
  /**
   * Every attempt whose Job the pool holds, by the Jobs' labels. Absent where the runner (of a pool) could not read them all, and then nothing is judged from the call.
   */
  jobs?: AttemptRef[];
  /**
   * How long the call may wait for a claim, in whole seconds.
   */
  wait_s: Seconds;
}

/**
 * What took an attempt that its runner (of a pool) returns, of what only the runner knows, a closed set.
 */
export type ReturnedLoss = "never_started" | "crashed" | "preempted" | "unreachable";

/**
 * What `return` takes: an attempt that a runner (of a pool) hands back, and what took it.
 */
export interface Return {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: Version;
  /**
   * The build of that release.
   */
  build: Build;
  /**
   * The attempt's card.
   */
  card: CardId;
  /**
   * Its turn.
   */
  turn: TurnNumber;
  /**
   * The attempt.
   */
  attempt: AttemptNumber;
  /**
   * What took it.
   */
  how: ReturnedLoss;
}

/**
 * What `retire` takes: a runner (of a pool) that stops calling.
 */
export interface Retire {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: Version;
  /**
   * The build of that release.
   */
  build: Build;
}

/**
 * What `register` and `retire` answer, and `return` where its runner (of a pool) is its pool's active one: that the call was taken.
 */
export interface Done {}

/**
 * What a pool's active runner (of a pool) is handed by a `claim`. It removes the Jobs of `stopped` and `lapsed` first, then starts those of `claims`.
 */
export interface Claims {
  /**
   * The attempts that the pool claimed by this call, each to start as a Job.
   */
  claims: HandedClaim[];
  /**
   * The attempts that the program stopped, whose Jobs the pool removes.
   */
  stopped: AttemptRef[];
  /**
   * The attempts whose claims lapsed, whose Jobs the pool removes.
   */
  lapsed: AttemptRef[];
}

/**
 * An attempt that a pool claimed, with what its Job starts from.
 */
export interface HandedClaim {
  /**
   * Its card.
   */
  card: CardId;
  /**
   * Its turn.
   */
  turn: TurnNumber;
  /**
   * The attempt.
   */
  attempt: AttemptNumber;
  /**
   * The kind of its turn's session.
   */
  kind: Kind;
  /**
   * The token by which the attempt's host calls the program.
   */
  attempt_token: AttemptToken;
  /**
   * The attempt's work order, as the engine stored it.
   */
  work_order: WorkOrder;
}

/**
 * A kind of session: what a session may read and do, as the policy states it for each kind, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `build`: A session that changes code, and reads no confidential data. `investigate`: A session that may read production, and changes nothing.
 */
export type Kind = string;

/**
 * The token that a claim hands an attempt's host, as it is written.
 */
export type AttemptToken = string;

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

/**
 * What a call answers a runner (of a pool) that is not its pool's active one.
 */
export interface NotActive {
  /**
   * Always true: the runner (of a pool) is to retire.
   */
  retire: true;
}

/**
 * What `claim` answers: what its pool is handed, or, to a runner (of a pool) that is not its pool's active one, to retire.
 */
export type Claimed = Claims | NotActive;

/**
 * What `return` answers: that it was taken, or, to a runner (of a pool) that is not its pool's active one, to retire.
 */
export type Returned = NotActive | Done;
