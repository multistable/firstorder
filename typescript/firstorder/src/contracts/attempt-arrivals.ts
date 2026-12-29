// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/attempt-arrivals.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * The bodies of an attempt's arrivals in the inbox, each a definition named for its type. The arrival's kind says which it is: `claimed`, `ClaimedArrival`; `gone`, `GoneArrival`; `return`, `ReturnArrival`.
 */
export interface AttemptArrivals {
  [k: string]: unknown;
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
 * An object's id: a slug that its maker chooses and that never changes, of lower-case letters, digits and hyphens, beginning with a letter and ending with a letter or a digit, 63 characters at most.
 */
export type Id = string;

/**
 * A runner (of a pool), by the id that it gives itself.
 */
export type RunnerId = string;

/**
 * The body of an arrival of the kind `claimed`: a pool claimed an attempt, by one of its runners (of a pool).
 */
export interface ClaimedArrival {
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
   * The pool that claimed it, by its id.
   */
  pool: Id;
  /**
   * The runner (of a pool) that made the call.
   */
  runner: RunnerId;
}

/**
 * What took an attempt, from a set that may grow. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `crashed`: Where it ran crashed: the attempt counts against its turn. `preempted`: Where it ran was taken back, to make room for other work: the attempt counts nothing against its turn. `never_started`: It was handed out to run, and never began to: the attempt counts against its turn. `vanished`: It went with no word of what took it: the attempt counts against its turn. `unreachable`: It gave up, since it could not reach the program: the attempt counts nothing against its turn. `lapsed`: Nothing was heard of it for as long as a claim lasts, and it was then removed: the attempt counts nothing against its turn.
 */
export type Loss = string;

/**
 * The body of an arrival of the kind `gone`: a call of its pool that names every attempt that the pool holds does not name the attempt, so that nothing of it runs.
 */
export interface GoneArrival {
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
   * What took it. Absent where it went as its stopping turn asked, for which no loss is written.
   */
  how?: Loss;
}

/**
 * The body of an arrival of the kind `return`: its runner (of a pool) handed the attempt back, so that nothing of it runs.
 */
export interface ReturnArrival {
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
   * What took it, as its runner (of a pool) said.
   */
  how: Loss;
}
