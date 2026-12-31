// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/attempt-arrivals.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * The bodies of an attempt's arrivals in the inbox, each a definition named for its type. The arrival's kind says which it is: `claimed`, `ClaimedArrival`; `started`, `StartedArrival`; `ended`, `EndedArrival`; `gone`, `GoneArrival`; `return`, `ReturnArrival`.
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
 * The body of an arrival of the kind `started`: an attempt was heard to run.
 */
export interface StartedArrival {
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
}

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
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * The body of an arrival of the kind `ended`: what ran the attempt says that it has ended, so that nothing of it runs. Who takes one holds it against its card's turn and against what the program has of the attempt: it takes the spend as no less than what the attempt's last report said, and the line (of the log) as none past the last that the program knows the attempt was given. So who keeps one keeps both as they were told, and holds the rest: it takes the attempt from the attempt's token, and never from the request; asks that a pool has claimed that attempt; refuses a spend that does not read; and takes no ending but those that it knows, and never `lost`, which is the program's word alone.
 */
export interface EndedArrival {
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
   * How it ended, as what ran it says. What that makes of its turn is the engine's to judge.
   */
  how: Ending;
  /**
   * What this attempt alone had spent, as what ran it says, and nothing of what the turn's attempts before it had, since the program adds those.
   */
  spend: Spend;
  /**
   * The last line (of the log) about the card that its session read, by its `seq`, as what ran it says. Absent where it does not say.
   */
  read_through?: Seq;
}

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
