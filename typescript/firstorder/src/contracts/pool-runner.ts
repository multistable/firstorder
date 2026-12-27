// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/pool-runner.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * What a pool's calls take and answer, each a definition named for its type.
 */
export interface PoolRunner {
  [k: string]: unknown;
}

/**
 * A runner (of a pool), by the id that it gives itself.
 */
export type RunnerId = string;

/**
 * The release of the program that a runner (of a pool) runs, by its version, as `1.2.3`.
 */
export type RunnerVersion = string;

/**
 * The build of its release that a runner (of a pool) runs, by the id that its maker gave it.
 */
export type RunnerBuild = string;

/**
 * What `register` takes: a runner (of a pool) that asks to be its pool's active one.
 */
export interface RegisterCall {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: RunnerVersion;
  /**
   * The build of that release.
   */
  build: RunnerBuild;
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
export interface ClaimCall {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: RunnerVersion;
  /**
   * The build of that release.
   */
  build: RunnerBuild;
  /**
   * Every attempt that the pool holds. Absent where the runner (of a pool) could not read them all, and then nothing is judged from the call; empty where it read them all and the pool holds none.
   */
  attempts?: AttemptRef[];
  /**
   * How long the call may wait for a claim, in whole seconds.
   */
  wait_s: Seconds;
}

/**
 * What a pool's active runner (of a pool) is handed by a `claim`. It removes the attempts of `stopped` and `lapsed` first, then starts those of `claims`.
 */
export interface Claims {
  /**
   * The attempts that the pool claimed by this call, each to start.
   */
  claims: HandedClaim[];
  /**
   * The attempts that the program stopped, or that the call names and that the program no longer has, each to remove.
   */
  stopped: AttemptRef[];
  /**
   * The attempts whose claims lapsed, each to remove.
   */
  lapsed: AttemptRef[];
}

/**
 * An attempt that a pool claimed, with what it starts from.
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
   * The token by which what runs the attempt calls the program.
   */
  attempt_token: AttemptToken;
  /**
   * The attempt's work order, as it came.
   */
  work_order: HandedOrder;
}

/**
 * The token that a claim hands for one attempt, as it is written: any text but the empty one.
 */
export type AttemptToken = string;

/**
 * A work order as it came: an object kept whole, every field and their order, with whatever its reader does not know, which an order written again from what was read would lose. Its fields are kept, and not its bytes: a number may be written in another form, as `1.50` is as `1.5`, and one of more digits than the program holds is rounded. Which bytes of an order a signature covers is not settled, so nothing may be signed over an order's bytes yet. `contracts/work-order.json` states the shape 1, the one known today; an order of another shape is never guessed at.
 */
export interface HandedOrder {
  [k: string]: unknown;
}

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
 * What `claim` answers, a closed set: what the pool is handed, or, to a runner (of a pool) that is not its pool's active one, to retire.
 */
export type ClaimAnswer = Claims | NotActive;

/**
 * What took an attempt that its runner (of a pool) returns, of what only that runner knows, a closed set.
 */
export type ReturnedLoss = "never_started" | "crashed" | "preempted" | "unreachable";

/**
 * What `return` takes: an attempt that a runner (of a pool) hands back, and what took it.
 */
export interface ReturnCall {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: RunnerVersion;
  /**
   * The build of that release.
   */
  build: RunnerBuild;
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
 * What a call answers that hands nothing back: that it was taken. It never holds `retire`, which tells a runner (of a pool) the opposite.
 */
export interface Acknowledged {}

/**
 * What `return` answers, a closed set: that it was taken, or, to a runner (of a pool) that is not its pool's active one, to retire.
 */
export type ReturnAnswer = Acknowledged | NotActive;

/**
 * What `retire` takes: a runner (of a pool) that calls no more.
 */
export interface RetireCall {
  /**
   * The runner (of a pool).
   */
  runner: RunnerId;
  /**
   * The release that it runs.
   */
  version: RunnerVersion;
  /**
   * The build of that release.
   */
  build: RunnerBuild;
}
