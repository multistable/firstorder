// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/pool-runner.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What a pool's calls take and answer, each a definition named for its type; and, named for each call, the whole answer that its endpoint writes, as `ClaimAnswered`, beside `Refused`, that of a call that was refused.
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
  /**
   * The same work order as its engine signed it. A runner (of a pool) that holds the public half of the engine's key starts the attempt from this one alone, and never reads the other. Absent where the engine that offered the attempt signed none.
   */
  signed_order?: SignedOrder;
  /**
   * When the claim was handed out, by the program's clock. A turn's first attempt reaches its limit once the minutes of its order's limits are over, counted from then. The limit of a later attempt may come sooner than that count says, since its minutes were what was left of the turn's when it was offered, and so may that of a claim that was handed out before; the answer to a report says so. Nothing signs it, so a runner (of a pool) that checks its orders hands it on to nothing that it starts. Absent from a release that does not say it.
   */
  claimed?: Time;
}

/**
 * The token that a claim hands for one attempt, or that the answer to a report gives anew, as it is written: any text but the empty one.
 */
export type AttemptToken = string;

/**
 * A work order as it came: an object kept whole, every field and their order, with whatever its reader does not know, which an order written again from what was read would lose. Its fields are kept, and not its bytes: a number may be written in another form, as `1.50` is as `1.5`, and one of more digits than the program holds is rounded. So no signature is made of it or checked against it: one is of the text of a [`SignedOrder`], which keeps its bytes. `contracts/work-order.json` states the shape 1, the one known today; an order of another shape is never guessed at.
 */
export interface HandedOrder {
  [k: string]: unknown;
}

/**
 * A work order as its engine signed it: the text that it wrote, and its signature of that text. Whoever holds the public half of the engine's key knows by it that the engine wrote the order, whoever handed it on.
 *
 * The three are kept as they came, and nothing is asked of them as they are read, so that an order whose signature is written in a way that its reader does not know costs its own claim alone.
 */
export interface SignedOrder {
  /**
   * The order as its engine wrote it, the JSON object that `contracts/work-order.json` states, in a text. The signature is of this text's bytes in UTF-8, so a reader reads the order from this text alone, once the signature holds, and never signs or checks a writing of its own.
   */
  text: string;
  /**
   * The id of the key that signed it: the SHA-256 of the key's public half, as RFC 7638 has it, in 43 characters of the URL-safe alphabet.
   */
  key: string;
  /**
   * The signature, by ECDSA over the curve P-256 with SHA-256: its r and its s, 32 bytes each, in 86 characters of the URL-safe alphabet, unpadded.
   */
  signature: string;
}

/**
 * An instant, written in RFC 3339 and in UTC.
 */
export type Time = string;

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
 * Why a runner (of a pool) did not start an attempt that it was handed, from a set that may grow. It says why to a person who reads the program's log lines, and decides nothing. A reader that meets a value that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `unsigned`: It checks each work order by the engine's key, and the claim came with none that is signed. `wrong_signature`: The signature that came is not one of that work order by the engine's key. `unreadable`: The work order is of no shape that it reads. `another_attempt`: The work order names another attempt than its claim. `another_pool`: The work order names another organisation or another pool than its own. `too_late`: The last time at which the attempt may be started had passed. `launcher_failed`: What runs the pool's attempts could not start it.
 */
export type WhyNeverStarted = string;

/**
 * Each value of `WhyNeverStarted` that its contract knows.
 */
export const WHY_NEVER_STARTED_VALUES = [
  "unsigned",
  "wrong_signature",
  "unreadable",
  "another_attempt",
  "another_pool",
  "too_late",
  "launcher_failed",
] as const;

/**
 * A value of `WhyNeverStarted` that its contract knows.
 */
export type KnownWhyNeverStarted = (typeof WHY_NEVER_STARTED_VALUES)[number];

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
  /**
   * Why it never started. Absent where it began to, or where its runner (of a pool) says no reason.
   */
  why?: WhyNeverStarted;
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

/**
 * A command that can be run next.
 */
export interface NextAction {
  /**
   * The command line. It runs as written or, with `params`, once each placeholder is filled.
   */
  command: string;
  /**
   * What running it does, in one sentence.
   */
  description: string;
  /**
   * What each placeholder of the command takes, by its name.
   */
  params?: {
    [k: string]: Param;
  };
}

/**
 * What one placeholder of a command takes.
 */
export interface Param {
  /**
   * The value to give, known from this answer.
   */
  value?: Scalar;
  /**
   * What leaving it out means.
   */
  default?: Scalar;
  /**
   * The only values that it takes.
   */
  enum?: string[];
  /**
   * What it means in the command.
   */
  description?: string;
}

/**
 * A value that is written as one word of a command line.
 */
export type Scalar = number | string;

/**
 * The answer of a command that did what was asked.
 */
export interface RegisterAnswered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * What it answers.
   */
  result: Acknowledged;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * The answer of a command that did what was asked.
 */
export interface ClaimAnswered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * What it answers.
   */
  result: ClaimAnswer;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * The answer of a command that did what was asked.
 */
export interface ReturnAnswered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * What it answers.
   */
  result: ReturnAnswer;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * The answer of a command that did what was asked.
 */
export interface RetireAnswered {
  /**
   * Always true: the command did what was asked.
   */
  ok: true;
  /**
   * The command that ran.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it took none.
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * What it answers.
   */
  result: Acknowledged;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * The answer of a command that did not do what was asked.
 */
export interface Refused {
  /**
   * Always false: the command did not do what was asked.
   */
  ok: false;
  /**
   * The command that was asked for, as far as it was understood.
   */
  command: string;
  /**
   * The arguments that it ran with. Absent where it never ran.
   */
  args?: {
    [k: string]: unknown;
  };
  error: Refusal;
  /**
   * What to do about it. It never says the message again.
   */
  fix?: string;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}
