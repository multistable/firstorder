// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/turn-host.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Class, Code, Refusal } from "./refusal.ts";

export type { Class, Code, Refusal };

/**
 * What the endpoints of a turn host take and answer, each a definition: `ReportCall` and `EndCall`, what `report` and `end` take; and, named for each endpoint, the whole answer that it writes: `OrderAnswered`, which holds the work order of the attempt that the turn host runs, `ReportAnswered` and `EndAnswered`, beside `Refused`, that of a request that was refused.
 */
export interface TurnHost {
  [k: string]: unknown;
}

/**
 * A work order as it came: an object kept whole, every field and their order, with whatever its reader does not know, which an order written again from what was read would lose. Its fields are kept, and not its bytes: a number may be written in another form, as `1.50` is as `1.5`, and one of more digits than the program holds is rounded. So no signature is made of it or checked against it: one is of the text of a [`SignedOrder`], which keeps its bytes. `contracts/work-order.json` states the shape 1, the one known today; an order of another shape is never guessed at.
 */
export interface HandedOrder {
  [k: string]: unknown;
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
export interface OrderAnswered {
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
  result: HandedOrder;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * What a turn does now, as its agent last noted it: a text of 1 to 200 characters, in the agent's own words, which nothing in the program reads as an instruction.
 */
export type Doing = string;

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
 * What `report` takes: how the turn goes, as its turn host says it at least once a minute.
 */
export interface ReportCall {
  /**
   * What the turn does now. Absent where its agent has noted nothing yet, and then what an earlier report said stands.
   */
  doing?: Doing;
  /**
   * What this attempt alone has spent so far, and nothing of what the turn's attempts before it had.
   */
  spend: Spend;
}

/**
 * The token that a claim hands for one attempt, or that the answer to a report gives anew, as it is written: any text but the empty one.
 */
export type AttemptToken = string;

/**
 * What `report` answers: whether the attempt goes on, and while it does, a token anew once the one that was shown has little of its life left.
 */
export interface ReportAnswer {
  /**
   * Whether the attempt is to stop: true once the program asked it to go, or holds that its claim lapsed, or that it is gone, and from then on in every answer. The turn host then ends what runs the attempt, and says by `end` how it ended.
   */
  stop: boolean;
  /**
   * The token to show from now on, which lasts as long as a claim's does. There only while the attempt goes on, so never where `stop` is true, and only where less than half of the life of the one that was shown is left. The one that was shown is taken until its own end all the same, and an attempt that is to stop says its end by it.
   */
  attempt_token?: AttemptToken;
}

/**
 * The answer of a command that did what was asked.
 */
export interface ReportAnswered {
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
  result: ReportAnswer;
  /**
   * What can be run next.
   */
  next_actions: NextAction[];
}

/**
 * How a turn ended, of what the turn host of its attempt says, a closed set: that a turn is lost is the program's word alone.
 */
export type ToldEnding = "completed" | "stopped" | "failed" | "out_of_steps" | "out_of_money" | "over_deadline";

/**
 * A line's number in the whole log, from 1 to 2^53 − 1, the greatest whole number that every reader of JSON holds exactly. A line with a greater number was written later.
 */
export type Seq = number;

/**
 * What `end` takes: how the attempt ended, so that nothing of it runs.
 */
export interface EndCall {
  /**
   * How it ended.
   */
  how: ToldEnding;
  /**
   * What this attempt alone spent, and nothing of what the turn's attempts before it had.
   */
  spend: Spend;
  /**
   * The last line (of the log) about the card that its session read, by its `seq`. Absent where it names none. One that is past what the program gave the attempt is taken as the last that it gave.
   */
  read_through?: Seq;
}

/**
 * What a call answers that hands nothing back: that it was taken. It never holds `retire`, which tells a runner (of a pool) the opposite.
 */
export interface Acknowledged {}

/**
 * The answer of a command that did what was asked.
 */
export interface EndAnswered {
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
